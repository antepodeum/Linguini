import assert from 'node:assert/strict';
import { execFileSync, spawn } from 'node:child_process';
import { once } from 'node:events';
import { cpSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { createServer } from 'node:net';
import { join } from 'node:path';
import { tmpdir } from 'node:os';
import test from 'node:test';
import { setTimeout as delay } from 'node:timers/promises';
import { fileURLToPath } from 'node:url';
import { installAdapter } from '../../site/benchmark/workspace.mjs';
import { runCompiler } from '../../site/scripts/compiler.mjs';

const fixture = fileURLToPath(new URL('../fixtures/providers/', import.meta.url));

function project(t, name, templateName, adapters) {
  const dir = mkdtempSync(join(process.env.BLOOM ?? tmpdir(), 'linguini-' + name + '-'));
  t.after(() => rmSync(dir, { recursive: true, force: true }));
  const template = templateName
    ? join(process.env.BLOOM, 'apps-benchmark', templateName)
    : fileURLToPath(new URL('../../packages/nuxt/', import.meta.url));
  installAdapter(dir, template, adapters);
  const pkg = JSON.parse(readFileSync(join(template, 'package.json')));
  writeFileSync(join(dir, 'package.json'), JSON.stringify({ ...pkg, name: 'linguini-' + name }));
  for (const file of ['linguini.toml', 'schema', 'locales', 'catalog.ts']) {
    cpSync(join(fixture, file), join(dir, file), { recursive: true });
  }
  cpSync(join(fixture, name), dir, { recursive: true });
  runCompiler(['build', '--no-bundler'], { cwd: dir });
  return dir;
}

async function start(t, cwd, args) {
  const slot = createServer().listen(0, '127.0.0.1');
  await once(slot, 'listening');
  const port = String(slot.address().port);
  slot.close();
  await once(slot, 'close');
  const origin = 'http://127.0.0.1:' + port;
  const server = spawn(process.execPath, args.map(value => value === 'PORT' ? port : value), {
    cwd, stdio: 'inherit',
    env: { ...process.env, HOST: '127.0.0.1', PORT: port, NEXT_TELEMETRY_DISABLED: '1' },
  });
  t.after(async () => {
    if (server.exitCode !== null || server.signalCode !== null) return;
    const exit = once(server, 'exit');
    server.kill();
    await exit;
  });
  for (let count = 0; count < 160 && server.exitCode === null; count++) {
    if (await fetch(origin + '/en').catch(() => undefined)) return origin;
    await delay(100);
  }
  throw new Error('Production server failed to start');
}

async function navigation(t, dir, origin, {
  path = '', words = { en: 'Hello', fr: 'Bonjour' }, absent, direction,
} = {}) {
  const locales = ['en', 'fr'];
  const greeting = { en: words.en + ' Ada', fr: words.fr + ' Ada' };
  const reverse = { en: 'fr', fr: 'en' };
  const response = await Promise.all([...locales, ...locales].map(locale => fetch(origin + '/' + locale + path)));
  for (const [i, res] of response.entries()) {
    const locale = locales[i % 2];
    const html = await res.text();
    assert.equal(res.status, 200);
    assert.ok(html.includes('lang="' + locale + '"'));
    assert.ok(html.includes('<p>' + greeting[locale] + '</p>'));
    assert.match(html, new RegExp('<button[^>]*>' + greeting[locale] + '</button>'));
    assert.ok(!html.includes(greeting[reverse[locale]]));
    assert.doesNotMatch(html, /HIDDEN_EN|HIDDEN_FR/);
  }
  assert.equal((await fetch(origin + '/de')).status, 404);
  const runner = createRequire(join(dir, 'package.json')).resolve('@playwright/test');
  const { chromium } = createRequire(runner)('playwright');
  const browser = await chromium.launch({ headless: true });
  t.after(() => browser.close());
  for (const locale of locales) {
    const page = await browser.newPage();
    page.setDefaultTimeout(7500);
    const errors = [];
    const payloads = [];
    page.on('pageerror', e => errors.push(e.message));
    page.on('console', m => {
      if (['error', 'warning'].includes(m.type()) && !m.text().includes('favicon')) errors.push(m.text());
    });
    page.on('response', r => {
      if (r.request().resourceType() === 'script') payloads.push(r.text());
    });
    await page.addInitScript(() => {
      const observer = new MutationObserver(() => {
        const button = document.querySelector("button");
        if (button) {
          window.originalButton = button;
          observer.disconnect();
        }
      });
      observer.observe(document, { childList: true, subtree: true });
    });
    const suffix = path + '?view=full#details';
    await page.goto(origin + '/' + locale + suffix, {waitUntil: 'networkidle'});
    const button = page.getByRole('button');
    assert.equal(await button.evaluate(element => element === window.originalButton), true);
    assert.equal(await button.innerText(), greeting[locale]);
    const initial = (await Promise.all(payloads)).join('\n');
    assert.doesNotMatch(initial, /HIDDEN_EN|HIDDEN_FR/);
    assert.ok(initial.includes(words[locale] + ' '));
    assert.ok(!initial.includes(words[reverse[locale]] + ' '));
    if (absent) assert.doesNotMatch(initial, absent);
    if (direction) assert.equal(await page.locator('html').getAttribute('dir'), direction);
    await button.press('Enter');
    const next = reverse[locale];
    await page.waitForURL(origin + '/' + next + suffix);
    await page.getByRole('button', { name: greeting[next] }).waitFor();
    assert.equal(await page.locator('p').first().innerText(), greeting[next]);
    assert.equal(await page.locator('html').getAttribute('lang'), next);
    await page.goBack();
    await page.getByRole('button', { name: greeting[locale] }).waitFor();
    assert.equal(page.url(), origin + '/' + locale + suffix);
    assert.deepEqual(errors, []);
    await page.close();
  }
}

test('Next App Router renders server and client messages and navigates by locale', async t => {
  const dir = project(t, 'next', 'nextjs-base-app', ['web', 'react', 'next']);
  const next = 'node_modules/next/dist/bin/next';
  execFileSync(process.execPath, [next, 'build'], {
    cwd: dir, stdio: 'inherit', env: { ...process.env, NEXT_TELEMETRY_DISABLED: '1' },
  });
  const origin = await start(t, dir, [next, 'start', '--hostname', '127.0.0.1']);
  await Promise.all(["en", "fr", "en", "fr"].map(async (locale, index) => {
    const name = "User" + index;
    const result = await fetch(origin + "/" + locale + "/account?name=" + name);
    const html = await result.text();
    assert.equal(result.status, 200);
    assert.ok(html.includes("<p>" + (locale === "fr" ? "Bonjour " : "Hello ") + name + "</p>"));
    assert.doesNotMatch(html, /HIDDEN_EN|HIDDEN_FR/);
  }));
  await navigation(t, dir, origin);
});

test('TanStack Start loads the locale per request and navigates with the router', async t => {
  const dir = project(t, 'tanstack', 'tanstack-start-react-base-app', ['web', 'react', 'tanstack-start']);
  const vite = 'node_modules/vite/bin/vite.js';
  execFileSync(process.execPath, [vite, 'build'], { cwd: dir, stdio: 'inherit' });
  execFileSync(join(dir, 'node_modules/.bin/tsc'), ['--noEmit'], { cwd: dir, stdio: 'inherit' });
  const origin = await start(t, dir, [vite, 'preview', '--host', '127.0.0.1', '--port', 'PORT', '--strictPort']);
  await navigation(t, dir, origin);
  await navigation(t, dir, origin, { path: '/products/Ada' });
});

test('Nuxt prepares only the current route and hydrates callable messages', async t => {
  const dir = project(t, 'nuxt', null, ['web', 'vue', 'nuxt']);
  const env = { ...process.env, NUXT_TELEMETRY_DISABLED: '1' };
  const cli = join(dir, 'node_modules/.bin/nuxt');
  for (const command of ['typecheck', 'build']) {
    execFileSync(cli, [command], { cwd: dir, stdio: 'inherit', env });
  }
  const origin = await start(t, dir, ['.output/server/index.mjs']);
  await navigation(t, dir, origin, { absent: /Product |Produit /, direction: 'ltr' });
  await navigation(t, dir, origin, {
    path: '/products/Ada', words: { en: 'Product', fr: 'Produit' }, absent: /Hello |Bonjour /, direction: 'ltr',
  });
});

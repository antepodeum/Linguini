import assert from 'node:assert/strict';
import { execFileSync, spawn } from 'node:child_process';
import { once } from 'node:events';
import { createRequire } from 'node:module';
import { createServer } from 'node:net';
import { join } from 'node:path';
import test from 'node:test';
import { setTimeout as delay } from 'node:timers/promises';
import { project } from './adapter-project.mjs';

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

async function launchBrowser(t, dir) {
  const runner = createRequire(join(dir, 'package.json')).resolve('@playwright/test');
  const { chromium } = createRequire(runner)('playwright');
  const browser = await chromium.launch({ headless: true });
  t.after(() => browser.close());
  return browser;
}

async function openPage(browser) {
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
  return { page, errors, payloads };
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
  const browser = await launchBrowser(t, dir);
  for (const locale of locales) {
    const { page, errors, payloads } = await openPage(browser);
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
  const dir = project(t, 'next');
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
  const dir = project(t, 'tanstack');
  const vite = 'node_modules/vite/bin/vite.js';
  execFileSync(process.execPath, [vite, 'build'], { cwd: dir, stdio: 'inherit' });
  execFileSync(join(dir, 'node_modules/.bin/tsc'), ['--noEmit'], { cwd: dir, stdio: 'inherit' });
  const origin = await start(t, dir, [vite, 'preview', '--host', '127.0.0.1', '--port', 'PORT', '--strictPort']);
  await navigation(t, dir, origin);
  await navigation(t, dir, origin, { path: '/products/Ada' });
});

test('Nuxt prepares only the current route and hydrates callable messages', async t => {
  const dir = project(t, 'nuxt');
  const env = { ...process.env, NUXT_TELEMETRY_DISABLED: '1' };
  const cli = join(dir, 'node_modules/.bin/nuxt');
  for (const command of ['typecheck', 'build']) {
    execFileSync(cli, [command], { cwd: dir, stdio: 'inherit', env });
  }
  const origin = await start(t, dir, ['.output/server/index.mjs']);
  await nuxtTransitions(t, dir, origin);
  await navigation(t, dir, origin, { absent: /Product |Produit /, direction: 'ltr' });
  await navigation(t, dir, origin, {
    path: '/products/Ada', words: { en: 'Product', fr: 'Produit' }, absent: /Hello |Bonjour /, direction: 'ltr',
  });
});

async function nuxtTransitions(t, dir, origin) {
  const browser = await launchBrowser(t, dir);
  await t.test('Nuxt prefetches app imports without fetching unrelated catalogs', async t => {
    const { page, errors } = await openPage(browser);
    t.after(() => page.close());
    const scripts = new Set();
    page.on('request', request => {
      if (new URL(request.url()).pathname.endsWith('.js')) scripts.add(request.url());
    });
    await page.goto(origin + '/fr', { waitUntil: 'networkidle' });
    // Prefetched scripts can have resource type "other" and no readable response body.
    const files = await Promise.all([...scripts].map(async url => (await fetch(url)).text()));
    assert.ok(files.some(code => code.includes('App-owned locale details')));
    assert.equal(files.filter(code => code.includes('Bonjour ')).length, 1);
    assert.doesNotMatch(files.join('\n'), /Hello |Product |Produit |HIDDEN_EN|HIDDEN_FR/);
    await page.locator('summary').click();
    await page.locator('details[open]').filter({ hasText: 'App-owned locale details' }).waitFor();
    assert.deepEqual(errors, []);
  });

  async function visit(t, path) {
    const { page, errors, payloads } = await openPage(browser);
    t.after(() => page.close());
    await page.goto(origin + path, { waitUntil: 'networkidle' });
    const main = page.locator('main p');
    const start = await page.evaluate(() => performance.timeOrigin);
    const follow = name => page.getByRole('link', { name, exact: true }).press('Enter');
    const verify = async () => {
      assert.equal(await page.evaluate(() => performance.timeOrigin), start);
      assert.deepEqual(errors, []);
    };
    return { page, main, follow, payloads, verify };
  }

  await t.test('the outgoing page keeps its own messages until the new page is ready', async t => {
    const { page, main, follow, payloads, verify } = await visit(t, '/fr');
    assert.equal(await main.innerText(), 'Bonjour Ada');
    assert.doesNotMatch((await Promise.all(payloads.splice(0))).join(''), /Product |Produit /);
    await follow('Product');
    await page.waitForSelector('html[data-pending=product]');
    assert.equal(await main.innerText(), 'Bonjour Ada');
    await page.evaluate(() => window.dispatchEvent(new Event('show-product')));
    await page.getByText('Produit Ada', { exact: true }).first().waitFor();
    const loaded = (await Promise.all(payloads)).join('');
    assert.match(loaded, /Produit /);
    assert.doesNotMatch(loaded, /Product /);
    await follow('Home');
    await page.getByText('Bonjour Ada', { exact: true }).first().waitFor();
    await verify();
  });

  await t.test('unlocalized pages work on direct visits and client transitions', async t => {
    const response = await fetch(origin + '/plain');
    assert.equal(response.status, 200);
    assert.match(await response.text(), /<p>Plain page<\/p>/);
    const { page, follow, verify } = await visit(t, '/en');
    await follow('Plain');
    await page.getByText('Plain page', { exact: true }).waitFor();
    await follow('Home');
    await page.getByText('Bonjour Ada', { exact: true }).first().waitFor();
    await verify();
  });
}

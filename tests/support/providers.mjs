import assert from 'node:assert/strict';
import { readFileSync, readdirSync, writeFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { serve } from '../../site/scripts/browser-host.mjs';
import { test } from 'node:test';
import { join } from 'node:path';
import { pathToFileURL } from 'node:url';
import { execFileSync } from 'node:child_process';
import { project } from './adapter-project.mjs';

for (const name of ['react', 'solid', 'vue', 'svelte']) test(name + ' production SSR and hydration', async t => {
  const dir = project(t, name);
  const put = (file, value) => writeFileSync(join(dir, file), value);
  const ext = ['vue', 'svelte'].includes(name) ? 'ts' : 'tsx';
  put('tsconfig.json', JSON.stringify({
    compilerOptions: { strict: true, noEmit: true, module: 'ESNext', moduleResolution: 'bundler',
      target: 'ES2022', types: ['node'], jsx: name === 'solid' ? 'preserve' : 'react-jsx',
      jsxImportSource: name === 'solid' ? 'solid-js' : undefined },
    include: ['*.ts', '*.tsx', '*.svelte'],
  }));
  put('index.html', '<!DOCTYPE html><html lang="LANG"><head><meta charset="utf-8"></head><body><main>SSR</main><script>window.original=document.querySelector("button")</script>' +
    '<script type="module" src="/client.' + ext + '"></script></body></html>');
  if (name === 'solid') put('vite.config.ts', 'import solid from "vite-plugin-solid"; export default { plugins: [solid({ ssr: true })] };');
  function run(tool, ...args) {
    execFileSync(join(dir, 'node_modules/.bin', tool), args, { cwd: dir, stdio: 'inherit' });
  }
  if (name === 'svelte') run('svelte-check', '--tsconfig', './tsconfig.json');
  else if (name === 'react') {
    run('tsc', '--noEmit', 'false', '--declaration', '--emitDeclarationOnly', '--outDir', 'types');
    put('consumer.ts', `import { catalog, type Locale } from "./types/catalog.js";
const locales: readonly Locale[] = ["en", "fr"];
const expected: readonly ("en" | "fr")[] = catalog.locales;
for (const locale of locales) catalog.createLinguini(locale).hello({ name: "Ada" });
// @ts-expect-error Declarations must preserve callable message parameters.
catalog.createLinguini("fr").hello(false);
`);
    run('tsc');
  } else run('tsc');
  run('vite', 'build', '--outDir', 'client');
  run('vite', 'build', '--ssr', 'server.' + ext, '--outDir', 'server');
  const { render } = await import(pathToFileURL(join(dir, 'server/server.js')));
  const html = readFileSync(join(dir, 'client/index.html'), 'utf8');
  const locales = ['en', 'fr'];
  const output = await Promise.all(locales.map(locale => render(locale)));
  for (const [i, locale] of locales.entries()) {
    assert.match(output[i], i ? /Bonjour Ada/ : /Hello Ada/);
    assert.doesNotMatch(output[i], i ? /Hello Ada/ : /Bonjour Ada/);
    put('client/' + locale + '.html', html.replace('LANG', locale).replace('SSR', () => output[i]));
  }
  for (const file of readdirSync(join(dir, 'client/assets'))) {
    assert.doesNotMatch(readFileSync(join(dir, 'client/assets', file), 'utf8'), /HIDDEN_EN|HIDDEN_FR/);
  }
  const origin = await serve(t, { outputRoot: join(dir, 'client') });
  const { chromium } = createRequire(join(dir, 'package.json'))('@playwright/test');
  const browser = await chromium.launch({ headless: true });
  t.after(() => browser.close());
  for (const locale of locales) {
    const page = await browser.newPage();
    page.setDefaultTimeout(5000);
    const errors = [];
    const chunks = [];
    page.on('pageerror', error => errors.push(error.message));
    page.on('console', message => {
      if (['error', 'warning'].includes(message.type())) errors.push(message.text());
    });
    page.on('request', request => {
      if (request.url().includes('/greeting-')) chunks.push(request.url());
    });
    await page.goto(origin + '/' + locale + '.html', { waitUntil: 'networkidle' });
    const text = locale === 'en' ? 'Hello Ada' : 'Bonjour Ada';
    const other = locale === 'en' ? 'Bonjour Ada' : 'Hello Ada';
    assert.equal(chunks.length, 1);
    const button = page.getByRole('button');
    assert.equal(await button.innerText(), text);
    await button.press('Enter');
    await page.getByText(other, {exact: true}).waitFor();
    await button.click();
    await page.getByText(text, {exact: true}).waitFor();
    assert.equal(chunks.length, 2);
    assert.equal(new Set(chunks).size, 2);
    assert.equal(await button.evaluate(element => element === window.original), true);
    assert.deepEqual(errors, []);
    await page.close();
  }
});

test('Svelte remounts a cached lazy route after an inactive locale switch', async t => {
  const dir = project(t, 'svelte-lazy', ['--svelte']);
  execFileSync(join(dir, 'node_modules/.bin/vite'), ['build'], { cwd: dir, stdio: 'inherit' });
  const assets = join(dir, 'dist/assets');
  const french = readdirSync(assets).filter(name => readFileSync(join(assets, name), 'utf8').includes('HIDDEN_FR'));
  assert.equal(french.length, 1);
  const origin = await serve(t, { outputRoot: join(dir, 'dist') });
  const { chromium } = createRequire(join(dir, 'package.json'))('@playwright/test');
  const browser = await chromium.launch({ headless: true });
  t.after(() => browser.close());
  for (const scenario of ['normal', 'interrupt', 'cached']) {
    const interrupt = scenario === 'interrupt';
    const page = await browser.newPage();
    page.setDefaultTimeout(5000);
    const errors = [];
    page.on('pageerror', error => errors.push(error.message));
    const pending = Promise.withResolvers();
    let requests = 0;
    await page.route('**/' + french[0], async route => {
      requests++;
      await pending.promise;
      await route.continue();
    });
    const click = name => page.getByRole('button', { name }).click();
    await page.goto(scenario === 'cached' ? origin + '?cached' : origin);
    await page.getByText('Hello Ada', { exact: true }).waitFor();
    await click('Toggle');
    await page.locator('p').waitFor({ state: 'detached' });
    await click('French');
    await page.waitForLoadState('networkidle');
    assert.equal(requests, 0, 'unmounted messages stay unloaded');

    const loading = page.waitForRequest('**/' + french[0]);
    await click('Toggle');
    await loading;
    if (scenario === 'cached') {
      assert.equal(await page.locator('p').textContent(), '');
      assert.equal(await page.locator('small').textContent(), '');
    } else {
      assert.equal(await page.locator('p, small, output').count(), 0);
    }
    if (interrupt) await click('English');
    const received = page.waitForResponse('**/' + french[0]);
    pending.resolve();
    await received;
    if (interrupt) {
      await page.waitForLoadState('networkidle');
      assert.equal(await page.locator('p').textContent(), 'Hello Ada');
      assert.equal(await page.locator('output').textContent(), 'Hello Ada / HIDDEN_EN');
      await click('French');
    }
    await page.getByText('Bonjour Ada', { exact: true }).waitFor();
    assert.equal(await page.locator('small').textContent(), 'HIDDEN_FR');
    if (scenario === 'normal') assert.equal(await page.locator('output').textContent(), 'Bonjour Ada / HIDDEN_FR');
    await click('Toggle');
    await click('English');
    await click('Toggle');
    await page.getByText('Hello Ada', { exact: true }).waitFor();
    assert.equal(requests, 1);
    assert.deepEqual(errors, []);
    await page.close();
  }
});

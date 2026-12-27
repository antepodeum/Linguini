import assert from 'node:assert/strict';
import { cpSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { serve } from '../../site/scripts/browser-host.mjs';
import { test } from 'node:test';
import { join } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { execFileSync } from 'node:child_process';
import { runCompiler } from '../../site/scripts/compiler.mjs';
import { installAdapter } from '../../site/benchmark/workspace.mjs';

const fixture = fileURLToPath(new URL('../fixtures/providers/', import.meta.url));
for (const name of ['react', 'solid', 'vue']) test(name + ' production SSR and hydration', async t => {
  const dir = mkdtempSync(join(process.env.BLOOM, name + '-provider-'));
  t.after(() => rmSync(dir, {recursive: true, force: true}));
  const template = join(process.env.BLOOM, 'apps-benchmark/vite-' + name + '-base-app');
  installAdapter(dir, template, ['web', name]);
  for (const file of ['linguini.toml', 'schema', 'locales', 'catalog.ts']) {
    cpSync(join(fixture, file), join(dir, file), { recursive: true });
  }
  cpSync(join(fixture, name), dir, { recursive: true });
  const put = (file, value) => writeFileSync(join(dir, file), value);
  const ext = name === 'vue' ? 'ts' : 'tsx';
  put('package.json', '{"type":"module"}');
  put('tsconfig.json', JSON.stringify({
    compilerOptions: { strict: true, noEmit: true, module: 'ESNext', moduleResolution: 'bundler',
      target: 'ES2022', types: ['node'], jsx: name === 'solid' ? 'preserve' : 'react-jsx',
      jsxImportSource: name === 'solid' ? 'solid-js' : undefined },
    include: ['*.ts', '*.tsx'],
  }));
  put('index.html', '<!DOCTYPE html><html lang="LANG"><head><meta charset="utf-8"></head><body><main>SSR</main><script>window.original=document.querySelector("button")</script>' +
    '<script type="module" src="/client.' + ext + '"></script></body></html>');
  if (name === 'solid') put('vite.config.ts', 'import solid from "vite-plugin-solid"; export default { plugins: [solid({ ssr: true })] };');
  runCompiler(['build', '--no-bundler'], { cwd: dir });
  function run(tool, ...args) {
    execFileSync(join(dir, 'node_modules/.bin', tool), args, { cwd: dir, stdio: 'inherit' });
  }
  run('tsc');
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

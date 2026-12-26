import assert from 'node:assert/strict';
import { mkdir, mkdtemp, rm, writeFile } from 'node:fs/promises';
import { createRequire } from 'node:module';
import { join } from 'node:path';
import { performance } from 'node:perf_hooks';
import { brotliCompressSync, gzipSync } from 'node:zlib';
import { build, version as vite } from 'vite';
import linguini from '@antepodeum/linguini-vite';
import { runCompiler } from './compiler.mjs';

const require = createRequire(import.meta.url);
const output = join(import.meta.dirname, '../.svelte-kit/linguini');
await mkdir(output, { recursive: true });
const root = await mkdtemp(join(output, 'bench-'));
const labels = ['Shipping', 'Billing', 'Payment', 'Order', 'Address', 'Tracking', 'Returns', 'Delivery'];
const count = 24;
const keys = Array.from({ length: count }, (_, i) => 'line_' + i);
const text = (i) => labels[i % labels.length] + ' ' + (i + 1) + ' for ';
const messages = (prefix) => Object.fromEntries(keys.map((key, i) => [key, prefix + text(i) + '{{name}}']));
const resources = {
  en: { cart: messages(''), account: messages('ACCOUNT_ONLY_') },
  fr: { cart: messages('FRENCH_ONLY_'), account: messages('FRENCH_ONLY_ACCOUNT_ONLY_') }
};

async function project() {
  await mkdir(join(root, 'src'));
  await mkdir(join(root, 'linguini/schema'), { recursive: true });
  await writeFile(join(root, 'linguini.toml'), `[project]
name = "benchmark"
default_locale = "en"
locales = ["en", "fr"]

[paths]
schema = "linguini/schema"
locale = "linguini/locale"

[targets.ts]
out = "generated"

[targets.ts.bundler]
sources = ["src"]
`);
  for (const section of ['cart', 'account']) {
    await writeFile(join(root, 'linguini/schema', section + '.lgs'),
      keys.map(key => key + '(name: String)').join('\n'));
    const dir = join(root, 'linguini/locale', section);
    await mkdir(dir, { recursive: true });
    for (const [locale, catalog] of Object.entries(resources)) {
      await writeFile(join(dir, locale + '.lgl'), keys.map(key =>
        key + ' = ' + catalog[section][key].replace('{{name}}', '{name}')).join('\n'));
    }
  }
}

function consumers(size) {
  const page = keys.slice(0, size);
  const render = expression => 'export function render(name) {return [' + page.map(expression).join(',') + '];}';
  function i18next(data) {
    return `import {createInstance} from 'i18next';
      const i18n = createInstance();
      i18n.init({lng:"en",fallbackLng:false,initAsync:false,defaultNS:"cart",
        interpolation:{escapeValue:false},resources:${JSON.stringify(data)}});
      ${render(key => 'i18n.t("' + key + '", {name})')}`;
  }
  return {
    native: render((_, i) => JSON.stringify(text(i)) + ' + name'),
    linguini: 'import {lgl} from "$linguini";\n' + render(key => 'lgl.cart.' + key + '(name)'),
    scoped: i18next({ en: { cart: Object.fromEntries(page.map(key => [key, resources.en.cart[key]])) } }),
    eager: i18next(resources)
  };
}

function timing(render) {
  const samples = [];
  let checksum = 0;
  for (let round = 0; round < 9; round++) {
    const start = performance.now();
    for (let i = 0; i < 250; i++) checksum += render('Ada' + i)[0].length;
    if (round >= 2) samples.push(performance.now() - start);
  }
  assert.ok(checksum > 0);
  return Number(samples.sort((a, b) => a - b)[3].toFixed(3));
}

async function measure(id, size) {
  const result = await build({
    configFile: false, root, logLevel: 'silent',
    plugins: id === 'linguini' ? [linguini({ buildOnStart: false })] : [],
    build: {
      write: false, minify: true, target: 'es2022', modulePreload: false,
      rollupOptions: { input: join(root, 'src', id + size + '.js'), preserveEntrySignatures: 'strict' }
    }
  });
  assert.equal(result.output.length, 1, id);
  const [{ code, imports, dynamicImports }] = result.output;
  assert.deepEqual([...imports, ...dynamicImports], []);
  const { render } = await import('data:text/javascript;base64,' + Buffer.from(code).toString('base64'));
  for (const name of ['Ada', 'Mila & 李']) {
    assert.deepEqual(render(name), keys.slice(0, size).map((_, i) => text(i) + name));
  }
  const metrics = {
    id, bytes: Buffer.byteLength(code), gzip: gzipSync(code).length, br: brotliCompressSync(code).length,
    otherLocale: code.includes('FRENCH_ONLY_'), otherPage: code.includes('ACCOUNT_ONLY_'),
    ms: timing(render)
  };
  assert.equal(metrics.otherLocale, id === 'eager');
  assert.equal(metrics.otherPage, id === 'eager');
  if (size < count) assert.equal(code.includes(text(size)), id === 'eager');
  return metrics;
}

try {
  await project();
  const scenarios = [1, 8, count];
  for (const size of scenarios) {
    for (const [id, source] of Object.entries(consumers(size))) {
      await writeFile(join(root, 'src', id + size + '.js'), source);
    }
  }
  runCompiler(['build'], { cwd: root });
  const versions = {
    linguini: runCompiler(['--version'], { cwd: root }).stdout.trim().split(' ').at(-1),
    i18next: require('i18next/package.json').version, vite, node: process.version
  };
  const results = [];
  for (const size of scenarios) {
    const rows = [];
    for (const id of Object.keys(consumers(size))) rows.push(await measure(id, size));
    results.push({ size, rows });
    console.log(size + ' messages');
    console.table(rows);
  }
  await writeFile(join(output, 'benchmark.json'), JSON.stringify({ versions, results }));
} finally {
  await rm(root, { recursive: true, force: true });
}

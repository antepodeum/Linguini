import assert from 'node:assert/strict';
import { copyFileSync, readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { pathToFileURL } from 'node:url';
import { pages } from './catalog.mjs';
import { hosts, modesFor } from './hosts.mjs';

// The Korean and English fixtures can be byte-identical. Inspect the source
// modules in the downloaded chunks independently of Bloom's phrase counts.
export function chunkLocales(modules) {
  const locales = new Set();
  for (const id of modules) {
    const catalog = /^locales\/([^/]+)\//.exec(id);
    if (catalog) locales.add(catalog[1]);
    const message = /^bundler\/messages\/.*\/x([0-9a-f]+)\.js(?:\?|$)/.exec(id);
    if (message) locales.add(Buffer.from(message[1], 'hex').toString('utf8'));
  }
  return locales;
}

export function checkScripts(row, chunks, expected) {
  const locales = new Set();
  for (const file of row.bundleFiles) {
    if (file.type !== 'js') continue;
    assert.ok(chunks.has(file.url), 'Missing module information for ' + file.url);
    for (const locale of chunks.get(file.url)) locales.add(locale);
  }
  assert.deepEqual(locales, expected, row.path + ' script languages');
}

function instrument(app) {
  copyFileSync(new URL('./fixtures/record-locales.ts', import.meta.url), join(app, 'record-locales.ts'));
  const config = join(app, 'vite.config.ts');
  const code = readFileSync(config, 'utf8');
  assert.match(code, /plugins: \[/);
  writeFileSync(config, 'import recordLocales from "./record-locales";\n' +
    code.replace('plugins: [', 'plugins: [recordLocales, '));
}

if (import.meta.main) {
  const host = process.argv[2];
  const [framework] = hosts[host];
  const root = join(process.env.BLOOM, 'apps-benchmark');
  const read = path => JSON.parse(readFileSync(path, 'utf8'));
  for (const mode of modesFor(host)) {
    const app = join(root, framework + '-' + mode, 'linguini-app');
    if (process.argv[3] === '--record') {
      instrument(app);
      continue;
    }
    const { name } = read(join(app, 'package.json'));
    const directory = join(process.env.BLOOM, 'results', name);
    const manifest = join(app, 'locale-modules.json');
    const modules = read(manifest);
    const chunks = new Map(Object.entries(modules).map(([url, ids]) => [url, chunkLocales(ids)]));
    const { locales } = await import(pathToFileURL(join(app, 'generated/locale.js')));
    const languages = new Set(locales);
    assert.equal(languages.size, 10, name);
    assert.deepEqual(new Set([...chunks.values()].flatMap(set => [...set])), languages, name);
    for (const locale of ['en', 'fr']) {
      const file = join(directory, 'pages-bundle-' + locale + '.json');
      const { results } = read(file);
      assert.deepEqual(results.map(row => row.page).sort(), pages.toSorted(), file);
      const expected = mode.endsWith('static') ? languages : new Set([locale]);
      for (const row of results) checkScripts(row, chunks, expected);
      console.error(name, locale, results.length, 'routes checked against', languages.size, 'languages');
    }
    copyFileSync(manifest, join(directory, 'locale-modules.json'));
  }
}

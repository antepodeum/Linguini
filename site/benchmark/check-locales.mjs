import assert from 'node:assert/strict';
import { copyFileSync, readFileSync, readdirSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { pathToFileURL } from 'node:url';
import { identifier, pages, scopeKeys, usedMessages } from './catalog.mjs';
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

// Short strings can disappear from the module graph through inlining. Compare
// the actual slots, including duplicates, against the original Bloom catalog.
async function checkSvelteSlots(app, rows, chunks, locale) {
  const src = join(app, 'src');
  const sources = readdirSync(src, { recursive: true }).filter(file => file.endsWith('.svelte'))
    .map(file => [file.replaceAll('\\', '/'), readFileSync(join(src, file), 'utf8').replaceAll('l.main.', 'l.')]);
  const original = join(app, '../../vite-svelte-static/paraglide-js-app/locales', locale + '.json');
  const catalog = JSON.parse(readFileSync(original, 'utf8'));
  const keys = Object.keys(catalog);
  const layout = sources.filter(([file]) => /^components\/(Header|Footer|ThemeToggle)\.svelte$/.test(file));
  const content = sources.filter(entry => !layout.includes(entry));
  const layoutFields = usedMessages(layout.map(([, code]) => code).join('\n'));
  const shared = keys.filter(key => layoutFields.has(identifier(key)));
  const routes = scopeKeys(keys, content);
  for (const row of rows) {
    const values = [];
    for (const file of row.bundleFiles) {
      if (file.type !== 'js' || !chunks.get(file.url)?.has(locale)) continue;
      const { messages } = await import(pathToFileURL(join(app, 'dist', file.url)));
      for (const value of messages) values.push(typeof value === 'function' ? value('auto') : value);
    }
    const expected = [...shared, ...routes[row.page]].map(key => catalog[key].replace('{mode}', 'auto'));
    assert.deepEqual(values.sort(), expected.sort(), row.path + ' translation slots');
  }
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
      if (host === 'svelte' && mode === 'dynamic') await checkSvelteSlots(app, results, chunks, locale);
      console.error(name, locale, results.length, 'routes checked against', languages.size, 'languages');
    }
    copyFileSync(manifest, join(directory, 'locale-modules.json'));
  }
}

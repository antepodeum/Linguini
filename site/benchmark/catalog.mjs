import assert from 'node:assert/strict';
import { mkdirSync, readFileSync, readdirSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { pathToFileURL } from 'node:url';
import { runCompiler } from '../scripts/compiler.mjs';

export const pages = ['home', 'about', 'blog', 'careers', 'contact', 'faq', 'pricing', 'products', 'settings', 'team'];
export const identifier = key => key.replace(/[A-Z]/g, c => '_' + c.toLowerCase())
  .replace(/[.-]/g, '_').replace(/_+/g, '_');

function flatten(entries, prefix = '', result = {}) {
  for (const [key, value] of Object.entries(entries)) {
    if (key === '$schema') continue;
    if (typeof value === 'string') result[prefix + key] = value;
    else flatten(value, prefix + key + '.', result);
  }
  return result;
}

export function readCatalogs(folder) {
  const inputs = {};
  for (const file of readdirSync(folder).filter(name => name.endsWith('.json'))) {
    inputs[file.slice(0, -5)] = flatten(JSON.parse(readFileSync(join(folder, file), 'utf8')));
  }
  assert.equal(Object.keys(inputs).length, 10);
  // Paraglide's English catalog lacks the Copy button referenced by all React apps.
  if ('api-access-section.copy' in inputs.fr && !('api-access-section.copy' in inputs.en)) {
    const reference = join(process.env.BLOOM, 'apps-benchmark/vite-react-static/react-i18next-app/src/i18n/locales/en.json');
    inputs.en['api-access-section.copy'] = JSON.parse(readFileSync(reference, 'utf8')).apiAccessSection.copy;
  }
  const keys = Object.keys(inputs.en).sort();
  assert.equal(new Set(keys.map(identifier)).size, keys.length, 'ambiguous generated identifier');
  return { inputs, keys };
}

export function scopeKeys(keys, sources, { bareNotFound = false } = {}) {
  const groups = {};
  for (const page of [...pages, 'not_found']) {
    const used = new Set();
    const usesBanner = [...sources].some(([file, code]) =>
      file.startsWith('components/pages/' + page + '/') && code.includes('<MockBanner'));
    for (const [file, code] of sources) {
      if (bareNotFound && page === 'not_found' && !file.startsWith('pages/NotFound')) continue;
      if (file.startsWith('components/pages/') && !file.startsWith('components/pages/' + page + '/')) continue;
      if (file.startsWith('pages/NotFound') && page !== 'not_found') continue;
      if (file.startsWith('components/MockBanner') && !usesBanner) continue;
      for (const match of code.matchAll(/\bl\.(\w+)/g)) used.add(match[1]);
      if (code.includes('faq_list_q${i}')) {
        for (let i = 1; i <= 8; i++) for (const k of ['q', 'a']) used.add('faq_list_' + k + i);
      }
    }
    groups[page] = keys.filter(key => used.has(identifier(key)));
    assert.ok(groups[page].length > 0 && groups[page].length < keys.length, page);
  }
  return groups;
}

const parameter = value => value.match(/\{(\w+)\}/)?.[1];

export async function compileCatalogs(dir, {inputs}, groups) {
  const locales = Object.keys(inputs);
  const schema = join(dir, 'linguini/schema');
  mkdirSync(schema, {recursive: true});
  for (const [group, selected] of Object.entries(groups)) {
    const folder = join(dir, 'linguini/locale', group);
    mkdirSync(folder, {recursive: true});
    writeFileSync(join(schema, group + '.lgs'), selected.map(key => {
      const arg = parameter(inputs.en[key]);
      return identifier(key) + (arg ? '(' + arg + ': String)' : '');
    }).join('\n') + '\n');
    for (const locale of locales) {
      writeFileSync(join(folder, locale + '.lgl'), selected.map(key => {
        // The nested React fixtures omit some non-English entries. Match the source fallback.
        const value = inputs[locale][key] ?? inputs.en[key];
        return identifier(key) + ' = ' + (parameter(value) ? value : JSON.stringify(value));
      }).join('\n') + '\n');
    }
  }
  writeFileSync(join(dir, 'linguini.toml'), `[project]
name = "bloom"
default_locale = "en"
locales = ${JSON.stringify(locales)}
[paths]
schema = "linguini/schema"
locale = "linguini/locale"
[targets.ts]
out = "generated"
`);
  runCompiler(['build', '--no-bundler'], {cwd: dir, stdio: ['ignore', 'ignore', 'pipe']});
  for (const [group, selected] of Object.entries(groups)) {
    for (const locale of locales) {
      const messages = (await import(pathToFileURL(join(dir, 'generated/locales', locale, group + '.js'))))[group];
      assert.equal(Object.keys(messages).length, selected.length);
      for (const key of selected) {
        const value = messages[identifier(key)];
        const expected = inputs[locale][key] ?? inputs.en[key];
        assert.equal(typeof value === 'function' ? value('sample') : value,
          expected.replace(/\{\w+\}/g, 'sample'), locale + '/' + group + '/' + key);
      }
    }
  }
}

// Build explicit import edges so the bundler can see exactly which modules belong to a route.
export function catalogSource(locales, groups, mode, root = '../generated') {
  const dynamic = mode.endsWith('dynamic');
  const scoped = mode.startsWith('scoped-');
  const imports = [];
  const records = [];
  const put = (path, code) => records.push([path, code]);
  for (const group of groups) {
    const entries = [];
    const eager = [];
    for (const locale of locales) {
      const path = JSON.stringify(root + '/locales/' + locale + '/' + group + '.js');
      if (dynamic) entries.push(`${locale}: () => import(${path}).then(m => m.${group})`);
      else {
        eager.push(`import { ${group} as ${locale} } from ${path};`);
        entries.push(locale);
      }
    }
    if (!dynamic && scoped) {
      put(group + '.ts', [...eager, `export default { ${entries.join(', ')} };`].join('\n'));
      imports.push(`const ${group} = () => import("./${group}").then(m => m.default);`);
    } else {
      imports.push(...eager, `const ${group} = { ${entries.join(', ')} };`);
    }
  }
  const route = scoped ? `const pages = { ${groups.join(', ')} };
export function pageKey(path: string) {
  const slug = path.split("/")[2] || "home";
  return Object.hasOwn(pages, slug) ? slug as keyof typeof pages : "not_found";
}` : 'export function pageKey(_path: string) { return "main" as const; }';
  const select = scoped ? 'pages[key]' : 'main';
  const read = dynamic ? select + '[locale]()' : scoped ? '(await pages[key]())[locale]' : 'main[locale]';
  put('messages.ts', [...imports, route,
    `export const locales = ${JSON.stringify(locales)} as const;`,
    'export type Locale = typeof locales[number];',
    'export type Page = ReturnType<typeof pageKey>;',
    `export ${mode === 'static' ? '' : 'async '}function messages(key: Page, locale: Locale) { return ${read}; }`,
  ].join('\n'));
  return records;
}

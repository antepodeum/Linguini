import assert from 'node:assert/strict';
import { mkdirSync, readFileSync, readdirSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { identifier } from './catalog.mjs';

const read = file => readFileSync(file, 'utf8');

// Bloom's Paraglide app has one named function per string and flat locale files.
export function component(source) {
  return source
    .replace(/import \{ m \} from "[^"]+\/paraglide\/messages";/, 'import { l } from "$linguini";')
    .replace(/  import .*setParaglideLocale.*\n/, '  import { getCurrentLocale } from "$linguini/svelte-locale.svelte.js";\n')
    .replace(/  \/\/ Paraglide messages[^;]+;\n/, '')
    .replace(/ +setParaglideLocale\(locale, .*\n/g, '')
    // The URL can change before the selected translations finish loading.
    .replace('document.documentElement.lang = locale;', 'if (getCurrentLocale() === locale) document.documentElement.lang = locale;')
    .replace(/  const faqNums =[^]*?\n  \}\)\);/, () => {
      const pairs = Array.from({ length: 8 }, (_, i) =>
        '    { q: l.main.faq_list_q' + (i + 1) + ', a: l.main.faq_list_a' + (i + 1) + ' }');
      return '  const faqs = $derived([\n' + pairs.join(',\n') + '\n  ]);';
    })
    .replace(/const results = (\[[^]*?\n  \]);/, 'const results = $derived($1);')
    .replace(/\bm\.(\w+)\(\)/g, (_, key) => 'l.main.' + identifier(key))
    .replace('m.themeToggle_labelOther({ mode })', 'l.main.theme_toggle_label_other(mode)');
}

export function catalogs(dir, template) {
  const locales = readdirSync(join(template, 'locales')).map(file => file.slice(0, -5));
  const catalog = locale => JSON.parse(read(join(template, 'locales', locale + '.json')));
  const keys = Object.keys(catalog('en')).sort();
  assert.equal(keys.length, 267);
  assert.equal(locales.length, 10);
  mkdirSync(join(dir, 'linguini/schema'), { recursive: true });
  mkdirSync(join(dir, 'linguini/locale/main'), { recursive: true });
  writeFileSync(join(dir, 'linguini/schema/main.lgs'), keys.map(key =>
    identifier(key) + (key === 'themeToggle_labelOther' ? '(mode: String)' : '')
  ).join('\n') + '\n');
  for (const locale of locales) {
    const data = catalog(locale);
    assert.deepEqual(Object.keys(data).sort(), keys);
    writeFileSync(join(dir, 'linguini/locale/main', locale + '.lgl'),
      keys.map(key => {
        // Quoted Linguini text is literal. Preserve the fixture's interpolation.
        const text = key === 'themeToggle_labelOther' ? data[key] : JSON.stringify(data[key]);
        return identifier(key) + ' = ' + text;
      }).join('\n') + '\n');
  }
  return locales;
}

import assert from 'node:assert/strict';
import { cpSync, mkdirSync, readFileSync, readdirSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { runCompiler } from '../scripts/compiler.mjs';
import { modesFor } from './hosts.mjs';
import { preparePage } from './svelte-page.mjs';
import { installAdapter } from './workspace.mjs';

const root = resolve(process.env.BLOOM, 'apps-benchmark');
const template = join(root, 'vite-svelte-static/paraglide-js-app');
const read = file => readFileSync(file, 'utf8');
const packageRoot = fileURLToPath(new URL('../../packages/svelte/', import.meta.url));
const version = JSON.parse(read(join(packageRoot, 'package.json'))).version;

// Retain Bloom's router, rendering probes, markup and lazy component boundaries.
// Its Paraglide app already has one named function per string and flat locale files.
const identifier = key => key.replace(/[A-Z]/g, c => '_' + c.toLowerCase()).replace(/_+/g, '_');

function component(source) {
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

function catalogs(dir) {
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

for (const strategy of modesFor(process.argv[2] ?? 'svelte')) {
  const scoped = strategy === 'scoped-dynamic';
  const category = 'vite-svelte-' + strategy;
  const dir = join(root, category, 'linguini-app');
  mkdirSync(dir, { recursive: true });
  const put = (path, text) => writeFileSync(join(dir, path), text);
  for (const item of ['src', 'scripts', 'public', 'index.html', 'svelte.config.js', 'playwright.config.ts',
    'tsconfig.json', 'tsconfig.node.json', 'tsconfig.app.json', 'content-consistency.test.ts',
    'pages.test.ts', 'reactivity.test.ts', 'rendering.test.ts']) {
    cpSync(join(template, item), join(dir, item), {
      recursive: true,
      filter: file => file !== join(template, 'src/paraglide')
    });
  }
  const pkg = JSON.parse(read(join(template, 'package.json')));
  pkg.name = 'vite-svelte-linguini-' + strategy;
  delete pkg.scripts['compile:paraglide'];
  pkg.scripts.build = 'vite build';
  delete pkg.devDependencies['@inlang/paraglide-js'];
  delete pkg.devDependencies['@inlang/plugin-message-format'];
  delete pkg.devDependencies['@inlang/paraglide-vite'];
  pkg.dependencies['@antepodeum/linguini-svelte'] = version;
  if (scoped) {
    pkg.dependencies['@antepodeum/linguini-web'] = version;
    pkg.scripts['test:content'] += ' navigation.test.ts';
  }
  put('package.json', JSON.stringify(pkg, null, 2));
  installAdapter(dir, template, ['svelte', 'web']);
  const vite = read(join(root, 'vite-svelte-static/svelte-i18n-app/vite.config.ts'));
  put('vite.config.ts', scoped ? vite : 'import linguini from ' + JSON.stringify(join(packageRoot, 'dist/vite.js')) + ';\n' +
    vite
      .replace('tailwindcss(), svelte()', `tailwindcss(), linguini({
    buildOnStart: false,
    localeGroup(source) {
      // App imports Home, NotFound and the layout eagerly. Shared lazy components stay independent.
      if (['src/pages/NotFound.svelte', 'src/components/Header.svelte',
        'src/components/Footer.svelte', 'src/components/ThemeToggle.svelte'].includes(source)) return 'home';
      if (source.startsWith('src/components/pages/')) return source.split('/')[3];
    }
  }), svelte()`));
  const sources = new Map();
  for (const file of readdirSync(join(dir, 'src'), { recursive: true })) {
    if (!file.endsWith('.svelte')) continue;
    const source = component(read(join(dir, 'src', file)));
    assert.doesNotMatch(source, /paraglide|\bm\[|\bm\./i);
    sources.set(file.replaceAll('\\', '/'), source);
  }
  for (const script of ['pages.test.ts', 'reactivity.test.ts', 'rendering.test.ts',
    'scripts/measure-svelte-components.ts', 'scripts/measure-lib-size.ts']) {
    put(script, read(join(template, script)).replaceAll('vite-svelte-static', category));
  }
  if (scoped) {
    await preparePage({ dir, template, put, sources });
    continue;
  }
  for (const [file, source] of sources) put(join('src', file), source);
  const main = read(join(template, 'src/main.ts'));
  put('src/main.ts', 'import "./language";\n' + main);
  put('src/language.ts', `import { initializeCurrentLocale, setLocale } from "$linguini/svelte-locale.svelte.js";
import { pathname } from "./lib/routerStore";

let previous: string | undefined;
pathname.subscribe(path => {
  const locale = path.split("/")[1] || "en";
  if (previous === undefined) initializeCurrentLocale(locale);
  else if (locale !== previous) void setLocale(locale);
  previous = locale;
});
`);
  put('scripts/EmptyComponent.svelte', `<script lang="ts">
  import { l } from "$linguini";
</script>
{l.main.header_home}
`);
  const locales = catalogs(dir);
  put('linguini.toml', `[project]
name = "bloom"
default_locale = "en"
locales = ${JSON.stringify(locales)}

[paths]
schema = "linguini/schema"
locale = "linguini/locale"

[targets.ts]
out = "generated"

[targets.ts.bundler]
sources = ["src", "scripts/EmptyComponent.svelte"]
locale_loading = "${strategy === 'static' ? 'eager' : 'dynamic'}"
`);
  runCompiler(['build', '--svelte'], { cwd: dir, stdio: ['ignore', 'ignore', 'inherit'] });
  for (const locale of locales) {
    const { main } = await import(pathToFileURL(join(dir, 'generated/locales', locale, 'main.js')));
    const original = JSON.parse(read(join(template, 'locales', locale + '.json')));
    for (const [key, text] of Object.entries(original)) {
      const value = main[identifier(key)];
      assert.equal(typeof value === 'function' ? value('auto') : value,
        text.replace('{mode}', 'auto'), locale + '/' + key);
    }
  }
}

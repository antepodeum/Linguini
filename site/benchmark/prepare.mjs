import { identifier } from './catalog.mjs';
import { catalogs, component } from './svelte-source.mjs';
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
  if (scoped) pkg.dependencies['@antepodeum/linguini-web'] = version;
  if (scoped || strategy === 'dynamic') pkg.scripts['test:content'] += ' navigation.test.ts';
  if (strategy === 'dynamic') {
    put('svelte.config.js', 'export default { compilerOptions: { experimental: { async: true } } };\n');
    put('navigation.test.ts', read(new URL('./fixtures/svelte-mount.test.ts', import.meta.url)));
  }
  put('package.json', JSON.stringify(pkg, null, 2));
  installAdapter(dir, template, ['svelte', 'web']);
  const vite = read(join(root, 'vite-svelte-static/svelte-i18n-app/vite.config.ts'));
  put('vite.config.ts', scoped ? vite : 'import linguini from ' + JSON.stringify(join(packageRoot, 'dist/vite.js')) + ';\n' +
    vite
      .replace('tailwindcss(), svelte()', `tailwindcss(), linguini({
    buildOnStart: false,${strategy === 'dynamic' ? '\n    deferLocaleUntilMount: true,' : ''}
    localeGroup(source) {
      if (['src/components/Header.svelte', 'src/components/Footer.svelte',
        'src/components/ThemeToggle.svelte'].includes(source)) return 'layout';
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
  // Eager catalogs can update in the same reactive flush as the router.
  put('src/language.ts', strategy === 'static' ? `import { setCurrentLocale } from "$linguini/svelte-locale.svelte.js";
import { pathname } from "./lib/routerStore";

pathname.subscribe(path => setCurrentLocale(path.split("/")[1] || "en"));
` : `import { initializeCurrentLocale, setLocale } from "$linguini/svelte-locale.svelte.js";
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
  const locales = catalogs(dir, template);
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

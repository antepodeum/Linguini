import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { catalogSource, compileCatalogs, readCatalogs, scopeKeys } from './catalog.mjs';
import { probes } from './probes.mjs';

const fixture = file => readFileSync(new URL('./fixtures/' + file, import.meta.url), 'utf8');

function scope(file) {
  if (file === 'pages/NotFound.svelte') return 'not_found';
  if (file === 'components/MockBanner.svelte') return 'banner';
  return file.startsWith('components/pages/') ? file.split('/')[2] : 'layout';
}

function bind(file, code) {
  return code
    .replace('import { l } from "$linguini";',
      'import { useLinguini } from "$lib/bindings";\n  const current = useLinguini<"' + scope(file) + '">();')
    .replaceAll('l.main.', 'current.l.')
    .replace('  import { getCurrentLocale } from "$linguini/svelte-locale.svelte.js";\n', '')
    .replace('if (getCurrentLocale() === locale) document', 'document');
}

export async function preparePage({ dir, template, put, sources }) {
  const tsconfig = JSON.parse(readFileSync(join(template, 'tsconfig.app.json'), 'utf8'));
  tsconfig.compilerOptions.paths['$lib/*'] = ['./src/lib/*'];
  tsconfig.compilerOptions.strict = true;
  put('tsconfig.app.json', JSON.stringify(tsconfig, null, 2) + '\n');
  const catalogs = readCatalogs(join(template, 'locales'));
  const references = new Map([...sources].map(([file, code]) => [file, code.replaceAll('l.main.', 'l.')]));
  // Bloom renders its Svelte 404 outside the layout.
  const groups = scopeKeys(catalogs.keys, references, { bareNotFound: true });
  await compileCatalogs(dir, catalogs, groups);
  for (const [file, code] of catalogSource(Object.keys(catalogs.inputs), Object.keys(groups), 'scoped-dynamic')) {
    put('src/' + file, code);
  }
  put('src/lib/bindings.ts', fixture('svelte-bindings.ts'));
  put('src/client.ts', fixture('client.ts'));
  put('src/language.ts', fixture('svelte-page.ts'));
  put('navigation.test.ts', fixture('svelte-navigation.test.ts'));
  const router = readFileSync(join(template, 'src/lib/routerStore.ts'), 'utf8');
  assert.match(router, /export const route = derived/);
  put('src/lib/routerStore.ts', router
    .replace('derived, writable', 'writable')
    .replace('import { parsePath } from "./path";', 'import { bindRoute } from "../language";')
    .replace('export const route = derived(pathname, (p) => parsePath(p));',
      'export const { route, store } = await bindRoute(pathname, navigate);'));
  for (const [file, source] of sources) {
    let code = bind(file, source);
    if (file === 'components/Layout.svelte' || file.startsWith('pages/')) {
      const scope = file === 'components/Layout.svelte' ? 'layout' : 'page';
      code = code.replace('<script lang="ts">', `<script lang="ts">
  import { store } from "$lib/routerStore";
  import { provideLinguini } from "$lib/bindings";
  provideLinguini(store("${scope}"));`);
    } else if (file === 'App.svelte') {
      // Keep Bloom's legacy reactive router and its lazy component boundaries.
      code = '<svelte:options runes={false} />\n' + code
        .replace('typeof import("*.svelte").default', 'typeof Home');
    }
    put('src/' + file, code);
  }
  probes({ host: 'svelte', put }, 'scoped-dynamic');
}

import assert from 'node:assert/strict';
import { basename, dirname, relative } from 'node:path/posix';
import { identifier, usedMessages } from './catalog.mjs';
import { serverCatalogs } from './server-catalogs.mjs';
import { fixture } from './vite-app.mjs';

// Solid components can read a translation while constructing a local array.
// Run those initializers only once the selected namespace is available.
function solidConsumer(code, name) {
  const match = /export default function (\w+)\(\) \{\n  const current = useLinguini\(\);/.exec(code);
  assert.ok(match, name);
  return code.replace(match[0], `import { createResource, Show as WhenReady } from "solid-js";
export default function ${match[1]}() {
  const current = useLinguini();
  const [messages] = createResource(() => current().locale, catalog.prepareLinguini);
  return <WhenReady when={messages()} keyed>{render}</WhenReady>;
}

function render(messages: Awaited<ReturnType<typeof catalog.prepareLinguini>>) {`)
    .replaceAll('current().l.', 'messages.' + name + '.')
    .replaceAll('current().l[', 'messages.' + name + '[');
}

function layoutClient(target) {
  const layout = fixture('layout.ts');
  const vue = target === 'vite-vue';
  const store = fixture(vue ? 'vue-store.ts' : 'layout-store.ts');
  if (target === 'vite-solid') return layout + '\n' + store;
  return layout.replace('import { createLocaleStore,', 'import { createPageSession, createLocaleStore,') +
    '\n' + (vue ? store : store.replace('createLocaleStore(source, locale)', 'createLocaleStore(createPageSession(source), locale)'));
}

// Keep each dictionary on the same import edge as the component that renders it.
// The framework router decides when to load that component.
export function componentCatalogs(app, keys, sources, target, scoped, dynamic = false) {
  const next = target === 'nextjs';
  const base = next ? '' : 'src/';
  const bindings = next ? 'i18n/' : base;
  const store = target === 'tanstack-start-react' ? 'page-store' : 'client';
  const groups = new Map();
  const readers = new Map();
  const mounted = dynamic && target === 'vite-react';
  const server = !dynamic && (next || target === 'tanstack-start-react') ? serverCatalogs(app, next) : null;
  const controlled = !dynamic && target === 'vite-react';
  const routed = dynamic && target === 'tanstack-start-react';
  const solid = target === 'vite-solid';
  const vue = target === 'vite-vue';
  const prepareLayout = dynamic && target.startsWith('vite-');
  for (const [file, code] of sources) {
    if (!code.includes('const { l } = useLinguini()') && !code.includes('const current = useLinguini()'))
      continue;
    const used = usedMessages(code);
    if (!used.size) continue;
    const path =
      target === 'tanstack-start-react' && file === 'pages/NotFound.tsx'
        ? 'src/routes/__root.tsx'
        : base + file;
    // A scoped route shares one namespace between all of its leaf components.
    // Layout and banner imports stay independent of the current route.
    const page = file.match(/^components\/pages\/(\w+)\//)?.[1];
    const component = identifier(basename(path).split('.')[0]).replace(/^_+/, '');
    const name = scoped && page ? page : component;
    const selected = keys.filter((key) => used.has(identifier(key)));
    assert.equal(selected.length, used.size, path);
    if (!groups.has(name)) groups.set(name, new Set());
    for (const key of selected) groups.get(name).add(key);
    if (server) {
      app.put(path, server.component(file, name, page, code, used));
      continue;
    }
    const layout = prepareLayout && /^components\/(Header|Footer|ThemeToggle)\.(tsx|vue)$/.test(file);
    if (dynamic) readers.set(name, layout);
    const catalog = dynamic
      ? relative(dirname(path), bindings + 'messages-' + name)
      : relative(dirname(path), 'generated/catalogs/' + name + '.static.js');
    const binding = !dynamic || layout ? 'messages' : solid || vue ? 'catalog' : 'useMessages';
    const statement = 'import ' + binding + ' from "' + (catalog.startsWith('.') ? catalog : './' + catalog) + '";';
    let source = code.replace(/import \{ [^}]*useLinguini[^}]* \} from [^;]+;/, (binding) => {
      if (!routed) return binding + '\n' + statement;
      if (binding.includes('LinguiniProvider')) return binding.replace(', useLinguini', '') + '\n' + statement;
      return statement;
    });
    assert.ok(source.includes(statement), path);
    if (layout) {
      source = source
        .replace('const { l } = useLinguini();', 'const l = messages(useLinguini().locale).' + name + ';')
        .replace(/current\(\)\.l\b/g, 'messages(current().locale).' + name)
        .replace(/current\.value\.l\b/g, 'messages(current.value.locale).' + name)
        .replace(/current\.l\b/g, 'messages(current.locale).' + name);
    } else if (dynamic && vue) {
      // The keyed Vue layout remounts setup for each locale.
      source = source
        .replace('const current = useLinguini();', `import { onScopeDispose } from "vue";
const { locale, l } = useLinguini().value;
onScopeDispose(l.mount(catalog.prepareLinguini));
const messages = await catalog.prepareLinguini(locale);`)
        .replace(/current(?:\.value)?\.l\b/g, 'messages.' + name);
    } else if (dynamic && solid) {
      source = solidConsumer(source, name);
    } else if (dynamic) {
      const state = routed ? '' : mounted ? 'useLinguini()' : 'useLinguini().locale';
      source = source.replace('const { l } = useLinguini();', `const l = useMessages(${state}).${name};`);
      assert.ok(source.includes('useMessages(' + state + ')'), path);
    } else if (controlled) {
      source = source.replace('import { useLinguini }', 'import { useLocale }')
        .replace('const { l } = useLinguini();', 'const l = messages[useLocale()];');
    } else if (app.host === 'vue') {
      source = source
        .replace(/current\.value\.l\b/g, 'messages[current.value.locale]')
        .replace(/current\.l\b/g, 'messages[current.locale]');
    } else if (app.host === 'solid') {
      source = source.replace(/current\(\)\.l\b/g, 'messages[current().locale]');
    } else {
      source = source.replace('const { l } = useLinguini();', 'const l = messages[useLinguini().locale];');
    }
    app.put(path, source);
  }
  server?.finish();
  for (const [name, layout] of readers) {
    const [factory, module] = layout
      ? ['pageCatalog', './client']
      : solid || vue
        ? ['createPageCatalog', '@antepodeum/linguini-web/catalog']
        : [mounted ? 'createMountedPageHook' : 'createPageHook', '@antepodeum/linguini-react/router'];
    app.put(bindings + 'messages-' + name + '.ts', `import { ${factory} } from "${routed ? './bindings' : module}";
import page from "../generated/catalogs/${name}.js";
export default ${layout ? 'pageCatalog().include' : factory}(page);
`);
  }
  if (!controlled) app.put(bindings + store + '.ts', prepareLayout ? layoutClient(target) : fixture('static.ts'));
  app.put(bindings + 'messages.ts', 'export * from "../generated/locale.js";\n');
  return Object.fromEntries(Array.from(groups, ([name, keys]) => [name, [...keys]]));
}

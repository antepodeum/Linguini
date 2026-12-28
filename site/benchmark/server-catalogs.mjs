import assert from 'node:assert/strict';
import { basename } from 'node:path';
import { pages } from './catalog.mjs';
import { fixture } from './vite-app.mjs';

// Catalogs stay on the server. Resolve calls with literal arguments there,
// so no compiled function ever has to cross the serialization boundary.
export function serverCatalogs(app, next, dynamic) {
  const base = next ? 'i18n/' : 'src/';
  const fields = new Map();
  const scopes = new Map();
  const calls = new Map();
  const components = new Map();
  const banners = new Set();

  function component(file, name, page, code, used) {
    const scope = page ?? (file.startsWith('pages/') ? 'not_found' : 'layout');
    if (!scopes.has(scope)) scopes.set(scope, new Set());
    scopes.get(scope).add(name);
    if (!fields.has(name)) fields.set(name, new Set());
    for (const field of used) fields.get(name).add(field);
    components.set(basename(file), [name]);
    if (code.includes('<MockBanner')) banners.add(file);
    return code.replaceAll('useLinguini', 'useMessages')
      .replace('const { l } = useMessages();', 'const l = useMessages();')
      .replace(/l\.(\w+)\((\{ \w+: "[^"]+" \})\)/g, (_, field, args) => {
        if (!calls.has(name)) calls.set(name, new Map());
        assert.ok(!calls.get(name).has(field), field);
        calls.get(name).set(field, args);
        return 'l.' + field;
      });
  }

  function projection(names, locale) {
    const entries = new Map();
    for (const name of names) {
      for (const field of fields.get(name)) {
        const args = calls.get(name)?.get(field);
        const source = locale ? `${name}[${locale}]` : name;
        entries.set(field, `${field}: ${source}.${field}${args ? '(' + args + ')' : ''}`);
      }
    }
    return [...entries.values()].join(',\n    ');
  }

  function reader(names) {
    if (!dynamic) return `(locale: Locale) => ({
    ${projection(names, 'locale')}
  })`;
    const loads = Array.from(names, name => `${name}.prepareLinguini(locale)`);
    if (loads.length === 1) return `(locale: Locale) => ${loads[0]}`;
    const parts = Array.from(names, name => name + 'Text');
    return `async (locale: Locale) => {
    const [${parts.join(', ')}] = await Promise.all([${loads.join(', ')}]);
    return { ${parts.map(part => '...' + part).join(', ')} };
  }`;
  }

  function finish() {
    scopes.get('layout').delete('mock_banner');
    for (const file of banners) {
      scopes.get(file.split('/')[2]).add('mock_banner');
      components.get(basename(file)).push('mock_banner');
    }
    components.get('Header.tsx').push(...components.get('ThemeToggle.tsx'));
    const layout = reader(scopes.get('layout'));
    scopes.delete('layout');
    for (const page of pages) assert.ok(scopes.has(page), page);
    app.put(base + 'messages.server.ts', [
      'import type { Locale } from "../generated/locale.js";',
      ...(dynamic ? ['import { createPageCatalog } from "@antepodeum/linguini-web/catalog";'] : []),
      ...Array.from(fields.keys(), name => dynamic
        ? `import ${name}Page from "../generated/catalogs/${name}.js";`
        : `import ${name} from "../generated/catalogs/${name}.static.js";`),
      ...(dynamic ? Array.from(fields.keys(), name =>
        `const ${name} = createPageCatalog(${name}Page, ({ ${name} }) => ({
    ${projection([name])}
}));`) : []),
      `export const layoutMessages = ${layout};`,
      'export const pageMessages = {',
      ...Array.from(scopes, ([page, names]) => `  ${page}: ${reader(names)},`),
      '};',
    ].join('\n'));
    const bindings = base + 'bindings.ts';
    const client = next ? fixture('next-static.ts') : app.read(bindings);
    app.put(bindings, client + '\n' + fixture('server-bindings.ts'));
    const probe = 'scripts/EmptyComponent.tsx';
    app.put(probe, next ? fixture('next-empty.tsx') : app.read(probe)
      .replace('function Example()', fixture('server-bindings.ts') + '\nfunction Example()')
      .replace('{useLinguini().l.home}', '{useLinguini().l.home}{useMessages().title}')
      .replace('<Example />', '<MessagesProvider value={{title: "Title"}}><Example /></MessagesProvider>'));
    // Charge each isolated component for the English text it receives as props,
    // including the shared banner and toggle rendered by its children.
    const samples = {};
    for (const [file, names] of components) {
      const statements = names.map(name =>
        `import { ${name} as text_${name} } from "../generated/locales/en/${name}.js";\nconst ${name} = { en: text_${name} };`);
      app.put('scripts/' + file + '.ts', statements.join('\n') + '\nexport default { ' + projection(names, '"en"') + ' };');
      samples[file] = './scripts/' + file + '.ts';
    }
    const script = 'scripts/measure-components.ts';
    const imports = fixture('server-probe.ts')
      .replace('SAMPLE_PATHS', JSON.stringify(samples))
      .replace('BINDINGS', base + 'bindings');
    app.put(script, app.read(script)
      .replace('measureComponents({', imports + '\nmeasureComponents({')
      .replace('import Component from', '${importMessages(componentPath)}\n    import Component from')
      .replace('<Component />', '<MessagesProvider value={messages}><Component /></MessagesProvider>'));
    if (next) linkServerPages(app, dynamic);
    else linkServerLoader(app, dynamic);
  }
  return { component, finish };
}

function linkServerPages({read, put}, dynamic) {
  const wait = dynamic ? 'await ' : '';
  const layout = 'app/[locale]/layout.tsx';
  put(layout, `import { MessagesProvider } from "../../i18n/bindings";
import { layoutMessages } from "../../i18n/messages.server";
` + read(layout)
    .replace('<AppProviders>', `<AppProviders><MessagesProvider value={${wait}layoutMessages(locale)}>`)
    .replace('</AppProviders>', '</MessagesProvider></AppProviders>'));
  for (const page of pages) {
    const home = page === 'home';
    const path = 'app/[locale]/' + (home ? '' : page + '/') + 'page.tsx';
    const root = home ? '../..' : '../../..';
    const code = read(path).replace(/export default function (\w+)\(\) \{\s+return \(/,
      `export default async function $1({ params }: { params: Promise<{ locale: string }> }) {
  const locale = await getLocale(params);
  return (
    <MessagesProvider value={${wait}pageMessages.${page}(locale)}>`)
      .replace(/\n  \);\s*}\s*$/, '\n    </MessagesProvider>\n  );\n}\n');
    assert.match(code, /<\/MessagesProvider>/);
    put(path, `import { createNextLinguini } from "@antepodeum/linguini-next";
import { pageCatalog } from "${root}/i18n/client";
import { MessagesProvider } from "${root}/i18n/bindings";
import { pageMessages } from "${root}/i18n/messages.server";
const { getLocale } = createNextLinguini(pageCatalog());
` + code);
  }
}

function linkServerLoader({read, put}, dynamic) {
  const loader = fixture('tanstack-messages.ts');
  put('src/messages.functions.ts', dynamic ? loader
    .replace('({ data }): Record<string, string>', 'async ({ data }): Promise<Record<string, string>>')
    .replace('return { ...layoutMessages(locale), ...pageMessages[key](locale) };',
      `const [layout, content] = await Promise.all([layoutMessages(locale), pageMessages[key](locale)]);
    return { ...layout, ...content };`) : loader);
  const root = 'src/routes/__root.tsx';
  put(root, 'import { loadMessages } from "../messages.functions";\n' + read(root)
    .replace('LinguiniProvider, useMessages', 'LinguiniProvider, MessagesProvider, useMessages')
    .replace('  head: () =>', `  loader: {
    staleReloadMode: "blocking",
    handler: ({ location }) => loadMessages({ data: location.pathname }),
  },
  shouldReload: true,
  head: () =>`)
    .replace('  const source = pageCatalog();', '  const source = pageCatalog();\n  const messages = Route.useLoaderData();')
    .replace('<Header />', '<MessagesProvider value={messages}><Header />')
    .replace('<Footer />', '<Footer /></MessagesProvider>'));
}

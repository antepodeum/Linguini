import assert from 'node:assert/strict';
import { basename, dirname, relative } from 'node:path/posix';
import { identifier, usedMessages } from './catalog.mjs';
import { fixture } from './vite-app.mjs';

// Keep each dictionary on the same import edge as the component that renders it.
// The framework router decides when to load that component.
export function staticComponents(app, keys, sources, target, scoped) {
  const next = target === 'nextjs';
  const base = next ? '' : 'src/';
  const bindings = next ? 'i18n/' : base;
  const store = target === 'tanstack-start-react' ? 'page-store' : 'client';
  const groups = new Map();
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
    const page = scoped && file.match(/^components\/pages\/(\w+)\//);
    const name = page ? page[1] : identifier(basename(path).split('.')[0]).replace(/^_+/, '');
    const selected = keys.filter((key) => used.has(identifier(key)));
    assert.equal(selected.length, used.size, path);
    if (!groups.has(name)) groups.set(name, new Set());
    for (const key of selected) groups.get(name).add(key);
    const catalog = relative(dirname(path), 'generated/catalogs/' + name + '.static.js');
    const statement = 'import messages from "' + catalog + '";';
    let source = code.replace(/import \{ [^}]*useLinguini[^}]* \} from [^;]+;/, '$&\n' + statement);
    assert.ok(source.includes(statement), path);
    if (app.host === 'vue') {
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
  app.put(bindings + store + '.ts', fixture('static.ts'));
  app.put(bindings + 'messages.ts', 'export * from "../generated/locale.js";\n');
  for (const path of [
    bindings + 'bindings.ts',
    ...(next
      ? ['app/[locale]/layout.tsx', 'components/AppProviders.tsx']
      : target === 'tanstack-start-react'
        ? ['src/routes/__root.tsx']
        : []),
  ]) {
    app.put(
      path,
      app
        .read(path)
        .replace(/import \{ pageKey \} from [^;]+;\n/, '')
        .replace('pageCatalog(pageKey("/en"))', 'pageCatalog()')
        .replace('pageCatalog(pageKey(usePathname()))', 'pageCatalog()')
        .replace('pageCatalog(pageKey(useLocation().pathname))', 'pageCatalog()')
        .replace('import { useParams, usePathname }', 'import { useParams }')
        .replace('import { useLocation } from "@tanstack/react-router";\n', '')
        .replace(/\/\/ Each page is compiled[^]*/, 'export const useLinguini = client.useLinguini;\n')
    );
  }
  return Object.fromEntries(Array.from(groups, ([name, keys]) => [name, [...keys]]));
}

import assert from 'node:assert/strict';
import { readdirSync } from 'node:fs';
import { join } from 'node:path';
import { fixture } from './vite-app.mjs';
import { linkComponent } from './vite-components.mjs';

export function linkRouterComponents({dir, put, read}, keys, mode, router) {
  const next = router === 'next';
  const base = next ? '' : 'src/';
  const module = next ? 'i18n/' : '';
  const render = file => fixture(file)
    .replaceAll('createRouterAdapter', next ? 'createNextClient' : 'createTanStackLinguini')
    .replace('linguini-ROUTER', next ? 'linguini-next/client' : 'linguini-tanstack-start');
  // TanStack Start reserves src/client.ts for the hydration entry.
  const store = next ? 'client' : 'page-store';
  put(base + module + store + '.ts', fixture('client.ts'));
  put(base + module + 'bindings.ts', render('router.ts').replace('./client', './' + store));
  put('scripts/EmptyComponent.tsx', render('router-empty.tsx'));
  put('scripts/LibWrapper.tsx', 'export default function Wrapper({children}: {children: React.ReactNode}) {return <>{children}</>}');
  const sources = new Map();
  for (const file of readdirSync(join(dir, base, 'components'), {recursive: true})) {
    if (!file.endsWith('.tsx') || file === 'AppProviders.tsx') continue;
    const filename = 'components/' + file;
    let code = read(base + filename);
    if (file === 'LocaleSwitcher.tsx') {
      code = code.replace(/import \{ use(?:Params|Navigate)[^]*?paraglide\/runtime";/,
        `import { useLinguini } from "../${module}bindings";
import { locales, type Locale } from "../${module}messages";`)
        .replace(/  const params = useParams[^]*?  const getLocaleName/,
          '  const { locale, setLocale } = useLinguini();\n\n  const getLocaleName')
        .replace(/  const handleLocaleChange[^]*?\n  \};/, '')
        .replace('handleLocaleChange(e.target.value)', 'setLocale(e.target.value as Locale)');
    } else {
      code = linkComponent(code, 'react', keys).replace('/bindings"', '/' + module + 'bindings"');
      const scope = file === 'MockBanner.tsx' ? 'banner' : file.match(/^pages\/(\w+)\//)?.[1];
      if (mode.startsWith('scoped-') && scope) {
        code = code.replace('useLinguini()', 'useLinguini<"' + scope + '">()');
      }
    }
    assert.doesNotMatch(code, /paraglide|\bm\["/, file);
    put(base + filename, code);
    sources.set(filename, code);
  }
  return sources;
}

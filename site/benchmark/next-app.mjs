import assert from 'node:assert/strict';
import { readdirSync } from 'node:fs';
import { join } from 'node:path';
import { fixture } from './vite-app.mjs';
import { linkComponent } from './vite-components.mjs';

export function linkNext({ dir, read, put }, keys, mode) {
  put('i18n/client.ts', fixture('client.ts'));
  put('i18n/bindings.ts', fixture('next.ts'));
  const layout = 'app/[locale]/layout.tsx';
  put(layout, read(layout)
    .replace('import { cache } from "react";\n', '')
    .replace(/import \{ notFound \}[^]*?paraglide\/runtime.js";/, `import { createNextLinguini } from "@antepodeum/linguini-next";
import { pageCatalog } from "../../i18n/client";
import { pageKey } from "../../i18n/messages";
import { getTextDirection } from "../../generated/locale.js";`)
    .replace(/\/\/ needed for SSG[^]*?const THEME_INIT_SCRIPT/, `const { getLocale, generateStaticParams } = createNextLinguini(pageCatalog(pageKey("/en")));
export { generateStaticParams };

const THEME_INIT_SCRIPT`)
    .replace(/\/\/ scopes the locale[^]*?export default/, 'export default')
    .replace(/  const \{ locale \} = await params;[^]*?ssrLocale\(\).locale = locale;/, '  const locale = await getLocale(params);')
    .replace('lang={getLocale()} dir={getTextDirection()}', 'lang={locale} dir={getTextDirection(locale)}'));
  const sources = new Map();
  for (const file of readdirSync(join(dir, 'components'), {recursive: true})) {
    if (!file.endsWith('.tsx')) continue;
    const filename = 'components/' + file;
    let code = read(filename);
    if (file === 'AppProviders.tsx') {
      code = code.replace('import { useParams }', 'import { useParams, usePathname }')
        .replace('import { setLocale } from "../paraglide/runtime";', `import { LinguiniProvider } from "../i18n/bindings";
import { pageCatalog } from "../i18n/client";
import { pageKey } from "../i18n/messages";`)
        .replace('    setLocale(locale as any, { reload: false });\n', '')
        .replace('  return <>{children}</>;', `  const source = pageCatalog(pageKey(usePathname()));
  return <LinguiniProvider source={source}>{children}</LinguiniProvider>;`);
    } else if (file === 'LocaleSwitcher.tsx') {
      code = code.replace(/import \{ useParams[^]*?paraglide\/runtime";/, `import { useLinguini } from "../i18n/bindings";
import { locales, type Locale } from "../i18n/messages";`)
        .replace(/  const params = useParams\(\);[^]*?const router = useRouter\(\);/, '  const { locale, setLocale } = useLinguini();')
        .replace(/  const handleLocaleChange[^]*?\n  \};/, '')
        .replace('handleLocaleChange(e.target.value)', 'setLocale(e.target.value as Locale)');
    } else {
      code = linkComponent(code, 'react', keys).replace('/bindings"', '/i18n/bindings"');
      const scope = file === 'MockBanner.tsx' ? 'banner' : file.match(/^pages\/(\w+)\//)?.[1];
      if (mode.startsWith('scoped-') && scope) {
        code = code.replace('useLinguini()', 'useLinguini<"' + scope + '">()');
      }
    }
    assert.doesNotMatch(code, /paraglide|\bm\["/, file);
    put(filename, code);
    sources.set(filename, code);
  }
  put('scripts/EmptyComponent.tsx', fixture('next-empty.tsx'));
  put('scripts/measure-lib-size.ts', read('scripts/measure-lib-size.ts')
    .replace('scripts/Wrapper.tsx', 'scripts/LibWrapper.tsx'));
  put('scripts/LibWrapper.tsx', 'export default function Wrapper({children}: {children: React.ReactNode}) {return <>{children}</>}');
  return sources;
}

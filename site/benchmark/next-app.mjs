import { linkRouterComponents } from './router-components.mjs';

export function linkNext(app, keys, mode) {
  const { read, put } = app;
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
  const providers = 'components/AppProviders.tsx';
  put(providers, read(providers).replace('import { useParams }', 'import { useParams, usePathname }')
        .replace('import { setLocale } from "../paraglide/runtime";', `import { LinguiniProvider } from "../i18n/bindings";
import { pageCatalog } from "../i18n/client";
import { pageKey } from "../i18n/messages";`)
        .replace('    setLocale(locale as any, { reload: false });\n', '')
        .replace('  return <>{children}</>;', `  const source = pageCatalog(pageKey(usePathname()));
  return <LinguiniProvider source={source}>{children}</LinguiniProvider>;`));
  put('scripts/measure-lib-size.ts', read('scripts/measure-lib-size.ts')
    .replace('scripts/Wrapper.tsx', 'scripts/LibWrapper.tsx'));
  return linkRouterComponents(app, keys, mode, 'next');
}

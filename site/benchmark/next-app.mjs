import { linkRouterComponents } from './router-components.mjs';

export function linkNext(app, keys, mode) {
  const { read, put } = app;
  const layout = 'app/[locale]/layout.tsx';
  put(layout, read(layout)
    .replace('import { cache } from "react";\n', '')
    .replace(/import \{ notFound \}[^]*?paraglide\/runtime.js";/, `import { createNextLinguini } from "@antepodeum/linguini-next";
import { pageCatalog } from "../../i18n/client";
import { getTextDirection } from "../../generated/locale.js";`)
    .replace(/\/\/ needed for SSG[^]*?const THEME_INIT_SCRIPT/, `const { getLocale, generateStaticParams } = createNextLinguini(pageCatalog());
export { generateStaticParams };

const THEME_INIT_SCRIPT`)
    .replace(/\/\/ scopes the locale[^]*?export default/, 'export default')
    .replace(/  const \{ locale \} = await params;[^]*?ssrLocale\(\).locale = locale;/, '  const locale = await getLocale(params);')
    .replace('lang={getLocale()} dir={getTextDirection()}', 'lang={locale} dir={getTextDirection(locale)}'));
  const providers = 'components/AppProviders.tsx';
  let provider = read(providers).replace('    setLocale(locale as any, { reload: false });\n', '');
  const runtime = 'import { setLocale } from "../paraglide/runtime";';
  if (mode === 'server') {
    provider = provider.replace(runtime, '');
  } else {
    provider = provider
      .replace(runtime, `import { LinguiniProvider } from "../i18n/bindings";
import { pageCatalog } from "../i18n/client";`)
      .replace('  return <>{children}</>;', `  const source = pageCatalog();
  return <LinguiniProvider source={source}>{children}</LinguiniProvider>;`);
  }
  put(providers, provider);
  put('scripts/measure-lib-size.ts', read('scripts/measure-lib-size.ts')
    .replace('scripts/Wrapper.tsx', 'scripts/LibWrapper.tsx'));
  return linkRouterComponents(app, keys, 'next');
}

import { writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { apps, read, replace, json, languages, original, dictionary } from './files.mjs';

function alignProducts(i18next) {
  const header = join(i18next, 'components/pages/products/ProductsHeader.tsx');
  replace(
    header,
    'import { useTranslation }',
    'import MockBanner from "../../MockBanner";\nimport { useTranslation }'
  );
  replace(
    header,
    '<header className="mb-10 text-center">',
    '<header className="mb-10 text-center">\n      <MockBanner />'
  );
  for (const locale of languages) {
    const file = join(i18next, 'i18n/locales', locale + '.json');
    const messages = JSON.parse(read(file));
    messages['products.productsHeader.exploreOurSuiteOfTools'] = dictionary(
      join(original, 'locales', locale),
      'messages'
    )['products-header.toolsAndServicesToStreamline'];
    json(file, messages);
  }
}

export function alignI18next(host) {
  if (host === 'tanstack') {
    for (const mode of ['static', 'dynamic']) {
      const dir = join(apps, 'tanstack-start-react-' + mode);
      // The actual provider in __root passes the request locale. A second global
      // i18next instance initialized in English overrides it during SSR and hydration.
      const adapter = join(dir, 'intlayer-compat-react-i18next-app/src');
      const router = join(adapter, 'router.tsx');
      writeFileSync(router, read(router).replace('import "./i18n/i18n";\n', ''));
      const route = join(adapter, 'routes/$locale/route.tsx');
      writeFileSync(
        route,
        read(route)
          .replace(/import .* from "#\/i18n\/.*";\n/g, '')
          .replace(/  (beforeLoad|loader):[^]*?  component: Outlet,/, '  component: Outlet,')
      );
    }

    return;
  }
  const i18next = join(apps, 'nextjs-dynamic/intlayer-compat-next-i18next-app');
  alignProducts(i18next);
  alignProducts(join(apps, 'nextjs-dynamic/next-i18next-app'));

  // Use the route locale on the server as well as after hydration.
  const providers = join(i18next, 'components/AppProviders.tsx');
  writeFileSync(
    providers,
    read(providers)
      .replace(
        'import { I18nextProvider, useTranslation } from "react-i18next";',
        'import { IntlayerProvider } from "react-intlayer";'
      )
      .replace(
        /import i18n from [^]*?export default function AppProviders/,
        'export default function AppProviders'
      )
      .replace(
        /<I18nextProvider i18n=\{i18n\}>\s*<LocaleSync locale=\{locale\} \/>/,
        '<IntlayerProvider locale={locale}>'
      )
      .replace('</I18nextProvider>', '</IntlayerProvider>')
  );
}

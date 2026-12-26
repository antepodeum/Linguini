import type { LinguiniWebOptions } from '@antepodeum/linguini-web';

export const linguiniPolicy = {
  routing: { localePrefix: 'always' },
  locale: { switch: { writesPath: true, writesCookie: true, writesLocalStorage: true } },
  cookie: { name: 'LINGUINI_SITE_LOCALE', path: '/', secure: false },
  localStorage: { key: 'LINGUINI_SITE_LOCALE' },
  routes: { exclude: ['/_app/**', '/favicon.ico', '/robots.txt'] },
} satisfies LinguiniWebOptions;

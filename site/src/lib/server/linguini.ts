import { createServer } from '@antepodeum/linguini-sveltekit/server';
import { base } from '$app/paths';
import { createWebLocaleI18n, pathLocale, cookieLocale, requestLanguage } from '@antepodeum/linguini-web';
import * as locale from '$linguini/locale.js';
import { linguiniPolicy } from '$lib/linguini-policy.js';

const web = createWebLocaleI18n(locale, {
  ...linguiniPolicy,
  locale: {
    ...linguiniPolicy.locale,
    sources: [pathLocale(), cookieLocale(), requestLanguage()],
  },
}, { base });

export const { handle, load } = createServer(web);

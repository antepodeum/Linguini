import type { Reroute } from '@sveltejs/kit';
import { createWebLocaleI18n, pathLocale } from '@antepodeum/linguini-web';
import type { LinguiniLocaleRuntime, LinguiniWebEnvironment, LinguiniWebOptions, LinguiniWebRouting } from '@antepodeum/linguini-web';

/** Use locale paths by default. Storage and header negotiation are opt-in. */
export function createI18n<Locale extends string>(
  locale: LinguiniLocaleRuntime<Locale>,
  options: LinguiniWebOptions = {},
  environment: LinguiniWebEnvironment = {},
) {
  const web = createWebLocaleI18n(locale, {
    ...options,
    locale: { ...options.locale, sources: options.locale?.sources ?? [pathLocale()] },
  }, environment);
  return { web, reroute: createReroute(web) };
}

export function createReroute<Locale extends string>(web: LinguiniWebRouting<Locale>): Reroute {
  return ({url}) => {
    if (web.shouldExclude(url)) return undefined;
    const path = web.delocalizePathname(url.pathname);
    return path === url.pathname ? undefined : path;
  };
}

export type { PagePayload, SerializedLinguiniContext } from './types.js';

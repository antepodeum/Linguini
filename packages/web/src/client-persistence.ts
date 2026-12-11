import { serializeLocaleCookie } from './cookie.js';
import type { SetLocaleOptions } from './client.js';
import type { LinguiniWebRouting } from './types.js';

type SwitchOptions = Pick<SetLocaleOptions, 'cookie'>;
type CookieOptions<Locale extends string> = {
  persistLocale?: (locale: Locale) => void | Promise<void>;
};

/** Persistence before and after the new locale becomes observable. */
export interface LocalePersistence<Locale extends string> {
  prepare?(locale: Locale, input: SwitchOptions): Promise<void> | undefined;
  commit?(locale: Locale, input: SwitchOptions): void;
}

/** Persist locale changes with a browser cookie or an application callback. */
export function browserCookiePersistence<Locale extends string>(
  web: LinguiniWebRouting<Locale>,
  options: CookieOptions<Locale> = {},
): Required<LocalePersistence<Locale>> {
  return {
    prepare(locale, input) {
      if (input.cookie === false || !web.options.locale.switch.writesCookie) return;
      if (options.persistLocale) return Promise.resolve(options.persistLocale(locale));
      if (web.options.cookie.httpOnly) {
        throw new TypeError('HttpOnly locale switching requires a server persistence callback');
      }
    },
    commit(locale, input) {
      if (input.cookie === false || !web.options.locale.switch.writesCookie || options.persistLocale) return;
      try { document.cookie = serializeLocaleCookie(web, locale, {httpOnly:false}); } catch { /* Cookies can be denied. */ }
    },
  };
}

/** Persist locale changes in browser storage when enabled by the application. */
export function browserStoragePersistence<Locale extends string>(
  web: LinguiniWebRouting<Locale>,
): Required<Pick<LocalePersistence<Locale>, 'commit'>> {
  return {
    commit(locale) {
      if (!web.options.locale.switch.writesLocalStorage) return;
      try { window.localStorage.setItem(web.options.localStorage.key, locale); } catch { /* Storage can be denied. */ }
    },
  };
}

export function defaultBrowserPersistence<Locale extends string>(
  web: LinguiniWebRouting<Locale>,
  options: CookieOptions<Locale>,
): LocalePersistence<Locale> {
  const cookie = browserCookiePersistence(web, options);
  const storage = browserStoragePersistence(web);
  return {
    prepare: cookie.prepare,
    commit(locale, input) {
      storage.commit(locale, input);
      cookie.commit(locale, input);
    },
  };
}

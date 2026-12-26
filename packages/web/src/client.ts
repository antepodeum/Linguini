import type { LinguiniWebRouting } from './types.js';
import { defaultBrowserPersistence } from './client-persistence.js';
import type { LocalePersistence } from './client-persistence.js';
export { browserCookiePersistence, browserStoragePersistence } from './client-persistence.js';
export type { LocalePersistence } from './client-persistence.js';

export interface LocaleState<Locale extends string> {
  getCurrentLocale(): Locale;
  setCurrentLocale(value: unknown): Locale;
  prepareLocale(value: unknown): Promise<Locale>;
  clearCurrentLocaleOverride?(): void;
}
export interface SetLocaleOptions<NavigationState extends object = Record<string, unknown>> {
  cookie?: boolean;
  navigate?: boolean;
  replaceState?: boolean;
  invalidateAll?: boolean;
  keepFocus?: boolean;
  noScroll?: boolean;
  state?: NavigationState;
}
type Navigate<NavigationState extends object> =
  (href: string, options: SetLocaleOptions<NavigationState>) => void | Promise<void>;

export interface LocaleControlOptions<Locale extends string, NavigationState extends object = Record<string, unknown>> {
  browser?: boolean;
  /** Replacing the authoritative request cancels changes that are still being prepared. */
  getRequestIdentity?: () => unknown;
  navigate?: Navigate<NavigationState>;
  persistLocale?: (locale: Locale) => void | Promise<void>;
  refresh?: () => void;
  destroy?: () => void;
}

export function createLocaleControl<Locale extends string, NavigationState extends object = Record<string, unknown>>(web: LinguiniWebRouting<Locale>, state: LocaleState<Locale>, options: LocaleControlOptions<Locale, NavigationState> = {}) {
  const browser = isBrowser(options);
  const persistence = browser ? defaultBrowserPersistence(web, options) : undefined;
  return localeControl(web, state, options, browser, persistence, navigateBrowser);
}

/** Create controls for a host that owns navigation. */
export function createLocaleControlWithNavigation<Locale extends string, NavigationState extends object = Record<string, unknown>>(
  web: LinguiniWebRouting<Locale>,
  state: LocaleState<Locale>,
  options: LocaleControlOptions<Locale, NavigationState> & { navigate: Navigate<NavigationState> },
) {
  const browser = isBrowser(options);
  const persistence = browser ? defaultBrowserPersistence(web, options) : undefined;
  return localeControl(web, state, options, browser, persistence);
}

/** Create controls with the host's navigation and selected persistence operations. */
export function createLocaleControlWithTransports<Locale extends string, NavigationState extends object = Record<string, unknown>>(
  web: LinguiniWebRouting<Locale>,
  state: LocaleState<Locale>,
  options: Omit<LocaleControlOptions<Locale, NavigationState>, 'persistLocale'> & {
    browser: boolean;
    navigate: Navigate<NavigationState>;
    persistence?: LocalePersistence<Locale>;
  },
) {
  return localeControl(web, state, options, options.browser, options.persistence);
}

function isBrowser(options: {browser?: boolean}): boolean {
  return options.browser ?? (typeof window !== 'undefined' && typeof document !== 'undefined');
}

function navigateBrowser(href: string, replace: boolean) {
  if (replace) window.location.replace(href);
  else window.location.assign(href);
}

function localeControl<Locale extends string, NavigationState extends object>(
  web: LinguiniWebRouting<Locale>,
  state: LocaleState<Locale>,
  options: LocaleControlOptions<Locale, NavigationState>,
  browser: boolean,
  persistence?: LocalePersistence<Locale>,
  fallbackNavigation?: (href: string, replace: boolean) => void,
) {
  let latestChange = 0;
  let destroyed = false;
  function isCurrent(change: number, request: unknown): boolean {
    return !destroyed && change === latestChange
      && (!options.getRequestIdentity || options.getRequestIdentity() === request);
  }
  async function setLocale(value: unknown, input: SetLocaleOptions<NavigationState> = {}): Promise<Locale> {
    if (browser && destroyed) return state.getCurrentLocale();
    const change = browser ? ++latestChange : 0;
    const request = browser ? options.getRequestIdentity?.() : undefined;
    const locale = await state.prepareLocale(value);
    if (!browser) return locale;
    if (!isCurrent(change,request)) return state.getCurrentLocale();
    const pending = persistence?.prepare?.(locale, input);
    if (pending) {
      await pending;
      if (!isCurrent(change,request)) return state.getCurrentLocale();
    }
    state.setCurrentLocale(locale);
    persistence?.commit?.(locale, input);
    const current = input.navigate !== false && web.options.locale.switch.writesPath
      ? window.location.href : undefined;
    if (current && !web.shouldExclude(current)) {
      const href = web.localizeHref(current, locale);
      if (options.navigate) {
        await options.navigate(href, input);
        if (destroyed || change !== latestChange) return state.getCurrentLocale();
        state.clearCurrentLocaleOverride?.();
      } else fallbackNavigation?.(href, input.replaceState ?? false);
    }
    options.refresh?.();
    return locale;
  }
  return {
    get locale() { return state.getCurrentLocale(); },
    get lang() { return state.getCurrentLocale(); },
    get direction() { return web.getTextDirection(state.getCurrentLocale()); },
    get textDirection() { return web.getTextDirection(state.getCurrentLocale()); },
    get htmlAttrs() { return web.htmlAttrs(state.getCurrentLocale()); },
    setLocale,
    localizeHref: (href:string, locale = state.getCurrentLocale(), input?:Record<string,unknown>) => web.localizeHref(href,locale,input),
    localizeUrl: (url:string|URL, locale = state.getCurrentLocale(), input?:Record<string,unknown>) => web.localizeUrl(url,locale,input),
    delocalizeUrl: web.delocalizeUrl,
    destroy() {destroyed=true;latestChange++;options.destroy?.();},
  };
}

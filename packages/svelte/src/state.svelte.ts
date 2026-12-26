import type {LocaleRuntime,LocaleState,LocaleStateOptions} from './types.js';

/** Reactive storage for already resolved locales. Readers don't need alias resolution. */
export function createLocaleStore<Locale extends string>(baseLocale: Locale) {
  let current = $state.raw(baseLocale);
  const loaders = new Set<(locale:Locale) => void|Promise<void>>();

  function registerLocaleLoader(loader:(locale:Locale) => void|Promise<void>): () => void {
    loaders.add(loader);
    let disposed = false;
    return () => {
      if (disposed) return;
      disposed = true;
      loaders.delete(loader);
    };
  }

  async function prepare(locale:Locale): Promise<Locale> {
    if (loaders.size === 1) {
      await loaders.values().next().value!(locale);
    } else if (loaders.size > 1) {
      await Promise.all([...loaders].map(loader => loader(locale)));
    }
    return locale;
  }

  return {
    getCurrentLocale: () => current,
    set(locale: Locale) {
      if (typeof window !== 'undefined') current = locale;
      return locale;
    },
    registerLocaleLoader,
    prepare,
  };
}

export function createLocaleState<Locale extends string>(runtime: LocaleRuntime<Locale>, options: LocaleStateOptions = {}): LocaleState<Locale> {
  const store = createLocaleStore(runtime.baseLocale);
  let hasClientOverride = $state(false);
  let overrideRequest = $state.raw<unknown>(undefined);
  const normalize = (value:unknown) => runtime.normalizeLocale(value) ?? runtime.baseLocale;
  function getCurrentLocale(): Locale {
    const requestLocale = options.getRequestLocale?.();
    // Server rendering always reads request context; a client override cannot leak between requests.
    if (typeof window === 'undefined') return normalize(requestLocale);
    const currentOverride = hasClientOverride
      && (!options.getRequestIdentity || options.getRequestIdentity() === overrideRequest);
    return currentOverride ? store.getCurrentLocale() : runtime.normalizeLocale(requestLocale) ?? store.getCurrentLocale();
  }
  function setCurrentLocale(value:unknown): Locale {
    const locale = normalize(value);
    if (typeof window !== 'undefined') {
      overrideRequest = options.getRequestIdentity?.();
      store.set(locale);
      hasClientOverride = true;
    }
    return locale;
  }
  function initializeCurrentLocale(value:unknown): Locale {
    const locale = normalize(value);
    if (typeof window !== 'undefined') {
      store.set(locale);
      hasClientOverride = false;
      overrideRequest = undefined;
    }
    return locale;
  }
  return {getCurrentLocale,setCurrentLocale,initializeCurrentLocale,
    registerLocaleLoader: store.registerLocaleLoader,
    async prepareLocale(value:unknown) { return store.prepare(normalize(value)); },
    clearCurrentLocaleOverride() {hasClientOverride=false;overrideRequest=undefined;},
  };
}

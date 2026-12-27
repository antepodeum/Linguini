/** A generated Linguini entry or a single route's compiled message modules. */
export interface Catalog<Locale extends string, Messages> {
  readonly baseLocale: Locale;
  createLinguini(locale: Locale): Messages;
  prepareLinguini?(locale: Locale): Promise<Messages>;
}

export interface RoutedCatalog<Locale extends string, Messages> extends Catalog<Locale, Messages> {
  readonly locales: readonly Locale[];
}

export interface Translation<Locale extends string, Messages> {
  readonly locale: Locale;
  readonly l: Messages;
  setLocale(locale: Locale): Promise<Locale>;
}

export interface LocaleStore<Locale extends string, Messages> {
  getSnapshot(): Translation<Locale, Messages>;
  subscribe(listener: () => void): () => void;
  setLocale(locale: Locale): Promise<Locale>;
}

/** Share only compiled modules. Create a separate store per request or mounted tree. */
export function createCatalog<Locale extends string, Messages extends object>(
  baseLocale: NoInfer<Locale>,
  sources: Record<Locale, () => Messages | Promise<Messages>>,
): RoutedCatalog<Locale, Messages> & { prepareLinguini(locale: Locale): Promise<Messages> } {
  const loaded = new Map<Locale, Messages>();
  const pending = new Map<Locale, Promise<Messages>>();

  function prepareLinguini(locale: Locale): Promise<Messages> {
    const ready = loaded.get(locale);
    if (ready) return Promise.resolve(ready);
    const active = pending.get(locale);
    if (active) return active;
    const task = Promise.resolve().then(() => {
      if (!Object.hasOwn(sources, locale)) throw new RangeError(`Unknown locale: ${locale}`);
      return sources[locale]();
    }).then(messages => {
      loaded.set(locale, messages);
      return messages;
    }).finally(() => pending.delete(locale));
    pending.set(locale, task);
    return task;
  }

  return {
    baseLocale,
    locales: Object.keys(sources) as Locale[],
    prepareLinguini,
    createLinguini(locale) {
      const messages = loaded.get(locale);
      if (!messages) throw new Error(`Prepare Linguini locale ${locale} before rendering`);
      return messages;
    },
  };
}

export function createLocaleStore<Locale extends string, Messages>(
  catalog: Catalog<Locale, Messages>,
  initial: NoInfer<Locale> = catalog.baseLocale,
): LocaleStore<Locale, Messages> {
  let snapshot = { locale: initial, l: catalog.createLinguini(initial), setLocale };
  const listeners = new Set<() => void>();
  let generation = 0;

  async function setLocale(locale: Locale): Promise<Locale> {
    const change = ++generation;
    if (snapshot.locale === locale) return locale;
    const l = catalog.prepareLinguini
      ? await catalog.prepareLinguini(locale)
      : catalog.createLinguini(locale);
    // A later navigation, including a return to the current locale, takes priority.
    if (change !== generation) return snapshot.locale;
    snapshot = { locale, l, setLocale };
    for (const listener of listeners) listener();
    return locale;
  }

  return {
    getSnapshot: () => snapshot,
    subscribe(listener) {
      listeners.add(listener);
      return () => { listeners.delete(listener); };
    },
    setLocale,
  };
}

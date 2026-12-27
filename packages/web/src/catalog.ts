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

interface PageModules<Locale extends string, Messages> {
  readonly baseLocale: NoInfer<Locale>;
  readonly sources: Record<Locale, () => Promise<{ default: Messages }>>;
}

export interface PreparedCatalog<Locale extends string, Messages> extends RoutedCatalog<Locale, Messages> {
  prepareLinguini(locale: Locale): Promise<Messages>;
}

/** Bind a generated namespace entry, with an optional projection for a shared component API. */
export function createPageCatalog<Locale extends string, Messages extends object>(
  page: PageModules<Locale, Messages>,
): PreparedCatalog<Locale, Messages>;
export function createPageCatalog<Locale extends string, Messages extends object, Selected extends object>(
  page: PageModules<Locale, Messages>,
  select: (messages: Messages) => Selected,
): PreparedCatalog<Locale, Selected>;
export function createPageCatalog<Locale extends string, Messages extends object, Selected extends object>(
  { baseLocale, sources }: PageModules<Locale, Messages>,
  select?: (messages: Messages) => Selected,
) {
  const loaders = Object.create(null) as Record<Locale, () => Promise<Messages | Selected>>;
  for (const locale of Object.keys(sources) as Locale[]) {
    loaders[locale] = async () => {
      const { default: messages } = await sources[locale]();
      const value = select ? select(messages) : messages;
      if ("then" in value && typeof value.then === "function") {
        throw new TypeError("Keep callable then messages inside their namespace");
      }
      return value;
    };
  }
  return createCatalog(baseLocale, loaders);
}

/** Share only compiled modules. Create a separate store per request or mounted tree. */
export function createCatalog<Locale extends string, Messages extends object>(
  baseLocale: NoInfer<Locale>,
  sources: Record<Locale, () => Messages | Promise<Messages>>,
): PreparedCatalog<Locale, Messages> {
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

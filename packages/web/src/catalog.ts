/** A generated Linguini entry or a single route's compiled message modules. */
export interface Catalog<Locale extends string, Messages> {
  readonly baseLocale: Locale;
  createLinguini(locale: Locale): Messages;
  prepareLinguini?(locale: Locale): Promise<Messages>;
}

export interface RoutedCatalog<Locale extends string, Messages> extends Catalog<Locale, Messages> {
  readonly locales: readonly Locale[];
  readLinguini?(locale: Locale): CatalogResource<Messages>;
}

export type CatalogResource<Messages> =
  | { readonly promise: Promise<Messages> }
  | { readonly promise: Promise<Messages>; readonly messages: Messages };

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

export interface PageModules<Locale extends string, Messages> {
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
  return cachedCatalog<Locale, Messages | Selected>(baseLocale, sources, async locale => {
    const { default: messages } = await sources[locale]();
    const value = select ? select(messages) : messages;
    if (hasCallableThen(value)) {
      throw new TypeError("Keep callable then messages inside their namespace");
    }
    return value;
  });
}

function hasCallableThen(value: unknown) {
  return value != null && (typeof value === "object" || typeof value === "function")
    && "then" in value && typeof value.then === "function";
}

// The loader may return a promise from another window or VM. A plain message
// object with a function called "then" cannot safely go through Promise.resolve.
function isPending<T>(value: T | Promise<T>): value is Promise<T> {
  if (value instanceof Promise) return true;
  if (!hasCallableThen(value)) return false;
  if (Object.prototype.toString.call(value) === "[object Promise]") return true;
  throw new TypeError("Keep callable then messages inside their namespace");
}

/** Keep the same promise across retries of a suspended render. */
function resources<Locale, Messages>(load: (locale: Locale) => Messages | Promise<Messages>) {
  const cache = new Map<Locale, CatalogResource<Messages>>();
  function read(locale: Locale) {
    const cached = cache.get(locale);
    if (cached) return cached;
    const value = load(locale);
    let resource: CatalogResource<Messages>;
    if (isPending(value)) {
      const promise = Promise.resolve(value);
      resource = { promise };
      promise.then(
        messages => cache.set(locale, { promise, messages }),
        () => cache.delete(locale),
      );
    } else {
      resource = { messages: value, promise: Promise.resolve(value) };
    }
    cache.set(locale, resource);
    return resource;
  }
  return { cache, read };
}

/** Reuse the catalog's own cache, including loads started outside the router. */
export function createCatalogReader<Locale extends string, Messages>(source: RoutedCatalog<Locale, Messages>) {
  if (source.readLinguini) return source.readLinguini.bind(source);
  return resources((locale: Locale) => source.prepareLinguini
    ? source.prepareLinguini(locale)
    : source.createLinguini(locale)).read;
}

/** Prepare statically mounted components in parallel before publishing a locale. */
export function createLayoutCatalog<Locale extends string>(
  { baseLocale, locales }: { baseLocale: NoInfer<Locale>; locales: readonly Locale[] },
) {
  const loaders: Array<(locale: Locale) => Promise<unknown>> = [];
  let sealed = false;
  const supported = Object.fromEntries(locales.map(locale => [locale, true])) as Record<Locale, true>;
  const catalog = cachedCatalog(baseLocale, supported, async locale => {
    sealed = true;
    await Promise.all(loaders.map(load => load(locale)));
  });

  function include<Messages extends object>(page: PageModules<Locale, Messages>) {
    if (sealed) throw new Error("Include layout catalogs before preparing the first locale");
    const component = createPageCatalog(page);
    loaders.push(component.prepareLinguini);
    return component.createLinguini;
  }

  return { ...catalog, include };
}

type PageLoader<Locale> = (locale: Locale) => Promise<unknown>;

export interface ActivePages<Locale extends string> {
  mount(load: PageLoader<Locale>): () => void;
  has(load: PageLoader<Locale>): boolean;
}

/** Create one session per mounted tree. A switch waits for its visible namespaces. */
export function createPageSession<Locale extends string>(
  layout: PreparedCatalog<Locale, void>,
): Required<Catalog<Locale, ActivePages<Locale>>> {
  const active = new Map<object, PageLoader<Locale>>();
  function mount(load: PageLoader<Locale>) {
    const owner = {};
    active.set(owner, load);
    return () => { active.delete(owner); };
  }
  return {
    baseLocale: layout.baseLocale,
    createLinguini(locale) {
      layout.createLinguini(locale);
      return { mount, has: () => false };
    },
    async prepareLinguini(locale) {
      if (!layout.locales.includes(locale)) throw new RangeError(`Unknown locale: ${locale}`);
      const pages = new Set(active.values());
      await Promise.all([layout.prepareLinguini(locale), ...Array.from(pages, load => load(locale))]);
      return { mount, has: load => pages.has(load) };
    },
  };
}

/** Share only compiled modules. Create a separate store per request or mounted tree. */
export function createCatalog<Locale extends string, Messages extends object>(
  baseLocale: NoInfer<Locale>,
  sources: Record<Locale, () => Messages | Promise<Messages>>,
): PreparedCatalog<Locale, Messages> {
  return cachedCatalog(baseLocale, sources, locale => sources[locale]());
}

function cachedCatalog<Locale extends string, Messages>(
  baseLocale: Locale,
  sources: Record<Locale, unknown>,
  load: (locale: Locale) => Messages | Promise<Messages>,
): PreparedCatalog<Locale, Messages> {
  const { cache, read } = resources((locale: Locale) => {
    if (!Object.hasOwn(sources, locale)) throw new RangeError(`Unknown locale: ${locale}`);
    return load(locale);
  });

  return {
    baseLocale,
    locales: Object.keys(sources) as Locale[],
    readLinguini: read,
    prepareLinguini(locale) {
      try {
        return read(locale).promise;
      } catch (error) {
        return Promise.reject(error);
      }
    },
    createLinguini(locale) {
      const current = cache.get(locale);
      if (!current || !("messages" in current)) throw new Error(`Prepare Linguini locale ${locale} before rendering`);
      return current.messages;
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

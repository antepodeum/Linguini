import { derived, get, writable, type Readable } from "svelte/store";
import type { LocaleStore, PreparedCatalog, Translation } from "@antepodeum/linguini-web/catalog";

type Destination<Route, Locale extends string, Messages> = {
  route: Route;
  locale: Locale;
  catalog: PreparedCatalog<Locale, Messages>;
  layout?: boolean;
};

/** Publish a router's location together with the translations for that location. */
export async function createRouteLinguini<Route, Locale extends string, Messages>(
  pathname: Readable<string>,
  options: {
    resolve(path: string): Destination<Route, Locale, Messages>;
    navigate(path: string, locale: Locale): void | Promise<void>;
    onError?(error: unknown, path: string): void;
  },
) {
  async function prepare(path: string) {
    const { route, locale, catalog, layout = true } = options.resolve(path);
    const l = await catalog.prepareLinguini(locale);
    return { route, catalog, layout, snapshot: { locale, l, setLocale } };
  }

  const ready = writable<Awaited<ReturnType<typeof prepare>>>();
  let path: string;
  let pending = Promise.resolve();
  let generation = 0;
  let disposed = false;
  let initial: { resolve(): void; reject(error: unknown): void } | undefined;
  const started = new Promise<void>((resolve, reject) => { initial = { resolve, reject }; });

  function load(next: string) {
    path = next;
    const change = ++generation;
    pending = prepare(next).then(value => {
      if (change !== generation) return;
      ready.set(value);
      initial?.resolve();
      initial = undefined;
    });
    pending.catch(error => {
      if (change !== generation) return;
      if (initial) initial.reject(error);
      else if (options.onError) options.onError(error, next);
      else console.error(error);
    });
  }

  const unsubscribe = pathname.subscribe(next => {
    if (path !== next) load(next);
  });
  try {
    await started;
  } catch (error) {
    unsubscribe();
    throw error;
  }

  async function setLocale(locale: Locale): Promise<Locale> {
    if (disposed) throw new Error("Cannot navigate a disposed Linguini router");
    await options.navigate(path, locale);
    await pending;
    return get(ready).snapshot.locale;
  }

  function store(scope: "layout" | "page" = "page"): LocaleStore<Locale, Messages> {
    // A previous page can stay mounted while its replacement is importing.
    const { catalog, snapshot } = get(ready);
    let current: Translation<Locale, Messages> = snapshot;
    function accepts(next: Awaited<ReturnType<typeof prepare>>) {
      return scope === "layout" ? next.layout : next.catalog === catalog;
    }
    return {
      getSnapshot() {
        const next = get(ready);
        if (accepts(next)) current = next.snapshot;
        return current;
      },
      setLocale,
      subscribe(notify) {
        return ready.subscribe(next => {
          if (accepts(next)) {
            current = next.snapshot;
            notify();
          }
        });
      },
    };
  }

  return {
    route: derived(ready, value => value.route),
    store,
    retry() {
      if (disposed) throw new Error("Cannot retry a disposed Linguini router");
      load(path);
      return pending;
    },
    destroy() {
      disposed = true;
      generation++;
      unsubscribe();
    },
  };
}

import { createContext, onDestroy } from "svelte";
import { createLocaleStore } from "@antepodeum/linguini-web/catalog";
import type { Catalog, LocaleStore, Translation } from "@antepodeum/linguini-web/catalog";

/** Bind a prepared catalog to one component tree, including during server rendering. */
export function createSvelteLinguini<Locale extends string, Messages>(catalog: Catalog<Locale, Messages>) {
  const [useLinguini, provide] = createContext<Translation<Locale, Messages>>();

  function provideLinguini(initial: Locale | LocaleStore<Locale, Messages> = catalog.baseLocale) {
    const store = typeof initial === "string" ? createLocaleStore(catalog, initial) : initial;
    let current = $state.raw(store.getSnapshot());
    onDestroy(store.subscribe(() => { current = store.getSnapshot(); }));
    return provide({
      get locale() { return current.locale; },
      get l() { return current.l; },
      setLocale: store.setLocale,
    });
  }

  return { provideLinguini, useLinguini };
}

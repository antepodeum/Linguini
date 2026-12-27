import { inject, provide, shallowRef, toValue, watchEffect } from "vue";
import type { App, InjectionKey, MaybeRefOrGetter, ShallowRef } from "vue";
import { createLocaleStore } from "@antepodeum/linguini-web/catalog";
import type { Catalog, LocaleStore, Translation } from "@antepodeum/linguini-web/catalog";

export function createVueLinguini<Locale extends string, Messages>(catalog: Catalog<Locale, Messages>) {
  type State = Readonly<ShallowRef<Translation<Locale, Messages>>>;
  type Binding = State | (() => State);
  const key: InjectionKey<Binding> = Symbol("Linguini");

  function provideLinguini(
    source: MaybeRefOrGetter<Locale | LocaleStore<Locale, Messages>> = catalog.baseLocale,
  ): State {
    const state = shallowRef<Translation<Locale, Messages>>() as ShallowRef<Translation<Locale, Messages>>;
    watchEffect(onCleanup => {
      const value = toValue(source);
      const store = typeof value === "string" ? createLocaleStore(catalog, value) : value;
      state.value = store.getSnapshot();
      onCleanup(store.subscribe(() => { state.value = store.getSnapshot(); }));
    }, { flush: "sync" });
    provide(key, state);
    return state;
  }

  function useLinguini(): State {
    const state = inject(key);
    if (!state) throw new Error("useLinguini requires provideLinguini in an ancestor");
    return typeof state === "function" ? state() : state;
  }

  /** A factory resolves page-scoped injections in the consuming component's setup. */
  function installLinguini(app: App, state: Binding) {
    app.provide(key, state);
  }

  return { provideLinguini, installLinguini, useLinguini };
}

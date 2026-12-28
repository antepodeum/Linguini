import { inject, provide, shallowRef, toValue, watchEffect } from "vue";
import type { App, InjectionKey, MaybeRefOrGetter, ShallowRef } from "vue";
import { createLocaleStore } from "@antepodeum/linguini-web/catalog";
import type { ActivePages, Catalog, LocaleStore, PreparedCatalog, Translation } from "@antepodeum/linguini-web/catalog";

/** Mount a lazy namespace in the current page session before awaiting its first render. */
export async function usePageMessages<Locale extends string, Messages>(
  current: Readonly<ShallowRef<Translation<Locale, ActivePages<Locale>>>>,
  page: PreparedCatalog<Locale, Messages>,
) {
  const messages = shallowRef<Messages>();
  let initializing = true;
  watchEffect(onCleanup => {
    const { l, locale } = current.value;
    onCleanup(l.mount(page.prepareLinguini));
    if (initializing) return;
    const entry = page.readLinguini?.(locale);
    if (entry && "messages" in entry) {
      messages.value = entry.messages;
      return;
    }
    // A component mounted after preparation started missed the session's snapshot.
    return (entry?.promise ?? page.prepareLinguini(locale)).then(value => {
      if (current.value.locale === locale) messages.value = value;
    });
  });
  let locale: Locale;
  do {
    locale = current.value.locale;
    messages.value = await page.prepareLinguini(locale);
  } while (locale !== current.value.locale);
  initializing = false;
  return messages as Readonly<ShallowRef<Messages>>;
}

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

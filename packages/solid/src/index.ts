import { createComponent, createComputed, createContext, createMemo, createResource, createSignal, onCleanup, useContext } from "solid-js";
import type { Accessor, JSX } from "solid-js";
import { isServer } from "solid-js/web";
import { createCatalogReader, createLocaleStore } from "@antepodeum/linguini-web/catalog";
import type { ActivePages, Catalog, LocaleStore, PreparedCatalog, Translation } from "@antepodeum/linguini-web/catalog";

/** Load the visible namespace now and alongside the layout on future switches. */
export function createPageResource<Locale extends string, Messages extends object>(
  current: Accessor<Translation<Locale, ActivePages<Locale>>>,
  page: PreparedCatalog<Locale, Messages>,
): Accessor<Messages | undefined> {
  // Keep the same resource position during hydration without serializing
  // compiled message functions into the document.
  if (isServer) {
    const prepared = () => page.createLinguini(current().locale);
    return createResource(prepared, { ssrLoadFrom: "initial", initialValue: prepared() })[0];
  }
  const read = createCatalogReader(page);
  createComputed(() => onCleanup(current().l.mount(page.prepareLinguini)));
  const [messages] = createResource(() => current().locale, locale => {
    const entry = read(locale);
    return "messages" in entry ? entry.messages : entry.promise;
  });
  return messages;
}

type ProviderProps<Locale extends string, Messages> = { children?: JSX.Element } & (
  | { locale?: Locale; store?: never }
  | { locale?: never; store: LocaleStore<Locale, Messages> }
);

export function createSolidLinguini<Locale extends string, Messages>(catalog: Catalog<Locale, Messages>) {
  const Context = createContext<Accessor<Translation<Locale, Messages>>>();

  function LinguiniProvider(props: ProviderProps<Locale, Messages>) {
    const current = createMemo(() => {
      const store = props.store ?? createLocaleStore(catalog, props.locale);
      const [snapshot, setSnapshot] = createSignal(store.getSnapshot());
      onCleanup(store.subscribe(() => setSnapshot(store.getSnapshot())));
      return snapshot;
    });

    return createComponent(Context.Provider, {
      value: () => current()(),
      get children() { return props.children; },
    });
  }

  function useLinguini() {
    const value = useContext(Context);
    if (!value) throw new Error("useLinguini requires a LinguiniProvider");
    return value;
  }

  return { LinguiniProvider, useLinguini };
}

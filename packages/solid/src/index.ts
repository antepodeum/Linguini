import { createComponent, createContext, createMemo, createSignal, onCleanup, useContext } from "solid-js";
import type { Accessor, JSX } from "solid-js";
import { createLocaleStore } from "@antepodeum/linguini-web/catalog";
import type { Catalog, LocaleStore, Translation } from "@antepodeum/linguini-web/catalog";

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

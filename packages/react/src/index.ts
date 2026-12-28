import { createContext, createElement, useContext, useMemo, useSyncExternalStore } from "react";
import type { ReactNode } from "react";
import { createLocaleStore } from "@antepodeum/linguini-web/catalog";
import type { Catalog, LocaleStore, Translation } from "@antepodeum/linguini-web/catalog";

export { createLocaleContext } from "./locale.js";

type ProviderProps<Locale extends string, Messages> = { children?: ReactNode } & (
  | { locale?: Locale; store?: never }
  | { locale?: never; store: LocaleStore<Locale, Messages> }
);

/** Context identity is shared. Each provider owns its active locale. */
export function createReactLinguini<Locale extends string, Messages>(catalog: Catalog<Locale, Messages>) {
  const Context = createContext<Translation<Locale, Messages> | undefined>(undefined);

  function LinguiniProvider({ locale, store, children }: ProviderProps<Locale, Messages>) {
    const source = useMemo(() => store ?? createLocaleStore(catalog, locale), [store, locale]);
    const value = useSyncExternalStore(source.subscribe, source.getSnapshot, source.getSnapshot);
    return createElement(Context.Provider, { value }, children);
  }

  function useLinguini() {
    const value = useContext(Context);
    if (!value) throw new Error("useLinguini requires a LinguiniProvider");
    return value;
  }

  return { LinguiniProvider, useLinguini };
}

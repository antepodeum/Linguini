import { createContext, createElement, use, useContext, useMemo } from "react";
import type { ReactNode } from "react";
import type { RoutedCatalog } from "@antepodeum/linguini-web/catalog";

type Navigation<Locale extends string> = {
  locale: Locale;
  setLocale(locale: Locale): void | Promise<void>;
};

/** React 19 routers own the locale. Only immutable compiled messages cross requests. */
export function createRouterLinguini<Locale extends string, Messages>(catalog: RoutedCatalog<Locale, Messages>) {
  type Value = Navigation<Locale> & { l: Messages };
  const Context = createContext<Value | undefined>(undefined);
  type Source = RoutedCatalog<Locale, Messages>;
  const catalogs = new WeakMap<Source, Map<Locale, Promise<Messages>>>();

  function prepare(locale: Locale, source: Source = catalog) {
    let resources = catalogs.get(source);
    if (!resources) {
      resources = new Map();
      catalogs.set(source, resources);
    }
    const cached = resources.get(locale);
    if (cached) return cached;
    if (!source.locales.includes(locale)) throw new RangeError(`Unknown locale: ${locale}`);
    const resource = source.prepareLinguini
      ? source.prepareLinguini(locale)
      : Promise.resolve(source.createLinguini(locale));
    resources.set(locale, resource);
    resource.catch(() => resources.delete(locale));
    return resource;
  }

  function LinguiniProvider(
    { locale, setLocale, source, children }: Navigation<Locale> & { source?: Source; children?: ReactNode },
  ) {
    const l = use(prepare(locale, source));
    const value = useMemo(() => ({ locale, l, setLocale }), [locale, l, setLocale]);
    return createElement(Context.Provider, { value }, children);
  }

  function useLinguini() {
    const value = useContext(Context);
    if (!value) throw new Error("useLinguini requires a LinguiniProvider");
    return value;
  }

  return { LinguiniProvider, prepare, useLinguini };
}

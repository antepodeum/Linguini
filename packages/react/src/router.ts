import { createContext, createElement, use, useContext, useMemo } from "react";
import type { ReactNode } from "react";
import { createCatalogReader, type RoutedCatalog } from "@antepodeum/linguini-web/catalog";

type Navigation<Locale extends string> = {
  locale: Locale;
  setLocale(locale: Locale): void | Promise<void>;
};

/** React 19 routers own the locale. Only immutable compiled messages cross requests. */
export function createRouterLinguini<Locale extends string, Messages>(catalog: RoutedCatalog<Locale, Messages>) {
  type Value = Navigation<Locale> & { l: Messages };
  const Context = createContext<Value | undefined>(undefined);
  type Source = RoutedCatalog<Locale, Messages>;
  type Reader = ReturnType<typeof createCatalogReader<Locale, Messages>>;
  const readers = new WeakMap<Source, Reader>();

  function resourceFor(locale: Locale, source: Source = catalog) {
    if (!source.locales.includes(locale)) throw new RangeError(`Unknown locale: ${locale}`);
    let read = readers.get(source);
    if (!read) {
      read = createCatalogReader(source);
      readers.set(source, read);
    }
    return read(locale);
  }

  function prepare(locale: Locale, source?: Source) {
    return resourceFor(locale, source).promise;
  }

  function LinguiniProvider(
    { locale, setLocale, source, children }: Navigation<Locale> & { source?: Source; children?: ReactNode },
  ) {
    // React can suspend on first seeing a promise that a route loader already awaited.
    const resource = resourceFor(locale, source);
    const l = "messages" in resource ? resource.messages : use(resource.promise);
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

import { createContext, createElement, use, useContext, useEffect, useMemo } from "react";
import type { Navigation } from "./navigation.js";
import type { ReactNode } from "react";
import { createCatalogReader, createPageCatalog, type ActivePages, type PageModules, type RoutedCatalog, type Translation } from "@antepodeum/linguini-web/catalog";

/** Pass a route's rendered strings through hydration without importing its catalogs on the client. */
export function createMessageContext<Messages extends Record<string, string>>() {
  const Context = createContext<Messages | undefined>(undefined);

  function useMessages(): Messages {
    const messages = useContext(Context);
    if (!messages) throw new Error("useMessages requires a MessagesProvider");
    return messages;
  }

  return { MessagesProvider: Context.Provider, useMessages };
}

/** Bind a generated namespace at module scope. Only the rendered locale suspends. */
export function createPageHook<Locale extends string, Messages extends object>(
  page: PageModules<Locale, Messages>,
) {
  const read = createCatalogReader(createPageCatalog(page));
  return function usePageMessages(locale: Locale) {
    return use(read(locale).promise);
  };
}

/** A mounted page participates in the provider's next locale switch. */
export function createMountedPageHook<Locale extends string, Messages extends object>(
  page: PageModules<Locale, Messages>,
) {
  const catalog = createPageCatalog(page);
  return function usePageMessages({ locale, l }: Translation<Locale, ActivePages<Locale>>) {
    const mount = l.mount;
    useEffect(() => mount(catalog.prepareLinguini), [mount]);
    if (l.has(catalog.prepareLinguini)) return catalog.createLinguini(locale);
    return use(catalog.prepareLinguini(locale));
  };
}

/** React 19 routers own the locale. Only immutable compiled messages cross requests. */
export function createRouterLinguini<Locale extends string, Messages>(catalog: RoutedCatalog<Locale, Messages>) {
  type Value = Navigation<Locale> & { l: Messages };
  const Context = createContext<Value | undefined>(undefined);
  type Source = RoutedCatalog<Locale, Messages>;
  type Reader = ReturnType<typeof createCatalogReader<Locale, Messages>>;
  const readers = new WeakMap<Source, Reader>();

  function readerFor(locale: Locale, source: Source = catalog) {
    if (!source.locales.includes(locale)) throw new RangeError(`Unknown locale: ${locale}`);
    let read = readers.get(source);
    if (!read) {
      read = createCatalogReader(source);
      readers.set(source, read);
    }
    return read;
  }

  function prepare(locale: Locale, source?: Source) {
    const read = readerFor(locale, source);
    try {
      return read(locale).promise;
    } catch (error) {
      return Promise.reject(error);
    }
  }

  function LinguiniProvider(
    { locale, setLocale, source, children }: Navigation<Locale> & { source?: Source; children?: ReactNode },
  ) {
    // React can suspend on first seeing a promise that a route loader already awaited.
    const read = readerFor(locale, source);
    const resource = read(locale);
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

export type { Navigation } from "./navigation.js";
export { withPageNavigation } from "./page-navigation.js";

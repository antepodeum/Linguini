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
  type Pending = { promise: Promise<Messages> };
  type Resource = Pending | (Pending & { messages: Messages });
  const catalogs = new WeakMap<Source, Map<Locale, Resource>>();

  function resourceFor(locale: Locale, source: Source = catalog): Resource {
    let resources = catalogs.get(source);
    if (!resources) {
      resources = new Map();
      catalogs.set(source, resources);
    }
    const cached = resources.get(locale);
    if (cached) return cached;
    if (!source.locales.includes(locale)) throw new RangeError(`Unknown locale: ${locale}`);
    let resource: Resource;
    if (source.prepareLinguini) {
      const promise = source.prepareLinguini(locale);
      resource = { promise };
      promise.then(
        messages => resources.set(locale, { promise, messages }),
        () => resources.delete(locale),
      );
    } else {
      const messages = source.createLinguini(locale);
      resource = { messages, promise: Promise.resolve(messages) };
    }
    resources.set(locale, resource);
    return resource;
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

import { createContext, createElement, use, useContext, useEffect, useMemo } from "react";
import type { FunctionComponent, ReactNode } from "react";
import { createCatalogReader, createPageCatalog } from "@antepodeum/linguini-web/catalog";
import type { PageModules } from "@antepodeum/linguini-web/catalog";
import { pageNavigation } from "./navigation.js";
import type { Navigation } from "./navigation.js";

/** Prepare the visible namespaces before a router remounts its locale boundary. */
export function withPageNavigation<Props extends { children?: ReactNode }, Locale extends string, Messages>(
  router: {
    LinguiniProvider: FunctionComponent<Props>;
    useLinguini(): Navigation<Locale> & { l: Messages };
  },
) {
  type Value = ReturnType<typeof pageNavigation<Locale, Messages>>;
  const Context = createContext<Value | undefined>(undefined);

  function Boundary({ children }: { children?: ReactNode }) {
    const current = router.useLinguini();
    const value = useMemo(() => pageNavigation(current), [current]);
    useEffect(() => value.cancel, [value]);
    return createElement(Context.Provider, { value }, children);
  }

  function LinguiniProvider(props: Props) {
    return createElement(router.LinguiniProvider, props, createElement(Boundary, null, props.children));
  }

  function useBoundary() {
    const value = useContext(Context);
    if (!value) throw new Error("Page navigation requires a LinguiniProvider");
    return value;
  }

  function useLinguini() {
    return useBoundary().current;
  }

  function createPageHook<Page extends object>(page: PageModules<Locale, Page>) {
    const read = createCatalogReader(createPageCatalog(page));
    return function usePageMessages() {
      const { mount, current } = useBoundary();
      useEffect(() => mount(locale => read(locale).promise), [mount]);
      // Suspense retries must consume each promise in the same order, even after it resolves.
      return use(read(current.locale).promise);
    };
  }

  return { LinguiniProvider, useLinguini, createPageHook };
}

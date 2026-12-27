"use client";

import { createElement, useCallback } from "react";
import type { ReactNode } from "react";
import { useParams, usePathname, useRouter } from "next/navigation.js";
import { createRouterLinguini } from "@antepodeum/linguini-react/router";
import type { RoutedCatalog } from "@antepodeum/linguini-web/catalog";

interface Options<Locale extends string> {
  pathname?: (path: string, locale: Locale) => string;
  replace?: boolean;
}

/** Bind the client tree to the same [locale] segment as the server. */
export function createNextClient<Locale extends string, Messages>(
  catalog: RoutedCatalog<Locale, Messages>,
  options: Options<Locale> = {},
) {
  const routed = createRouterLinguini(catalog);

  function LinguiniProvider({ children, source = catalog }: {
    children?: ReactNode;
    source?: RoutedCatalog<Locale, Messages>;
  }) {
    const { locale } = useParams<{ locale: Locale }>();
    const path = usePathname();
    const router = useRouter();
    const setLocale = useCallback((next: Locale) => {
      if (!source.locales.includes(next)) throw new RangeError(`Unknown locale: ${next}`);
      if (next === locale) return;
      const pathname = options.pathname
        ? options.pathname(path, next)
        : path.replace(/^\/[^/]+/, "/" + encodeURIComponent(next));
      if (!pathname.startsWith("/") || /^\/[\\/]/.test(pathname)) {
        throw new TypeError("Expected an internal locale pathname");
      }
      const href = pathname + window.location.search + window.location.hash;
      if (options.replace) router.replace(href, { scroll: false });
      else router.push(href, { scroll: false });
    }, [locale, path, router, source]);
    return createElement(routed.LinguiniProvider, { locale, setLocale, source }, children);
  }

  return { LinguiniProvider, useLinguini: routed.useLinguini };
}

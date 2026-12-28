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

/** Navigate between server-rendered locales without installing a client catalog. */
export function useNextLocale<Locale extends string>(
  locales: readonly Locale[],
  { pathname: resolvePath, replace }: Options<Locale> = {},
) {
  const { locale } = useParams<{ locale: Locale }>();
  const path = usePathname();
  const router = useRouter();
  const setLocale = useCallback((next: Locale) => {
    if (!locales.includes(next)) throw new RangeError(`Unknown locale: ${next}`);
    if (next === locale) return;
    const pathname = resolvePath
      ? resolvePath(path, next)
      : path.replace(/^\/[^/]+/, "/" + encodeURIComponent(next));
    if (!pathname.startsWith("/") || /^\/[\\/]/.test(pathname)) {
      throw new TypeError("Expected an internal locale pathname");
    }
    const href = pathname + window.location.search + window.location.hash;
    if (replace) router.replace(href, { scroll: false });
    else router.push(href, { scroll: false });
  }, [locale, path, router, locales, resolvePath, replace]);
  return { locale, setLocale };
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
    const { locale, setLocale } = useNextLocale(source.locales, options);
    return createElement(routed.LinguiniProvider, { locale, setLocale, source }, children);
  }

  return { LinguiniProvider, useLinguini: routed.useLinguini };
}

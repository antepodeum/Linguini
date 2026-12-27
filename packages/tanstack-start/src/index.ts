import { createElement, useCallback } from "react";
import type { ReactNode } from "react";
import { notFound, useNavigate, useParams } from "@tanstack/react-router";
import { createRouterLinguini } from "@antepodeum/linguini-react/router";
import type { RoutedCatalog } from "@antepodeum/linguini-web/catalog";

/** Use a $locale route segment and keep compiled functions out of loader data. */
export function createTanStackLinguini<Locale extends string, Messages>(
  catalog: RoutedCatalog<Locale, Messages>,
) {
  type Source = RoutedCatalog<Locale, Messages>;
  const routed = createRouterLinguini(catalog);

  function getLocale(value: unknown): Locale {
    const locale = catalog.locales.find(item => item === value);
    if (!locale) throw notFound();
    return locale;
  }

  async function loader({ params }: { params: { locale: string } }) {
    const locale = getLocale(params.locale);
    await routed.prepare(locale);
    return { locale };
  }

  function LinguiniProvider({ children, source = catalog }: {
    children?: ReactNode;
    source?: Source;
  }) {
    const locale = getLocale(useParams({ strict: false }).locale);
    const navigate = useNavigate();
    const setLocale = useCallback(async (next: Locale) => {
      if (!source.locales.includes(next)) throw new RangeError(`Unknown locale: ${next}`);
      if (next === locale) return;
      await navigate({
        to: ".",
        params: (previous: Record<string, string>) => ({ ...previous, locale: next }),
        search: true,
        hash: true,
        resetScroll: false,
      });
    }, [locale, navigate, source]);
    return createElement(routed.LinguiniProvider, { locale, setLocale, source }, children);
  }

  return { getLocale, loader, LinguiniProvider, useLinguini: routed.useLinguini };
}

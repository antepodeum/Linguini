import { notFound } from "next/navigation.js";
import type { RoutedCatalog } from "@antepodeum/linguini-web/catalog";

type Params = { locale: string };

/** Read the locale from the App Router segment on every server render. */
export function createNextLinguini<Locale extends string, Messages>(catalog: RoutedCatalog<Locale, Messages>) {
  async function getLocale(params: Params | Promise<Params>): Promise<Locale> {
    const { locale } = await params;
    const match = catalog.locales.find(value => value === locale);
    if (!match) notFound();
    return match;
  }

  async function getLinguini(params: Params | Promise<Params>) {
    const locale = await getLocale(params);
    const l = catalog.prepareLinguini
      ? await catalog.prepareLinguini(locale)
      : catalog.createLinguini(locale);
    return { locale, l };
  }

  function generateStaticParams() {
    return catalog.locales.map(locale => ({ locale }));
  }

  return { getLocale, getLinguini, generateStaticParams };
}

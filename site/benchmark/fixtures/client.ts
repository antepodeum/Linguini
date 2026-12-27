import { createCatalog, createLocaleStore } from "@antepodeum/linguini-web/catalog";
import { locales, messages, pageKey, type Locale, type Page } from "./messages";

type Messages = Awaited<ReturnType<typeof messages>>;

function catalog(page: Page) {
  const sources = Object.fromEntries(locales.map(locale => [
    locale, () => messages(page, locale),
  ])) as Record<Locale, () => Messages | Promise<Messages>>;
  return createCatalog("en", sources);
}

// Share the compiled code, while the active locale belongs to the mounted route.
const catalogs = new Map<Page, ReturnType<typeof catalog>>();
export function pageCatalog(page: Page) {
  let selected = catalogs.get(page);
  if (!selected) {
    selected = catalog(page);
    catalogs.set(page, selected);
  }
  return selected;
}

export async function pageStore(path: string) {
  const code = path.split("/")[1] as Locale;
  const locale = locales.includes(code) ? code : "en";
  const selected = pageCatalog(pageKey(path));
  await selected.prepareLinguini(locale);
  return createLocaleStore(selected, locale);
}

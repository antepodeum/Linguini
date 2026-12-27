import { createLocaleStore } from "@antepodeum/linguini-web/catalog";
import { baseLocale, isLocale, locales, type Locale } from "../generated/locale.js";

// The provider owns the locale. The components import their own static messages.
const source = {
  baseLocale,
  locales,
  createLinguini(locale: Locale) {
    if (!isLocale(locale)) throw new RangeError("Unknown locale: " + locale);
  },
};

export function pageCatalog() {
  return source;
}

export function pageStore(path: string) {
  const locale = path.split("/")[1];
  return createLocaleStore(source, isLocale(locale) ? locale : baseLocale);
}

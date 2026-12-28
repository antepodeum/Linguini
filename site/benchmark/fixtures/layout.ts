import { createPageSession, createLocaleStore, createLayoutCatalog } from "@antepodeum/linguini-web/catalog";
import { baseLocale, isLocale, locales } from "../generated/locale.js";

const source = createLayoutCatalog({ baseLocale, locales });

export function pageCatalog() {
  return source;
}

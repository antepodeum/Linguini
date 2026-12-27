import { createPageCatalog } from "@antepodeum/linguini-web/catalog";
import page from "./generated/catalogs/greeting.js";

export const catalog = createPageCatalog(page, l => l.greeting);

export type Locale = typeof catalog.baseLocale;

function check(locale: Locale) {
  const full = createPageCatalog(page);
  full.createLinguini(locale).greeting.hello("Ada");
  // @ts-expect-error No other namespace can be loaded by this page.
  full.createLinguini(locale).other.unused;
  // @ts-expect-error Only generated languages can be prepared.
  full.prepareLinguini("de");
  const greeting = catalog.createLinguini(locale);
  greeting.hello({name: "Ada"});
  // @ts-expect-error The selected page cannot access another namespace.
  greeting.unused;
  // @ts-expect-error Function parameters keep their generated types.
  greeting.hello(42);
}
void check;

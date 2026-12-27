import { createCatalog } from "@antepodeum/linguini-web/catalog";

export const catalog = createCatalog("en", {
  en: () => import("./generated/locales/en/greeting.js").then(m => m.greeting),
  fr: () => import("./generated/locales/fr/greeting.js").then(m => m.greeting),
});

export type Locale = typeof catalog.baseLocale;

function check(locale: Locale) {
  const greeting = catalog.createLinguini(locale);
  greeting.hello({name: "Ada"});
  // @ts-expect-error The selected page cannot access another namespace.
  greeting.unused;
  // @ts-expect-error Function parameters keep their generated types.
  greeting.hello(42);
}
void check;

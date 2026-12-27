import { createNuxtLinguini } from "@antepodeum/linguini-nuxt";
import { createCatalog } from "@antepodeum/linguini-web/catalog";
import { catalog } from "../catalog";

const products = createCatalog("en", {
  en: () => import("../generated/locales/en/products.js").then(m => m.products),
  fr: () => import("../generated/locales/fr/products.js").then(m => m.products),
});

export const { plugin, useLinguini } = createNuxtLinguini(catalog, {
  source: path => path.includes("/products/") ? products : catalog,
  direction: () => "ltr",
});

import { createNuxtLinguini } from "@antepodeum/linguini-nuxt";
import { createPageCatalog } from "@antepodeum/linguini-web/catalog";
import { catalog } from "../catalog";
import page from "../generated/catalogs/products.js";

const products = createPageCatalog(page, l => l.products);

export const { plugin, useLinguini } = createNuxtLinguini(catalog, {
  source: path => path.includes("/products/") ? products : catalog,
  direction: () => "ltr",
});

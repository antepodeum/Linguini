import assert from "node:assert/strict";
import test from "node:test";
import { createRoot, createSignal } from "solid-js";
import { createLayoutCatalog, createLocaleStore, createPageCatalog, createPageSession } from "@antepodeum/linguini-web/catalog";
import { createPageResource } from "@antepodeum/linguini-solid";

test("visible pages join the layout load and detach on replacement or disposal", async () => {
  const layout = createLayoutCatalog({ baseLocale: "en", locales: ["en", "fr", "de"] });
  const header = Promise.withResolvers();
  const loads = [];
  layout.include({ baseLocale: "en", sources: {
    en: async () => ({ default: {} }),
    fr: () => header.promise,
    de: async () => ({ default: {} }),
  } });
  const page = createPageCatalog({
    baseLocale: "en",
    sources: Object.fromEntries(layout.locales.map(locale => [locale, async () => {
      loads.push(locale);
      return { default: { locale } };
    }])),
  });
  await layout.prepareLinguini("en");
  const first = createPageSession(layout);
  const second = createPageSession(layout);
  const [current, setCurrent] = createSignal(createLocaleStore(first).getSnapshot());
  const { read, dispose } = createRoot(dispose => ({ read: createPageResource(current, page), dispose }));
  await page.prepareLinguini("en");
  assert.equal(read().locale, "en");
  const pending = first.prepareLinguini("fr");
  assert.deepEqual(loads, ["en", "fr"]);
  assert.equal(read().locale, "en");
  header.resolve({ default: {} });
  await pending;
  setCurrent(createLocaleStore(second, "fr").getSnapshot());
  assert.equal(read().locale, "fr");
  assert.equal((await first.prepareLinguini("de")).has(page.prepareLinguini), false);
  assert.equal((await second.prepareLinguini("fr")).has(page.prepareLinguini), true);
  dispose();
  assert.equal((await second.prepareLinguini("de")).has(page.prepareLinguini), false);
  assert.deepEqual(loads, ["en", "fr"]);
});

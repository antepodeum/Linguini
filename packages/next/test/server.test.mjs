import assert from "node:assert/strict";
import test from "node:test";
import { createCatalog } from "@antepodeum/linguini-web/catalog";
import { createNextLinguini } from "../dist/index.js";

test("static routes and per-request messages use the same validated locale", async () => {
  const calls = [];
  const source = locale => async () => {
    calls.push(locale);
    return { greeting: name => locale + ":" + name };
  };
  const catalog = createCatalog("en", { en: source("en"), fr: source("fr") });
  const { getLocale, getLinguini, generateStaticParams } = createNextLinguini(catalog);
  assert.deepEqual(generateStaticParams(), [{ locale: "en" }, { locale: "fr" }]);
  assert.equal(await getLocale(Promise.resolve({ locale: "fr" })), "fr");
  await assert.rejects(getLinguini({ locale: "de" }), { digest: "NEXT_HTTP_ERROR_FALLBACK;404" });
  assert.deepEqual(calls, []);
  const results = await Promise.all(["en", "fr", "en"].map(locale => getLinguini(Promise.resolve({ locale }))));
  assert.deepEqual(results.map(({ l }) => l.greeting("Ada")), ["en:Ada", "fr:Ada", "en:Ada"]);
  assert.deepEqual(calls, ["en", "fr"]);
});

import assert from "node:assert/strict";
import test from "node:test";
import { createCatalog } from "@antepodeum/linguini-web/catalog";
import { isNotFound } from "@tanstack/react-router";
import { createTanStackLinguini } from "../dist/index.js";

test("the loader validates the route and serializes only the locale", async () => {
  const calls = [];
  const source = locale => () => {
    calls.push(locale);
    return { greeting: name => locale + ":" + name };
  };
  const catalog = createCatalog("en", { en: source("en"), fr: source("fr") });
  const { loader } = createTanStackLinguini(catalog);
  const load = locale => loader({ params: { locale } });
  await assert.rejects(load("de"), isNotFound);
  assert.deepEqual(calls, []);
  const locales = ["fr", "en", "fr"];
  const results = await Promise.all(locales.map(load));
  assert.deepEqual(results, locales.map(locale => ({ locale })));
  assert.deepEqual(calls, ["fr", "en"]);
  assert.deepEqual(results.map(({locale}) => catalog.createLinguini(locale).greeting("Ada")),
    ["fr:Ada", "en:Ada", "fr:Ada"]);
});

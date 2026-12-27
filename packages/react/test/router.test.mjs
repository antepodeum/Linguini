import assert from "node:assert/strict";
import test from "node:test";
import { createElement as h } from "react";
import { renderToReadableStream } from "react-dom/server";
import { createCatalog } from "@antepodeum/linguini-web/catalog";
import { createRouterLinguini } from "../dist/router.js";

test("routed renders share compiled modules without sharing the active route", async () => {
  let tries = 0;
  const catalog = createCatalog("en", {
    en: () => ({ hello: () => "Hello" }),
    fr: async () => {
      if (++tries === 1) throw new Error("Offline");
      return { hello: () => "Bonjour" };
    },
  });
  const { LinguiniProvider, useLinguini, prepare } = createRouterLinguini(catalog);
  assert.throws(() => prepare("de"), RangeError);
  await assert.rejects(prepare("fr"), /Offline/);
  assert.equal(prepare("fr"), prepare("fr"));
  function Greeting() {
    const { l, locale } = useLinguini();
    return h("p", { lang: locale }, l.hello());
  }
  async function render(locale) {
    const stream = await renderToReadableStream(h(LinguiniProvider, { locale, setLocale() {} }, h(Greeting)));
    return new Response(stream).text();
  }
  const en = '<p lang="en">Hello</p>';
  assert.deepEqual(await Promise.all(["en", "fr", "en"].map(render)), [en, '<p lang="fr">Bonjour</p>', en]);
  assert.equal(tries, 2);
});

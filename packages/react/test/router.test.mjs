import assert from "node:assert/strict";
import test from "node:test";
import { createElement as h } from "react";
import { renderToReadableStream, renderToString } from "react-dom/server";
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

test("route catalogs with the same locale cannot reuse each other's messages", async () => {
  const page = title => createCatalog("en", { en: () => ({ title }) });
  const home = page("Home");
  const about = page("About");
  const { prepare } = createRouterLinguini(home);
  assert.notEqual(prepare("en"), prepare("en", about));
  assert.equal(prepare("en"), prepare("en", home));
  assert.equal((await prepare("en", about)).title, "About");
  assert.equal((await prepare("en")).title, "Home");
});

test("ready routes render without entering Suspense on first use", async () => {
  const home = createCatalog("en", { en: async () => ({ title: "Home" }) });
  const about = createCatalog("en", { en: async () => ({ title: "About" }) });
  const { LinguiniProvider, useLinguini, prepare } = createRouterLinguini(home);
  function Title() {
    return useLinguini().l.title;
  }
  const render = source => renderToString(
    h(LinguiniProvider, { locale: "en", setLocale() {}, source }, h(Title)),
  );
  await Promise.all([prepare("en"), prepare("en", about)]);
  assert.equal(render(), "Home");
  assert.equal(render(about), "About");
  assert.equal(render({ locales: ["en"], createLinguini: () => ({ title: "Inline" }) }), "Inline");
});

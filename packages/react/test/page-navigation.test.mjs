import assert from "node:assert/strict";
import test from "node:test";
import { createElement as h } from "react";
import { renderToReadableStream, renderToString } from "react-dom/server";
import { createCatalog } from "@antepodeum/linguini-web/catalog";
import { pageNavigation } from "../dist/navigation.js";
import { createRouterLinguini, withPageNavigation } from "../dist/router.js";

test("navigation waits for all mounted namespaces and ignores obsolete switches", async () => {
  const moves = [];
  const calls = [];
  const boundary = () => pageNavigation({ locale: "en", setLocale: locale => moves.push(locale) });
  const a = boundary();
  const b = boundary();
  let resolve;
  const off = a.mount(locale => new Promise(done => { calls.push(locale); resolve = done; }));
  a.mount(async locale => calls.push("header:" + locale));

  const pending = a.current.setLocale("fr");
  assert.deepEqual(calls, ["fr", "header:fr"]);
  await b.current.setLocale("de");
  assert.deepEqual(moves, ["de"]);
  await a.current.setLocale("en");
  resolve();
  await pending;
  assert.deepEqual(moves, ["de"]);

  const leaving = a.current.setLocale("fr");
  a.cancel();
  resolve();
  await leaving;
  assert.deepEqual(moves, ["de"]);
  off();
  const retry = a.mount(async () => { throw Error("offline"); });
  await assert.rejects(a.current.setLocale("fr"), /offline/);
  assert.deepEqual(moves, ["de"]);
  retry();
  await a.current.setLocale("fr");
  assert.deepEqual(moves, ["de", "fr"]);
  assert.deepEqual(calls.slice(2), ["fr", "header:fr", "header:fr", "header:fr"]);
});

test("routed pages isolate simultaneous SSR and reuse resolved namespaces synchronously", async () => {
  const catalog = createCatalog("en", { en: () => ({}), fr: () => ({}) });
  const router = withPageNavigation(createRouterLinguini(catalog));
  const calls = [];
  const hook = name => {
    const load = locale => async () => {
      calls.push(name + locale);
      return { default: { text: name + locale } };
    };
    return router.createPageHook({ baseLocale: "en", sources: { en: load("en"), fr: load("fr") } });
  };
  const useTitle = hook("title");
  const useBody = hook("body");
  function Content() {
    return router.useLinguini().locale + useTitle().text + useBody().text;
  }
  const page = locale => h(router.LinguiniProvider, { locale, setLocale() {} }, h(Content));
  const render = async locale => new Response(await renderToReadableStream(page(locale))).text();
  assert.deepEqual(await Promise.all(["en", "fr", "en"].map(render)), [
    "entitleenbodyen", "frtitlefrbodyfr", "entitleenbodyen",
  ]);
  assert.equal(renderToString(page("fr")), "frtitlefrbodyfr");
  assert.deepEqual(calls.sort(), ["bodyen", "bodyfr", "titleen", "titlefr"]);
  assert.throws(() => renderToString(h(Content)), /LinguiniProvider/);
});

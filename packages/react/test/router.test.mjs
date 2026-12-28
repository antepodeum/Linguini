import assert from "node:assert/strict";
import test from "node:test";
import { createElement as h, Suspense } from "react";
import { renderToReadableStream, renderToString } from "react-dom/server";
import { createCatalog, createPageCatalog } from "@antepodeum/linguini-web/catalog";
import { createMessageContext, createMountedPageHook, createPageHook, createRouterLinguini } from "../dist/router.js";

test("server messages follow the nearest route, including nested layouts", () => {
  const { MessagesProvider, useMessages } = createMessageContext();
  function Title() {
    return h("p", null, useMessages().title);
  }
  const route = (title, ...children) => h(MessagesProvider, { value: { title } }, ...children);
  assert.equal(renderToString(route("Shop", h(Title), route("Cart", h(Title)), h(Title))),
    "<p>Shop</p><p>Cart</p><p>Shop</p>");
  assert.equal(renderToString(route("Panier", h(Title))), "<p>Panier</p>");
  assert.throws(() => renderToString(h(Title)), /MessagesProvider/);
});

test("page hooks suspend only for the rendered namespace and share concurrent server loads", async () => {
  const calls = [];
  function page(name) {
    const source = locale => async () => {
      calls.push(name + locale);
      return { default: { title: value => name + locale + value } };
    };
    return { baseLocale: "en", sources: { en: source("en"), fr: source("fr") } };
  }
  const useShop = createPageHook(page("shop"));
  const useHelp = createPageHook(page("help"));
  function Shop({ locale }) {
    return h("p", null, useShop(locale).title("!"));
  }
  async function render(locale) {
    const stream = await renderToReadableStream(h(Shop, { locale }));
    return new Response(stream).text();
  }
  assert.deepEqual(await Promise.all(["fr", "en", "fr"].map(render)), [
    "<p>shopfr!</p>", "<p>shopen!</p>", "<p>shopfr!</p>"
  ]);
  assert.equal(renderToString(h(Shop, { locale: "fr" })), "<p>shopfr!</p>");
  assert.deepEqual(calls.sort(), ["shopen", "shopfr"]);
  assert.throws(() => renderToString(h(() => useHelp("__proto__"))), RangeError);
});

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

test("prepare rejects synchronous loader errors and allows a retry", async () => {
  const failure = new RangeError("Missing catalog");
  let tries = 0;
  const catalog = createCatalog("en", {
    en() {
      if (++tries === 1) throw failure;
      return { title: "Home" };
    },
  });
  const { prepare } = createRouterLinguini(catalog);
  assert.throws(() => prepare("de"), RangeError);
  assert.equal(await prepare("en").catch(error => error), failure);
  const request = prepare("en");
  assert.equal(request, prepare("en"));
  assert.equal((await request).title, "Home");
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
  const custom = {
    locales: ["en"],
    async prepareLinguini() { return { title: "Custom" }; },
  };
  assert.equal(prepare("en", custom), prepare("en", custom));
  await prepare("en", custom);
  assert.equal(render(custom), "Custom");
});

test("the first server render only suspends for a pending import", async () => {
  const calls = [];
  const catalog = createCatalog("en", {
    en: () => { calls.push("en"); return { hello: name => "Hello " + name }; },
    fr: async () => { calls.push("fr"); return { hello: name => "Bonjour " + name }; },
  });
  let release;
  const page = createPageCatalog({
    baseLocale: "en",
    sources: { en: () => new Promise(resolve => {
      calls.push("page");
      release = () => resolve({ default: { hello: name => "Welcome " + name } });
    }) },
  });
  await catalog.prepareLinguini("fr");
  const { LinguiniProvider, useLinguini, prepare } = createRouterLinguini(catalog);
  function Greeting() {
    return useLinguini().l.hello("Ada");
  }
  const render = (locale, source) => renderToString(h(Suspense, { fallback: "Loading" },
    h(LinguiniProvider, { locale, source, setLocale() {} }, h(Greeting)),
  ));
  assert.match(render("fr"), /Bonjour Ada/);
  assert.match(render("en"), /Hello Ada/);
  assert.match(render("en", page), /Loading/);
  const request = page.prepareLinguini("en");
  assert.equal(prepare("en", page), request);
  release();
  await request;
  assert.match(render("en", page), /Welcome Ada/);
  assert.deepEqual(calls, ["fr", "en", "page"]);
});

test("server renders suspend for new pages and use the exact namespace from a prepared switch", async () => {
  const calls = [];
  const source = locale => async () => {
    calls.push(locale);
    return { default: { title: locale === "fr" ? "Panier" : "Cart" } };
  };
  const useCart = createMountedPageHook({
    baseLocale: "en", sources: { en: source("en"), fr: source("fr") },
  });
  let prepare;
  const l = {
    mount: () => assert.fail("SSR cannot register live pages"),
    has(load) { prepare = load; return false; },
  };
  function Cart({ current }) {
    return h("p", null, useCart(current).title);
  }
  const stream = await renderToReadableStream(h(Cart, { current: { locale: "en", l } }));
  assert.equal(await new Response(stream).text(), "<p>Cart</p>");
  await prepare("fr");
  const current = { locale: "fr", l: { ...l, has: load => load === prepare } };
  assert.equal(renderToString(h(Cart, { current })), "<p>Panier</p>");
  assert.deepEqual(calls, ["en", "fr"]);
});

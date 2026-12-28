import assert from "node:assert/strict";
import test from "node:test";
import { createElement as h } from "react";
import { renderToString } from "react-dom/server";
import { createLocaleStore } from "@antepodeum/linguini-web/catalog";
import { createLocaleContext, createReactLinguini } from "@antepodeum/linguini-react";

test("a controlled route supplies the locale during render, including nested server trees", () => {
  const { LocaleProvider, resolveLocale, useLocale } = createLocaleContext({
    baseLocale: "en", isLocale: value => value === "en" || value === "fr",
  });
  const messages = { en: { title: "Cart" }, fr: { title: "Panier" } };
  function Title() {
    return h("p", null, messages[useLocale()].title);
  }
  const route = (value, ...children) => h(LocaleProvider, { value: resolveLocale(value) }, ...children);
  assert.equal(renderToString(route("fr", h(Title), route("en", h(Title)), h(Title))),
    "<p>Panier</p><p>Cart</p><p>Panier</p>");
  for (const value of [undefined, "__proto__", ["fr"]]) {
    assert.equal(renderToString(route(value, h(Title))), "<p>Cart</p>");
  }
  assert.throws(() => renderToString(h(Title)), /LocaleProvider/);
});

const catalog = {
  baseLocale: "en",
  createLinguini: locale => ({ greet: name => (locale === "en" ? "Hello " : "Bonjour ") + name }),
};
const { LinguiniProvider, useLinguini } = createReactLinguini(catalog);
function Greeting() {
  const { l, locale } = useLinguini();
  return h("p", { lang: locale }, l.greet("Ada"));
}

test("server rendering isolates subtrees and preserves message functions", async () => {
  const store = createLocaleStore(catalog);
  const render = () => renderToString(h(LinguiniProvider, { store },
    h(Greeting), h(LinguiniProvider, { locale: "fr" }, h(Greeting)), h(Greeting)));
  const en = '<p lang="en">Hello Ada</p>';
  const fr = '<p lang="fr">Bonjour Ada</p>';
  assert.equal(render(), en + fr + en);
  await store.setLocale("fr");
  assert.equal(render(), fr.repeat(3));
  assert.equal(renderToString(h(LinguiniProvider, null, h(Greeting))), en);
  assert.throws(() => renderToString(h(Greeting)), /LinguiniProvider/);
});

import assert from "node:assert/strict";
import test from "node:test";
import { createElement as h } from "react";
import { renderToString } from "react-dom/server";
import { createLocaleStore } from "@antepodeum/linguini-web/catalog";
import { createReactLinguini } from "@antepodeum/linguini-react";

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

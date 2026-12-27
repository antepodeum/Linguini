import assert from "node:assert/strict";
import test from "node:test";
import { createComponent } from "solid-js";
import { renderToString } from "solid-js/web";
import { createLocaleStore } from "@antepodeum/linguini-web/catalog";
import { createSolidLinguini } from "@antepodeum/linguini-solid";

test("the server resolves messages under the owning Solid root", async () => {
  const catalog = {
    baseLocale: "en",
    createLinguini: locale => ({ greet: name => (locale === "en" ? "Hi " : "Salut ") + name }),
  };
  const { LinguiniProvider, useLinguini } = createSolidLinguini(catalog);
  const store = createLocaleStore(catalog);
  function Greeting() {
    return useLinguini()().l.greet("Ada");
  }
  function render(props) {
    return renderToString(() => createComponent(LinguiniProvider, {
      ...props,
      get children() { return createComponent(Greeting, {}); },
    }));
  }
  assert.equal(render({ store }), "Hi Ada");
  await store.setLocale("fr");
  assert.equal(render({ store }), "Salut Ada");
  assert.equal(render({}), "Hi Ada");
  assert.throws(() => renderToString(Greeting), /LinguiniProvider/);
});

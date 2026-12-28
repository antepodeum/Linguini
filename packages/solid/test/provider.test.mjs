import assert from "node:assert/strict";
import test from "node:test";
import { createComponent } from "solid-js";
import { renderToString, renderToStringAsync } from "solid-js/web";
import { createLayoutCatalog, createLocaleStore, createPageCatalog, createPageSession } from "@antepodeum/linguini-web/catalog";
import { createPageResource, createSolidLinguini } from "@antepodeum/linguini-solid";

test("prepared functions render on the server without a serialized resource", async () => {
  const layout = createLayoutCatalog({ baseLocale: "en", locales: ["en", "fr"] });
  const page = createPageCatalog({
    baseLocale: "en",
    sources: {
      en: () => assert.fail("unexpected English import"),
      fr: async () => ({ default: { greet: name => "Salut " + name } }),
    },
  });
  await Promise.all([layout.prepareLinguini("fr"), page.prepareLinguini("fr")]);
  const { LinguiniProvider, useLinguini } = createSolidLinguini(createPageSession(layout));
  const render = () => createComponent(LinguiniProvider, {
    locale: "fr",
    get children() { return createPageResource(useLinguini(), page)().greet("Ada"); },
  });
  assert.equal(renderToString(render), "Salut Ada");
  assert.equal(await renderToStringAsync(render), "Salut Ada");
});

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

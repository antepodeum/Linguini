import assert from "node:assert/strict";
import test from "node:test";
import { createSSRApp, h } from "vue";
import { renderToString } from "vue/server-renderer";
import { createLocaleStore } from "@antepodeum/linguini-web/catalog";
import { createVueLinguini } from "@antepodeum/linguini-vue";

test("concurrent Vue renders keep locale and function messages request-local", async () => {
  const catalog = {
    baseLocale: "en",
    createLinguini: locale => ({ greet: name => (locale === "en" ? "Hi " : "Salut ") + name }),
  };
  const { provideLinguini, useLinguini } = createVueLinguini(catalog);
  const Greeting = {
    async setup() {
      const current = useLinguini();
      await Promise.resolve();
      return () => h("p", { lang: current.value.locale }, current.value.l.greet("Ada"));
    },
  };
  function render(locale) {
    return renderToString(createSSRApp({
      setup() {
        provideLinguini(locale);
        return () => h(Greeting);
      },
    }));
  }
  const store = createLocaleStore(catalog);
  await store.setLocale("fr");
  assert.deepEqual(await Promise.all([render("en"), render(store), render("fr"), render()]), [
    '<p lang="en">Hi Ada</p>', '<p lang="fr">Salut Ada</p>',
    '<p lang="fr">Salut Ada</p>', '<p lang="en">Hi Ada</p>',
  ]);
});

test("app providers keep each server request's reactive value isolated", async () => {
  const { installLinguini, useLinguini } = createVueLinguini({ baseLocale: "en" });
  async function render(locale) {
    const app = createSSRApp({
      setup() {
        const current = useLinguini();
        return () => h("p", current.value.locale);
      },
    });
    installLinguini(app, { value: { locale } });
    return renderToString(app);
  }
  assert.deepEqual(await Promise.all(["en", "fr"].map(render)), ["<p>en</p>", "<p>fr</p>"]);
});

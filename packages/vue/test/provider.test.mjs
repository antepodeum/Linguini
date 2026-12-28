import assert from "node:assert/strict";
import test from "node:test";
import { createSSRApp, effectScope, h, nextTick, shallowRef } from "vue";
import { renderToString } from "vue/server-renderer";
import { createCatalog, createLayoutCatalog, createLocaleStore, createPageSession } from "@antepodeum/linguini-web/catalog";
import { createVueLinguini, usePageMessages } from "@antepodeum/linguini-vue";

test("page messages follow session replacements, retries and disposal", async () => {
  const layout = createLayoutCatalog({ baseLocale: "en", locales: ["en", "fr", "it"] });
  await layout.prepareLinguini("en");
  const first = createPageSession(layout);
  const second = createPageSession(layout);
  const current = shallowRef(createLocaleStore(first).getSnapshot());
  const scope = effectScope();
  let attempts = 0;
  const page = createCatalog("en", {
    en: () => "Hi",
    fr: async () => {
      if (!attempts++) throw new Error("Offline");
      return "Salut";
    },
    it: () => assert.fail("disposed page was loaded"),
  });
  const messages = await scope.run(() => usePageMessages(current, page));
  await assert.rejects(first.prepareLinguini("fr"), /Offline/);
  assert.equal(messages.value, "Hi");
  await first.prepareLinguini("fr");
  current.value = createLocaleStore(second, "fr").getSnapshot();
  await nextTick();
  assert.equal(messages.value, "Salut");
  assert.equal((await first.prepareLinguini("en")).has(page.prepareLinguini), false);
  const l = await second.prepareLinguini("en");
  assert.ok(l.has(page.prepareLinguini));
  current.value = { ...current.value, locale: "en", l };
  await nextTick();
  assert.equal(messages.value, "Hi");
  scope.stop();
  await second.prepareLinguini("it");
});

test("a late mount keeps its text while loading and ignores a superseded response", async () => {
  const layout = createLayoutCatalog({ baseLocale: "en", locales: ["en", "fr", "it"] });
  const session = createPageSession(layout);
  await session.prepareLinguini("en");
  const current = shallowRef(createLocaleStore(session).getSnapshot());
  const pending = session.prepareLinguini("fr");
  const french = Promise.withResolvers();
  const page = createCatalog("en", { en: () => "Hi", fr: () => french.promise, it: () => "Ciao" });
  const scope = effectScope();
  const messages = await scope.run(() => usePageMessages(current, page));
  current.value = { ...current.value, locale: "fr", l: await pending };
  await nextTick();
  assert.equal(messages.value, "Hi");
  current.value = { ...current.value, locale: "it", l: await session.prepareLinguini("it") };
  await nextTick();
  french.resolve("Salut");
  await page.prepareLinguini("fr");
  await nextTick();
  assert.equal(messages.value, "Ciao");
  scope.stop();
});

test("async page setup renders request-local messages on the server", async () => {
  const layout = createLayoutCatalog({ baseLocale: "en", locales: ["en", "fr"] });
  const page = createCatalog("en", { en: async () => "Hi", fr: async () => "Salut" });
  async function render(locale) {
    await layout.prepareLinguini(locale);
    const { provideLinguini } = createVueLinguini(createPageSession(layout));
    return renderToString(createSSRApp({
      async setup() {
        const messages = await usePageMessages(provideLinguini(locale), page);
        return () => h("p", messages.value);
      },
    }));
  }
  assert.deepEqual(await Promise.all(["fr", "en"].map(render)), ["<p>Salut</p>", "<p>Hi</p>"]);
});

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

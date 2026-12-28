import assert from "node:assert/strict";
import test from "node:test";
import { get, writable } from "svelte/store";
import { createCatalog } from "@antepodeum/linguini-web/catalog";
import { createRouteLinguini } from "../dist/index.js";

function router(path, catalogs, onError) {
  return createRouteLinguini(path, {
    resolve(route) {
      const [locale, page] = route.split("/");
      return { route, locale, catalog: catalogs[page], layout: page !== "missing" };
    },
    navigate(route, locale) { path.set(locale + route.slice(route.indexOf("/"))); },
    onError,
  });
}

test("the latest route wins even if the initial request is still in flight", async () => {
  let release;
  const slow = new Promise(resolve => { release = resolve; });
  const path = writable("en/a");
  const pending = router(path, {
    a: createCatalog("en", { en: () => slow }),
    b: createCatalog("en", { en: () => ({ title: "B" }) }),
  });
  path.set("en/b");
  const current = await pending;
  release({ title: "A" });
  await new Promise(resolve => setImmediate(resolve));
  assert.equal(get(current.route), "en/b");
  assert.equal(current.store().getSnapshot().l.title, "B");
  current.destroy();
});

test("page and layout consumers keep their own messages on navigation", async () => {
  const loads = [];
  const catalog = page => createCatalog("en", Object.fromEntries(["en", "fr"].map(locale => [
    locale, () => {
      loads.push(locale + "/" + page);
      return { title: locale + "/" + page };
    },
  ])));
  const path = writable("fr/b");
  const current = await router(path, { a: catalog("a"), b: catalog("b"), missing: catalog("missing") });
  const page = current.store();
  const layout = current.store("layout");
  const seen = [];
  const stop = page.subscribe(() => seen.push(page.getSnapshot().l.title));
  assert.deepEqual(loads, ["fr/b"]);
  assert.equal(await page.setLocale("en"), "en");
  path.set("en/a");
  await new Promise(resolve => setImmediate(resolve));
  assert.equal(layout.getSnapshot().l.title, "en/a");
  path.set("fr/missing");
  await new Promise(resolve => setImmediate(resolve));
  assert.equal(get(current.route), "fr/missing");
  assert.equal(layout.getSnapshot().l.title, "en/a");
  assert.equal(page.getSnapshot().l.title, "en/b");
  assert.deepEqual(seen, ["fr/b", "en/b"]);
  stop();
  current.destroy();
  path.set("fr/a");
  assert.deepEqual(loads, ["fr/b", "en/b", "en/a", "fr/missing"]);
  await assert.rejects(page.setLocale("fr"), /disposed/);
});

test("a failed navigation keeps the previous route and can be retried", async () => {
  let failed = true;
  const errors = [];
  const a = createCatalog("en", {
    en: () => ({ title: "Hello" }),
    fr: () => {
      if (failed) throw new Error("offline");
      return { title: "Bonjour" };
    },
  });
  const current = await router(writable("en/a"), { a }, (error, path) => errors.push([error.message, path]));
  const page = current.store();
  await assert.rejects(page.setLocale("fr"), /offline/);
  assert.equal(get(current.route), "en/a");
  assert.equal(page.getSnapshot().l.title, "Hello");
  assert.deepEqual(errors, [["offline", "fr/a"]]);
  failed = false;
  await current.retry();
  assert.equal(get(current.route), "fr/a");
  assert.equal(page.getSnapshot().l.title, "Bonjour");
  current.destroy();
});

test("startup failure releases the subscription and teardown cancels publication", async () => {
  let stopped = 0;
  const path = writable("en/a", () => () => { stopped++; });
  const failed = createCatalog("en", { en: () => { throw new Error("offline"); } });
  await assert.rejects(router(path, { a: failed }), /offline/);
  assert.equal(stopped, 1);
  let release;
  const a = createCatalog("en", {
    en: () => ({ title: "Hello" }),
    fr: () => new Promise(resolve => { release = resolve; }),
  });
  const current = await router(path, { a });
  const changing = current.store().setLocale("fr");
  current.destroy();
  release({ title: "Bonjour" });
  assert.equal(await changing, "en");
  assert.equal(stopped, 2);
  assert.equal(get(current.route), "en/a");
});

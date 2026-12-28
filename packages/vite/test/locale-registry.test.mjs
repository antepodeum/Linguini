import assert from "node:assert/strict";
import test from "node:test";
import { createLocaleRegistry, prepareComponent, scopedLoader } from "../src/locale-registry.js";

test("importing an unused scope loads nothing, including across language changes", async () => {
  const reads = [];
  let locale = "en";
  const registry = createLocaleRegistry({
    en: () => { reads.push("en"); return { messages: ["Hello"] }; },
    fr: () => { reads.push("fr"); return { messages: ["Bonjour"] }; },
  }, () => locale, "en", Array.isArray);
  locale = "fr";
  assert.deepEqual(reads, []);
  await Promise.all([1, 2].map(() => prepareComponent(undefined, () => locale, registry.load)));
  assert.deepEqual(reads, ["fr"]);
  assert.equal(registry.getLocaleMessage(0), "Bonjour");
});

test("failed preparation rejects before exposing a reader and releases the request for retry", async () => {
  let attempts = 0;
  const current = () => "en";
  const registry = createLocaleRegistry({
    en: () => {
      if (++attempts === 1) throw new Error("offline");
      return { messages: [name => "Hello " + name] };
    },
  }, current, "en", Array.isArray);
  const prepare = () => prepareComponent(registry.getLocaleMessage, current, registry.load);
  await assert.rejects(prepare(), /offline/);
  const read = await prepare();
  assert.equal(read(0)("Ada"), "Hello Ada");
  assert.equal(attempts, 2);
});

test("a cached component waits for every scope in the latest language", async () => {
  const component = {};
  const calls = [];
  let locale = "fr";
  const prepare = () => prepareComponent(component, () => locale,
    async lang => { calls.push("a:" + lang); },
    async lang => { calls.push("b:" + lang); locale = "de"; });
  assert.equal(await prepare(), component);
  assert.deepEqual(calls, ["a:fr", "b:fr", "a:de", "b:de"]);
  const fail = async () => { throw new Error("offline"); };
  await assert.rejects(prepareComponent(component, () => locale, fail), /offline/);
});

test("scopes share code but keep initial fallback, pending loads and failures local", async () => {
  let locale = "fr";
  let attempts = 0;
  const first = createLocaleRegistry({
    __proto__: null,
    fr: () => ({ messages: ["Bonjour"] }),
    en: () => ++attempts === 1 ? { messages: {} } : { default: ["Hello"] }
  }, () => locale, "en", Array.isArray);
  const second = createLocaleRegistry({
    __proto__: null,
    en: () => ({ messages: ["Welcome"] })
  }, () => locale, "en", Array.isArray);
  await Promise.all([first.ready, second.ready]);
  assert.equal(first.load("fr"), undefined);
  assert.equal(first.getLocaleMessage(0), "Bonjour");
  assert.equal(second.getLocaleMessage(0), "Welcome");

  locale = "en";
  const request = first.load("en");
  assert.equal(first.load("en"), request);
  await assert.rejects(request, /locale module for en does not export messages/);
  assert.equal(first.getLocaleMessage(0), "Bonjour");
  await first.load("en");
  assert.equal(first.load("en"), undefined);
  assert.equal(attempts, 2);
  assert.equal(first.getLocaleMessage(0), "Hello");
  assert.equal(second.getLocaleMessage(0), "Welcome");
  assert.equal(await first.load("constructor"), undefined);
});

test("a throwing loader can be retried without retaining the rejected request", async () => {
  let attempts = 0;
  const registry = createLocaleRegistry({
    en() {
      if (++attempts === 1) throw new Error("offline");
      return { messages: ["Hello"] };
    }
  }, () => "en", "en", Array.isArray);
  await assert.rejects(registry.ready, /offline/);
  await registry.load("en");
  assert.equal(registry.getLocaleMessage(0), "Hello");
});

test("settling one language keeps other in-flight loads deduplicated", async () => {
  let resolveFrench;
  const registry = createLocaleRegistry({
    en: () => ({ messages: ["Hello"] }),
    fr: () => new Promise(resolve => { resolveFrench = resolve; })
  }, () => "en", "en", Array.isArray);
  const french = registry.load("fr");
  await registry.ready;
  assert.equal(registry.load("en"), undefined);
  assert.equal(registry.load("fr"), french);
  resolveFrench({ messages: ["Bonjour"] });
  await french;
  assert.equal(registry.load("fr"), undefined);
});

test("shared loader registers once, releases on last unmount and tolerates hot disposal", () => {
  const events = [];
  const load = () => {};
  const scope = scopedLoader(loader => {
    assert.equal(loader, load);
    events.push("mount");
    return () => events.push("unmount");
  }, load);
  const first = scope.acquireLocaleLoader();
  const second = scope.acquireLocaleLoader();
  first();
  first();
  assert.deepEqual(events, ["mount"]);
  second();
  assert.deepEqual(events, ["mount", "unmount"]);
  const third = scope.acquireLocaleLoader();
  scope.dispose();
  third();
  assert.deepEqual(events, ["mount", "unmount", "mount", "unmount"]);
});

test("a deferred scope starts one request on its first missing read and keeps the selected locale", async () => {
  let locale = "en";
  let loads = 0;
  const watched = [];
  let release;
  const fr = new Promise(resolve => { release = resolve; });
  const registry = createLocaleRegistry({
    en: () => ({ messages: ["Title", name => "Hello " + name] }),
    fr: () => { loads++; return fr; }
  }, () => locale, "en", Array.isArray, task => watched.push(task));
  await registry.ready;
  assert.equal(registry.getLocaleMessage(0), "Title");
  locale = "fr";
  assert.equal(loads, 0);
  assert.equal(registry.getLocaleMessage(0), "");
  assert.equal(registry.getLocaleMessage(1)("Ada"), "");
  assert.equal(loads, 1);
  assert.equal(watched.length, 2);
  assert.equal(watched[0], watched[1]);
  locale = "en";
  release({ messages: ["Titre", name => "Bonjour " + name] });
  await watched[0];
  assert.equal(registry.getLocaleMessage(1)("Ada"), "Hello Ada");
  locale = "fr";
  assert.equal(registry.getLocaleMessage(0), "Titre");
  assert.equal(registry.getLocaleMessage(1)("Ada"), "Bonjour Ada");
  assert.equal(loads, 1);
});

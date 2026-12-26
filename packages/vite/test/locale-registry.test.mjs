import assert from "node:assert/strict";
import test from "node:test";
import { createLocaleRegistry, scopedLoader } from "../src/locale-registry.js";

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
  assert.equal(first.getLocaleMessage(0), "Bonjour");
  assert.equal(second.getLocaleMessage(0), "Welcome");

  locale = "en";
  const request = first.load("en");
  assert.equal(first.load("en"), request);
  await assert.rejects(request, /locale module for en does not export messages/);
  assert.equal(first.getLocaleMessage(0), "Bonjour");
  await first.load("en");
  await first.load("en");
  assert.equal(attempts, 2);
  assert.equal(first.getLocaleMessage(0), "Hello");
  assert.equal(second.getLocaleMessage(0), "Welcome");
  assert.equal(await first.load("constructor"), undefined);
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

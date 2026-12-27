import assert from "node:assert/strict";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { test } from "node:test";
import { pathToFileURL } from "node:url";
import { groupCatalogModules } from "../src/catalog-groups.js";

test("one language import serves multiple namespaces without evaluating unrelated pages", async t => {
  const root = mkdtempSync(join(tmpdir(), "linguini-groups-"));
  t.after(() => rmSync(root, { recursive: true, force: true }));
  function write(file, code) {
    const path = join(root, file);
    mkdirSync(dirname(path), { recursive: true });
    writeFileSync(path, code);
  }
  write("package.json", '{"type":"module"}');
  const files = groupCatalogModules({ shop: ["title", "price"], help: ["faq"] }, ["en", "fr-CA"], "en");
  for (const [file, code] of files) write(file, code);
  // Other languages and pages intentionally have no modules on disk.
  write("locales/fr-CA/title.js", 'export const title = "Panier"; export default { title };');
  write("locales/fr-CA/price.js", 'export default { price: n => n + " $" };');
  const load = async name => (await import(pathToFileURL(join(root, "grouped", name + ".js")).href)).default;
  const title = await load("title");
  const price = await load("price");
  assert.equal(title.baseLocale, "en");
  assert.deepEqual(Object.keys(title.sources), ["en", "fr-CA"]);
  const [a, b] = await Promise.all([title.sources["fr-CA"](), price.sources["fr-CA"]()]);
  assert.deepEqual(a.default, { title: "Panier" });
  assert.equal(a.title, a.default.title);
  assert.equal(b.default.price(5), "5 $");
  assert.match(files.get("grouped/faq.js"), /catalogs\/faq\.js/);
  assert.ok([...files.keys()].every(file => !file.startsWith("catalogs/")));
});

test("grouped catalogs reject conflicting ownership and invalid module paths", () => {
  const group = groups => groupCatalogModules(groups, ["en"], "en");
  for (const input of [{ a: ["x"], b: ["x"] }, { "../a": ["x"] }, { a: ["../x"] }, { a: [] }]) {
    assert.throws(() => group(input), RangeError);
  }
  assert.throws(() => groupCatalogModules({}, ["../en"], "../en"), RangeError);
  assert.throws(() => groupCatalogModules({}, ["fr"], "en"), RangeError);
});

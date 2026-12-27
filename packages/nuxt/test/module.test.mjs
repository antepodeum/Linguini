import assert from "node:assert/strict";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import test from "node:test";
import { loadNuxt } from "@nuxt/kit";

test("the Nuxt module resolves custom bindings and installs the runtime plugin", async t => {
  const cwd = mkdtempSync(fileURLToPath(new URL("../.fixture-", import.meta.url)));
  mkdirSync(join(cwd, "app"));
  const file = join(cwd, "app", "custom.ts");
  writeFileSync(file, "export const plugin = () => {}; export const useLinguini = () => {};");
  const nuxt = await loadNuxt({
    cwd, dev: false,
    overrides: {
      devtools: { enabled: false },
      telemetry: false,
      compatibilityDate: "2026-01-01",
      modules: [[fileURLToPath(new URL("../dist/module.js", import.meta.url)), { config: "~/custom" }]],
    },
  }).catch(error => {
    rmSync(cwd, { recursive: true, force: true });
    throw error;
  });
  t.after(async () => {
    await nuxt.close();
    rmSync(cwd, { recursive: true, force: true });
  });
  assert.equal(nuxt.options.alias["#linguini/config"], file.replaceAll("\\", "/"));
  assert.ok(nuxt.options.build.transpile.includes("@antepodeum/linguini-nuxt"));
  assert.ok(nuxt.options.plugins.some(plugin => plugin.src?.endsWith("/dist/plugin.js")));
});

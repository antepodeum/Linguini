import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import path from "node:path";
import test from "node:test";
import { build } from "vite";
import { fileURLToPath, pathToFileURL } from "node:url";
import { linguini as viteLinguini } from "@antepodeum/linguini-vite";
import { linguini } from "../dist/vite.js";

test("shared generated date tables retain only the selected formatter in a real bundle", async (context) => {
  const root = await mkdtemp(path.join(tmpdir(), "linguini-date-tables-"));
  context.after(() => rm(root, { recursive: true, force: true }));
  await writeFile(path.join(root, "package.json"), '{"type":"module"}');
  const fixture = fileURLToPath(new URL("../../../tests/fixtures/golden/snapshots/js-date/skeletons.js", import.meta.url));
  const entry = "\0date-table-consumer";
  for (const [index, skeleton, expected] of [[0, "yMMMd", "Jan 2, 2024"], [1, "Hm", "13:04"]]) {
    const result = await build({
      root, configFile: false, logLevel: "silent",
      plugins: [{
        name: "date-table-consumer",
        resolveId(id) { if (id === entry) return id; },
        load(id) {
          if (id === entry) return `export {formatDate_skeleton_${skeleton} as formatDate} from ${JSON.stringify(fixture)};`;
        },
      }],
      build: {
        write: false, minify: false, target: "es2022",
        rollupOptions: { input: entry, preserveEntrySignatures: "strict" },
      },
    });
    const chunks = result.output.filter((item) => item.type === "chunk");
    assert.equal(chunks.length, 1);
    const code = chunks[0].code;
    assert.doesNotMatch(code, /["']AD["']|["']BC["']/, "sharing must not retain the unused era formatter");
    assert.doesNotMatch(code, /Math\.floor|["']Q1["']/, "unused quarter formatters must be absent");
    if (skeleton === "yMMMd") {
      assert.doesNotMatch(code, /getUTCHours|getUTCMinutes/);
      assert.equal([...code.matchAll(/["']Jan["']\s*,\s*["']Feb["']/g)].length, 1);
    } else {
      assert.doesNotMatch(code, /["']Jan["']|getUTCMonth/, "time-only consumers must drop all month tables");
    }
    const output = path.join(root, `consumer-${index}.js`);
    await writeFile(output, code);
    const module = await import(pathToFileURL(output).href);
    assert.deepEqual(Object.keys(module), ["formatDate"]);
    assert.equal(module.formatDate("2024-01-02T13:04:05Z"), expected);
  }
});

test("runs through a real Vite build", async (context) => {
  const root = await mkdtemp(path.join(tmpdir(), "linguini-vite-integration-"));
  context.after(() => rm(root, { recursive: true, force: true }));
  await mkdir(path.join(root, "linguini/schema"), { recursive: true });
  await mkdir(path.join(root, "linguini/locale"), { recursive: true });
  await writeFile(path.join(root, "linguini.toml"), '[project]\nname = "integration"\n');
  await writeFile(path.join(root, "linguini/schema/main.lgs"), "hello\n");
  await writeFile(path.join(root, "linguini/locale/en.lgl"), "hello = Hello\n");
  await writeFile(
    path.join(root, "index.html"),
    '<!doctype html><script type="module" src="/main.js"></script>'
  );
  await writeFile(path.join(root, "main.js"), 'document.body.dataset.ready = "true";\n');

  const reasons = [];
  await build({
    root,
    logLevel: "silent",
    plugins: [
      linguini({
        debounceMs: 0,
        build({ reason }) {
          reasons.push(reason);
        }
      })
    ],
    build: {
      outDir: "dist"
    }
  });

  assert.deepEqual(reasons, ["build-start"]);
});

for (const [kind, localeLoading] of [
  ["svelte", "eager"],
  ["ecmascript", "eager"],
  ["ecmascript", "dynamic"],
  ["custom", "eager"]
]) {
  test(`real multi-entry ${kind} ${localeLoading} build owns exact messages in shared and route chunks`, async (context) => {
    const locales = kind === "ecmascript" ? ["en", "fr"] : ["en"];
    const entry = kind === "svelte" ? "svelte.js" : kind === "ecmascript" ? "index.js" : "catalog.js";
    const importedNames = kind === "svelte" ? ["l", "messages"] : kind === "ecmascript" ? ["lgl", "lgl"] : ["catalog", "catalog"];
    const localeKey = kind === "svelte" ? "svelte_locale" : "locale";
    const effectsKey = kind === "svelte" ? "svelte_effects" : "effects";
    const localeFile = kind === "svelte" ? "svelte-locale.svelte.js" : "locale-state.js";
    const effectsFile = kind === "svelte" ? "svelte-effects.svelte.js" : "effects.js";
    const plugin = kind === "svelte" ? linguini : viteLinguini;
    const adapter = kind === "custom" ? {
      entry, messageExports: ["catalog"], localeHelper: localeKey, effectsHelper: effectsKey,
    } : undefined;

    const root = await mkdtemp(path.join(tmpdir(), "linguini-vite-bundler-"));
    context.after(() => rm(root, { recursive: true, force: true }));
    const generated = path.join(root, "generated/linguini");
    await mkdir(path.join(generated, "bundler/messages/main/title"), { recursive: true });
    await mkdir(path.join(generated, "bundler/messages/main/items"), { recursive: true });
    await writeFile(
      path.join(root, "linguini.toml"),
      [
        "[project]",
        'name = "bundler-integration"',
        'default_locale = "en"',
        `locales = ${JSON.stringify(locales)}`,
        "[targets.ts]",
        'out = "generated/linguini"',

        "[targets.ts.bundler]",
        'sources = ["entry-one.js", "entry-two.js"]',
        `locale_loading = "${localeLoading}"`,
        ""
      ].join("\n")
    );
    await writeFile(
      path.join(generated, entry),
      'import "./index.js"; throw new Error("FORBIDDEN_SVELTE");\n'
    );
    if (entry !== "index.js") await writeFile(path.join(generated, "index.js"), 'throw new Error("FORBIDDEN_INDEX");\n');
    await writeFile(
      path.join(generated, localeFile),
      'export function getCurrentLocale() { return "en"; }\n'
    );
    await writeFile(
      path.join(generated, effectsFile),
      "globalThis.__linguiniEffects = true;\n"
    );
    const titleModule = path.join(generated, "bundler/messages/main/title/en.js");
    const itemsModule = path.join(generated, "bundler/messages/main/items/en.js");
    await writeFile(titleModule, 'export const message = "EXACT_TITLE";\n');
    await writeFile(itemsModule, 'export function message(count) { return `EXACT_ITEMS:${count}`; }\n');
    if (kind === "ecmascript") {
      await writeFile(path.join(generated, "bundler/messages/main/title/fr.js"), 'export const message = "FORBIDDEN_FR_TITLE";\n');
      await writeFile(path.join(generated, "bundler/messages/main/items/fr.js"), 'export function message(count) { return `FORBIDDEN_FR_ITEMS:${count}`; }\n');
    }
    const specifier = (file) => file === "entry-one.js" ? "$linguini" : `./generated/linguini/${entry}`;
    const sources = {
      "entry-one.js": [
        `import { ${importedNames[0]} as l } from "${specifier("entry-one.js")}";`,
        "export const title = l.main.title;",
        "export const items = l.main.items(2);",
        ""
      ].join("\n"),
      "entry-two.js": [
        `import { ${importedNames[1]} as l } from "./generated/linguini/${entry}";`,
        "export const title = l.main.title;",
        ""
      ].join("\n")
    };
    const applications = {};
    for (const [file, source] of Object.entries(sources)) {
      await writeFile(path.join(root, file), source);
      const declarationText = source.slice(0, source.indexOf("\n"));
      const declarationStart = 0;
      const declarationEnd = Buffer.byteLength(declarationText);
      const imported = importedNames[file === "entry-one.js" ? 0 : 1];
      const itemText = `${imported} as l`;
      const itemStart = Buffer.from(source).indexOf(Buffer.from(itemText));
      const refs = [];
      for (const [needle, message, kind, arity] of [
        ["l.main.title", "main.title", "value", 0],
        ["l.main.items", "main.items", "call", 1]
      ]) {
        const start = Buffer.from(source).indexOf(Buffer.from(needle));
        if (start >= 0) {
          refs.push({
            message,
            start,
            end: start + Buffer.byteLength(needle),
            kind,
            local: "l",
            provenance: {
              kind: "imported",
              module_specifier: specifier(file),
              symbol: imported
            },
            arity,
            binding_id: `${file}:binding`
          });
        }
      }
      applications[file] = {
        source_id: 2147483648 + Object.keys(applications).length,
        sha256: createHash("sha256").update(Buffer.from(source)).digest("hex"),
        byte_length: Buffer.byteLength(source),
        unresolved: [],
        analysis_dynamic_prefixes: [],
        dynamic_references: [],
        references: refs,
        imports: [
          {
            binding_id: `${file}:binding`,
            module_specifier: specifier(file),
            imported,
            local: "l",
            declaration_start: declarationStart,
            declaration_end: declarationEnd,
            item_start: itemStart,
            item_end: itemStart + Buffer.byteLength(itemText),
            removal_start: declarationStart,
            removal_end: declarationEnd,
            module_specifier_start: declarationStart,
            module_specifier_end: declarationEnd,
            imported_start: itemStart,
            imported_end: itemStart + imported.length,
            local_start: itemStart + itemText.length - 1,
            local_end: itemStart + itemText.length,
            analyzer_exact_uses_only: true,
            analyzer_tracked_uses_only: true,
            transformable: true
          }
        ]
      };
    }
    const manifest = {
      version: 1,
      locale_loading: localeLoading,
      base_locale: "en",
      configured_locales: locales,
      effective_locales: locales,
      sources: [{ id: 1, path: "linguini/schema/main.lgs" }],
      runtime_helpers: kind === "ecmascript" ? {} : {
        [localeKey]: { import: `./${localeFile}`, file: localeFile },
        [effectsKey]: { import: `./${effectsFile}`, file: effectsFile }
      },
      messages: {
        "main.title": {
          arity: 0,
          locales: {
            en: { module: "bundler/messages/main/title/en.js", source_ids: [1] },
            ...(kind === "ecmascript" ? { fr: { module: "bundler/messages/main/title/fr.js", source_ids: [1] } } : {})
          }
        },
        "main.items": {
          arity: 1,
          locales: {
            en: { module: "bundler/messages/main/items/en.js", source_ids: [1] },
            ...(kind === "ecmascript" ? { fr: { module: "bundler/messages/main/items/fr.js", source_ids: [1] } } : {})
          }
        }
      },
      message_runtimes: {
        en: { module: "locales/en/_runtime.js", source_ids: [1] },
        ...(kind === "ecmascript" ? { fr: { module: "locales/fr/_runtime.js", source_ids: [1] } } : {})
      },
      message_semantics: [],
      applications
    };
    await writeFile(path.join(generated, "bundler/manifest.json"), JSON.stringify(manifest));

    const result = await build({
      root,
      logLevel: "silent",
      plugins: [plugin({ root, buildOnStart: false, ...(adapter ? { adapter } : {}) })],
      build: {
        write: false,
        rollupOptions: {
          preserveEntrySignatures: "strict",
          input: {
            one: path.join(root, "entry-one.js"),
            two: path.join(root, "entry-two.js")
          }
        }
      }
    });
    const chunks = result.output.filter((output) => output.type === "chunk");
    const combined = chunks.map((chunk) => chunk.code).join("\n");
    assert.match(combined, /EXACT_TITLE/);
    assert.match(combined, /EXACT_ITEMS/);
    if (kind !== "ecmascript") assert.match(combined, /__linguiniEffects/);
    assert.doesNotMatch(combined, /FORBIDDEN_SVELTE|FORBIDDEN_INDEX|virtual:linguini/);
    const titleOwner = chunks.find((chunk) => Object.keys(chunk.modules).includes(titleModule));
    const itemsOwner = chunks.find((chunk) => Object.keys(chunk.modules).includes(itemsModule));
    assert.ok(titleOwner && !titleOwner.isEntry, "shared title message must own a shared chunk");
    assert.ok(itemsOwner?.isEntry, "route-only items message must stay with one entry");
    if (kind === "ecmascript") assert.doesNotMatch(combined, /__linguiniEffects/);
    if (kind !== "custom") {
      assert.doesNotMatch(combined, /FORBIDDEN_FR_|getCurrentLocale|registerLocaleLoader|\bawait\b/);
      assert.ok(chunks.every(chunk => chunk.dynamicImports.length === 0));
      for (const chunk of chunks) {
        for (const [id, details] of Object.entries(chunk.modules)) {
          if (id.includes("\0virtual:linguini/message/")) {
            assert.equal(details.renderedLength, 0, "base-locale facades must compile away");
          }
        }
      }
    } else {
      assert.ok(
        chunks.some((chunk) =>
          Object.keys(chunk.modules).some((id) => id.includes("\0virtual:linguini/message/"))
        )
      );
    }
    const outputRoot = path.join(root, "output");
    await mkdir(outputRoot);
    await writeFile(path.join(outputRoot, "package.json"), '{"type":"module"}');
    for (const chunk of chunks) {
      await mkdir(path.dirname(path.join(outputRoot, chunk.fileName)), { recursive: true });
      await writeFile(path.join(outputRoot, chunk.fileName), chunk.code);
    }
    const one = chunks.find((chunk) => chunk.isEntry && chunk.name === "one");
    const evaluated = await import(pathToFileURL(path.join(outputRoot, one.fileName)).href);
    assert.equal(evaluated.title, "EXACT_TITLE");
    assert.equal(evaluated.items, "EXACT_ITEMS:2");

  });
}

for (const [mode, style] of ["stateful", "fixed", "stateless"].flatMap(mode =>
  ["named", "namespace", "namespace-with-control"].map(style => [mode, style])
)) {
  const stateless = mode === "stateless";
  const locales = mode === "stateful" ? ["en", "fr"] : ["en"];
  test(`real Vite ${mode} ${style} build executes finite dynamic refs without eager barrel`, async (context) => {
    const imported = stateless ? "lgl" : "l";
    const namespace = style !== "named";
    const retain = style === "namespace-with-control";
    const local = namespace ? "catalog" : "l";
    const receiver = namespace ? `${local}.${imported}` : local;
    const moduleSpecifier = `./generated/linguini/${stateless ? "index.js" : "svelte.js"}`;
    const root = await mkdtemp(path.join(tmpdir(), "linguini-vite-dynamic-"));
    context.after(() => rm(root, { recursive: true, force: true }));
    const generated = path.join(root, "generated/linguini");
    const entry = path.join(root, "entry.js");
    const source = [
      `import ${namespace ? `* as ${local}` : `{ ${imported} as ${local} }`} from "${moduleSpecifier}";`,
      ...(retain ? [`export const changed = ${local}.setLocale("fr");`] : []),
      `export const fixed = ${receiver}.main.title;`,
      `export const formatter = ${receiver}.main.items;`,
      `export const upper = () => ${receiver}.main["title"] /* Привет */ .toLowerCase();`,
      `export const length = () => ${receiver}["main"].title.length;`,
      `export const boundCall = () => ${receiver}["main"].items.call(undefined,3);`,
      `export function select(key) { return ${receiver}.main[key]; }`,
      `export function invoke(action) { return ${receiver}.main[action](2); }`,
      ""
    ].join("\n");
    await mkdir(path.join(generated, "bundler/messages/main/title"), { recursive: true });
    await mkdir(path.join(generated, "bundler/messages/main/items"), { recursive: true });
    await writeFile(
      path.join(root, "linguini.toml"),
      [
        "[targets.ts]",
        'out = "generated/linguini"',

        "[targets.ts.bundler]",
        'sources = ["entry.js"]',
        "[targets.ts.bundler.dynamic]",
        'mode = "bundle"',
        'allow = ["main.items", "main.title"]',
        ""
      ].join("\n")
    );
    await writeFile(entry, source);
    await writeFile(
      path.join(generated, "svelte.js"),
      'import "./index.js"; throw new Error("FORBIDDEN_DYNAMIC_SVELTE");\n'
    );
    await writeFile(
      path.join(generated, "index.js"),
      'throw new Error("FORBIDDEN_DYNAMIC_INDEX");\n'
    );
    await writeFile(
      path.join(generated, "svelte-locale.svelte.js"),
      'export function getCurrentLocale() { return "en"; }\n'
    );
    if (retain) await writeFile(path.join(generated, stateless ? "index.js" : "svelte.js"), [
      `export const ${imported} = {main:{title:"FORBIDDEN_WHOLE_CATALOG"}};`,
      'export function setLocale(locale) { return locale; }',
    ].join("\n"));
    const titleModule = path.join(generated, "bundler/messages/main/title/en.js");
    const itemsModule = path.join(generated, "bundler/messages/main/items/en.js");
    await writeFile(
      titleModule,
      'export const message = "EXACT_DYNAMIC_TITLE";\n'
    );
    await writeFile(
      itemsModule,
      'export function message(count) { return `EXACT_DYNAMIC_ITEMS:${count}`; }\n'
    );
    const declarationText = source.slice(0, source.indexOf("\n"));
    const declarationStart = 0;
    const declarationEnd = Buffer.byteLength(declarationText);
    const itemStart = Buffer.from(source).indexOf(Buffer.from(namespace ? "*" : imported));
    const bindingId = "entry:binding";
    const reference = (needle, message, kind, arity) => {
      const start = Buffer.from(source).indexOf(Buffer.from(needle));
      return {
        message,
        start,
        end: start + Buffer.byteLength(needle),
        kind,
        local,
        provenance: {
          kind: "imported",
          module_specifier: moduleSpecifier,
          symbol: imported
        },
        arity,
        binding_id: bindingId
      };
    };
    const dynamicReference = (needle, key, referenceKind) => {
      const bytes = Buffer.from(source);
      const start = bytes.indexOf(Buffer.from(needle));
      const end = start + Buffer.byteLength(needle);
      const receiverEnd = start + Buffer.byteLength(`${receiver}.main`);
      const keyStart = bytes.indexOf(Buffer.from(key), receiverEnd);
      return {
        kind: "computed",
        prefix: "main",
        span: { start, end },
        receiver_span: { start, end: receiverEnd },
        key_span: { start: keyStart, end: keyStart + Buffer.byteLength(key) },
        reference_kind: referenceKind,
        local,
        provenance: {
          kind: "imported",
          module_specifier: moduleSpecifier,
          symbol: imported
        },
        binding_id: bindingId,
        messages: [
          { message: "main.items", key: "items", arity: 1 },
          { message: "main.title", key: "title", arity: 0 }
        ]
      };
    };
    const manifest = {
      version: 1,
      locale_loading: "eager",
      base_locale: "en",
      configured_locales: locales,
      effective_locales: locales,
      sources: [{ id: 1, path: "linguini/schema/main.lgs" }],
      runtime_helpers: stateless ? {} : {
        svelte_locale: {
          import: "./svelte-locale.svelte.js",
          file: "svelte-locale.svelte.js"
        }
      },
      messages: {
        "main.items": {
          arity: 1,
          locales: {
            en: { module: "bundler/messages/main/items/en.js", source_ids: [1] }
          }
        },
        "main.title": {
          arity: 0,
          locales: {
            en: { module: "bundler/messages/main/title/en.js", source_ids: [1] }
          }
        }
      },
      message_runtimes: Object.fromEntries(locales.map(locale => [
        locale, { module: `locales/${locale}/_runtime.js`, source_ids: [1] }
      ])),
      message_semantics: [],
      applications: {
        "entry.js": {
          source_id: 2147483648,
          sha256: createHash("sha256").update(Buffer.from(source)).digest("hex"),
          byte_length: Buffer.byteLength(source),
          unresolved: [],
          analysis_dynamic_prefixes: ["main"],
          references: [
            reference(`${receiver}.main.title`, "main.title", "value", 0),
            reference(`${receiver}.main.items`, "main.items", "value", 1),
            reference(`${receiver}.main["title"]`, "main.title", "value", 0),
            reference(`${receiver}["main"].title`, "main.title", "value", 0),
            reference(`${receiver}["main"].items`, "main.items", "value", 1),
          ],
          dynamic_references: [
            dynamicReference(`${receiver}.main[key]`, "key", "value"),
            dynamicReference(`${receiver}.main[action]`, "action", "call")
          ],
          imports: [
            {
              binding_id: bindingId,
              module_specifier: moduleSpecifier,
              imported: namespace ? "*" : imported,
              retain_import: retain,
              local,
              declaration_start: declarationStart,
              declaration_end: declarationEnd,
              item_start: itemStart,
              item_end: itemStart + (namespace ? 1 : imported.length) + " as ".length + local.length,
              removal_start: declarationStart,
              removal_end: declarationEnd,
              module_specifier_start: declarationStart,
              module_specifier_end: declarationEnd,
              imported_start: itemStart,
              imported_end: itemStart + (namespace ? 1 : imported.length),
              local_start: itemStart + (namespace ? 1 : imported.length) + " as ".length,
              local_end: itemStart + (namespace ? 1 : imported.length) + " as ".length + local.length,
              analyzer_exact_uses_only: false,
              analyzer_tracked_uses_only: true,
              transformable: true
            }
          ]
        }
      }
    };
    await mkdir(path.join(generated, "bundler"), { recursive: true });
    await writeFile(
      path.join(generated, "bundler/manifest.json"),
      JSON.stringify(manifest)
    );

    const result = await build({
      root,
      logLevel: "silent",
      plugins: [(stateless ? viteLinguini : linguini)({ root, buildOnStart: false })],
      build: {
        write: false,
        rollupOptions: { input: entry, preserveEntrySignatures: "strict" }
      }
    });
    const chunks = result.output.filter((output) => output.type === "chunk");
    const combined = chunks.map((chunk) => chunk.code).join("\n");
    assert.match(combined, /EXACT_DYNAMIC_TITLE/);
    assert.match(combined, /EXACT_DYNAMIC_ITEMS/);
    assert.match(combined, /Object\.create\(null\)/);
    assert.doesNotMatch(
      combined,
      /FORBIDDEN_DYNAMIC_SVELTE|FORBIDDEN_DYNAMIC_INDEX|FORBIDDEN_WHOLE_CATALOG|virtual:linguini/
    );
    const modules = chunks.flatMap((chunk) => Object.keys(chunk.modules));
    assert.ok(modules.includes(titleModule));
    assert.ok(modules.includes(itemsModule));
    if (mode !== "stateful") {
      assert.doesNotMatch(combined, /getCurrentLocale|registerLocaleLoader/);
      for (const chunk of chunks) {
        for (const [id, details] of Object.entries(chunk.modules)) {
          if (id.includes("\0virtual:linguini/message/")) assert.equal(details.renderedLength, 0);
        }
      }
    } else {
      assert.ok(modules.filter((id) => id.includes("\0virtual:linguini/message/")).length >= 2);
    }
    const output = path.join(root, "output");
    await mkdir(output);
    await writeFile(path.join(output, "package.json"), '{"type":"module"}');
    for (const chunk of chunks) {
      const destination = path.join(output, chunk.fileName);
      await mkdir(path.dirname(destination), { recursive: true });
      await writeFile(destination, chunk.code);
    }
    const entryChunk = chunks.find(chunk => chunk.isEntry);
    const evaluated = await import(pathToFileURL(path.join(output, entryChunk.fileName)).href);
    if (retain) assert.equal(evaluated.changed, "fr");
    assert.equal(evaluated.fixed, "EXACT_DYNAMIC_TITLE");
    assert.equal(evaluated.formatter(4), "EXACT_DYNAMIC_ITEMS:4");
    assert.equal(evaluated.upper(), "exact_dynamic_title");
    assert.equal(evaluated.length(), "EXACT_DYNAMIC_TITLE".length);
    assert.equal(evaluated.boundCall(), "EXACT_DYNAMIC_ITEMS:3");
    assert.equal(evaluated.select("title"), "EXACT_DYNAMIC_TITLE");
    assert.equal(evaluated.select("items")(3), "EXACT_DYNAMIC_ITEMS:3");
    assert.equal(evaluated.invoke("items"), "EXACT_DYNAMIC_ITEMS:2");
    assert.equal(evaluated.select("missing"), undefined);
    assert.throws(() => evaluated.invoke("title"), TypeError);
  });
}

test("real dynamic client boundaries keep inactive locales out of entry and SSR stays static", async (context) => {
  const root = await mkdtemp(path.join(tmpdir(), "linguini-vite-dynamic-"));
  context.after(() => rm(root, { recursive: true, force: true }));
  const generated = path.join(root, "generated/linguini");
  await mkdir(path.join(generated, "bundler/messages/main/title"), { recursive: true });
  await mkdir(path.join(generated, "bundler"), { recursive: true });
  await writeFile(
    path.join(root, "linguini.toml"),
    [
      "[targets.ts]",
      'out = "generated/linguini"',

      "[targets.ts.bundler]",
      'sources = ["entry.js"]',
      'locale_loading = "dynamic"',
      ""
    ].join("\n")
  );
  const virtualMessage = "virtual:linguini/message/6d61696e2e7469746c65";
  await writeFile(
    path.join(root, "entry.js"),
    `import { message } from ${JSON.stringify(virtualMessage)};\nexport const rendered = message();\n`
  );
  await writeFile(
    path.join(generated, "svelte-locale.js"),
    [
      'export function getCurrentLocale() { return "en"; }',
      "export function registerLocaleLoader() { return () => {}; }",
      ""
    ].join("\n")
  );
  await writeFile(
    path.join(generated, "bundler/messages/main/title/en.js"),
    'export function message() { return "CURRENT_EN"; }\n'
  );
  await writeFile(
    path.join(generated, "bundler/messages/main/title/fr.js"),
    'export function message() { return "CURRENT_FR"; }\n'
  );
  await writeFile(
    path.join(generated, "bundler/manifest.json"),
    JSON.stringify({
      version: 1,
      locale_loading: "dynamic",
      base_locale: "en",
      configured_locales: ["en", "fr"],
      effective_locales: ["en", "fr"],
      sources: [],
      runtime_helpers: {
        svelte_locale: {
          import: "./svelte-locale.js",
          file: "svelte-locale.js"
        }
      },
      message_runtimes: {
        en: { module: "locales/en/_runtime.js", source_ids: [] },
        fr: { module: "locales/fr/_runtime.js", source_ids: [] }
      },
      message_semantics: [],
      messages: {
        "main.title": {
          arity: 0,
          locales: {
            en: {
              module: "bundler/messages/main/title/en.js",
              source_ids: []
            },
            fr: {
              module: "bundler/messages/main/title/fr.js",
              source_ids: []
            }
          }
        }
      },
      applications: {}
    })
  );

  const clientResult = await build({
    root,
    logLevel: "silent",
    plugins: [linguini({ root, buildOnStart: false })],
    build: {
      write: false,
      rollupOptions: { input: path.join(root, "entry.js") }
    }
  });
  const clientChunks = clientResult.output.filter((output) => output.type === "chunk");
  const clientEntry = clientChunks.find((chunk) => chunk.isEntry);
  assert.ok(clientEntry);
  assert.match(clientChunks.map((chunk) => chunk.code).join("\n"), /CURRENT_EN|CURRENT_FR/);
  assert.ok(clientChunks.some((chunk) => chunk.code.includes("CURRENT_FR")));
  assert.doesNotMatch(clientEntry.code, /CURRENT_FR/);
  assert.equal(
    clientEntry.imports.some((file) => file.includes("fr-")),
    false,
    "inactive locale must not be a static entry import"
  );

  const ssrResult = await build({
    root,
    logLevel: "silent",
    plugins: [linguini({ root, buildOnStart: false })],
    build: {
      write: false,
      ssr: path.join(root, "entry.js"),
      rollupOptions: { input: path.join(root, "entry.js") }
    }
  });
  const ssrCode = ssrResult.output
    .filter((output) => output.type === "chunk")
    .map((chunk) => chunk.code)
    .join("\n");
  assert.match(ssrCode, /CURRENT_EN/);
  assert.match(ssrCode, /CURRENT_FR/);
  assert.doesNotMatch(ssrCode, /registerLocaleLoader|import\(/);
  assert.match(ssrCode, /rendered/);
});

test("real dynamic client graph shares one locale registry across message facades", async (context) => {
  const root = await mkdtemp(path.join(tmpdir(), "linguini-vite-dynamic-registry-"));
  context.after(() => rm(root, { recursive: true, force: true }));
  const generated = path.join(root, "generated/linguini");
  await mkdir(path.join(generated, "bundler/messages/main/title"), { recursive: true });
  await mkdir(path.join(generated, "bundler/messages/main/items"), { recursive: true });
  await mkdir(path.join(generated, "bundler"), { recursive: true });
  await writeFile(
    path.join(root, "linguini.toml"),
    [
      "[targets.ts]",
      'out = "generated/linguini"',

      "[targets.ts.bundler]",
      'sources = ["entry.js"]',
      'locale_loading = "dynamic"',
      ""
    ].join("\n")
  );
  const titleId = "virtual:linguini/message/6d61696e2e7469746c65";
  const itemsId = "virtual:linguini/message/6d61696e2e6974656d73";
  await writeFile(
    path.join(root, "entry.js"),
    [
      `import { message as title } from ${JSON.stringify(titleId)};`,
      `import { message as items } from ${JSON.stringify(itemsId)};`,
      "export const rendered = [title(), items(2)];",
      ""
    ].join("\n")
  );
  await writeFile(
    path.join(generated, "svelte-locale.js"),
    [
      'let current = "en";',
      "const loaders = new Set();",
      "export function getCurrentLocale() { return current; }",
      "export function registerLocaleLoader(loader) { loaders.add(loader); return () => loaders.delete(loader); }",
      "export async function prepareLocale(locale) { await Promise.all([...loaders].map((loader) => loader(locale))); }",
      ""
    ].join("\n")
  );
  for (const locale of ["en", "fr"]) {
    await writeFile(
      path.join(generated, `bundler/messages/main/title/${locale}.js`),
      `export function message() { return ${JSON.stringify(`${locale.toUpperCase()}_TITLE`)}; }\n`
    );
    await writeFile(
      path.join(generated, `bundler/messages/main/items/${locale}.js`),
      `export function message(value) { return ${JSON.stringify(`${locale.toUpperCase()}_ITEMS:`)} + value; }\n`
    );
  }
  await writeFile(
    path.join(generated, "bundler/manifest.json"),
    JSON.stringify({
      version: 1,
      locale_loading: "dynamic",
      base_locale: "en",
      configured_locales: ["en", "fr"],
      effective_locales: ["en", "fr"],
      sources: [],
      runtime_helpers: {
        svelte_locale: { import: "./svelte-locale.js", file: "svelte-locale.js" }
      },
      message_runtimes: {
        en: { module: "locales/en/_runtime.js", source_ids: [] },
        fr: { module: "locales/fr/_runtime.js", source_ids: [] }
      },
      message_semantics: [],
      messages: {
        "main.title": {
          arity: 0,
          locales: {
            en: { module: "bundler/messages/main/title/en.js", source_ids: [] },
            fr: { module: "bundler/messages/main/title/fr.js", source_ids: [] }
          }
        },
        "main.items": {
          arity: 1,
          locales: {
            en: { module: "bundler/messages/main/items/en.js", source_ids: [] },
            fr: { module: "bundler/messages/main/items/fr.js", source_ids: [] }
          }
        }
      },
      applications: {}
    })
  );
  for (const locale of ["en", "fr"]) {
    await mkdir(path.join(generated, `locales/${locale}`), { recursive: true });
    await writeFile(path.join(generated, `locales/${locale}/_runtime.js`), "export {};\n");
  }

  const result = await build({
    root,
    logLevel: "silent",
    plugins: [linguini({ root, buildOnStart: false })],
    build: {
      write: false,
      rollupOptions: { input: path.join(root, "entry.js") }
    }
  });
  const chunks = result.output.filter((output) => output.type === "chunk");
  const registryChunks = chunks.filter((chunk) =>
    Object.keys(chunk.modules).some((id) => id.includes("\0virtual:linguini/locale-registry"))
  );
  assert.equal(registryChunks.length, 1);
  const registry = registryChunks[0];
  assert.ok(Object.keys(registry.modules).some((id) => id.includes("\0virtual:linguini/message/")));
  assert.equal(
    chunks.filter((chunk) =>
      Object.keys(chunk.modules).some((id) => id.includes("\0virtual:linguini/locale/"))
    ).length,
    2
  );
  assert.match(chunks.map((chunk) => chunk.code).join("\n"), /EN_TITLE|FR_TITLE/);
  assert.match(chunks.map((chunk) => chunk.code).join("\n"), /EN_ITEMS|FR_ITEMS/);
});

async function scopedLocaleProject(context) {
  const root = await mkdtemp(path.join(tmpdir(), "linguini-vite-scoped-locales-"));
  context.after(() => rm(root, { recursive: true, force: true }));
  const generated = path.join(root, "generated/linguini");
  await writeFile(path.join(root, "package.json"), '{"type":"module"}');
  await mkdir(path.join(generated, "bundler/messages/main/title"), { recursive: true });
  await mkdir(path.join(generated, "bundler/messages/main/items"), { recursive: true });
  await mkdir(path.join(generated, "bundler/messages/main/unused"), { recursive: true });
  await writeFile(
    path.join(root, "linguini.toml"),
    [
      "[targets.ts]",
      'out = "generated/linguini"',

      "[targets.ts.bundler]",
      'sources = ["tiny.js", "large.js"]',
      'locale_loading = "dynamic"',
      ""
    ].join("\n")
  );
  await writeFile(
    path.join(generated, "svelte-locale.js"),
    [
      'let current = "fr";',
      'const loaders = new Set();',
      'export function getCurrentLocale() { return current; }',
      'export function registerLocaleLoader(loader) { loaders.add(loader); return () => loaders.delete(loader); }',
      'export async function setLocale(locale) { await Promise.all([...loaders].map(loader => loader(locale))); current = locale; }',

      ""
    ].join("\n")
  );
  await writeFile(path.join(generated, "svelte.js"), "export const l = {};\n");
  await writeFile(path.join(generated, "shared-value.js"), 'export const suffix = "DEPENDENCY";\n');
  await writeFile(path.join(generated, "shared-functions.js"), `
import {suffix} from './shared-value.js';
export function formatUsed(value) { return value + ':' + suffix; }
export function unusedHelper() { return 'FORBIDDEN_HELPER'; }
`);

  for (const locale of ["en", "fr"]) {
    for (const message of ["title", "items", "unused"]) {
      const marker = `${locale.toUpperCase()}_${message.toUpperCase()}`;
      const arity = message === "items" ? "value" : "";
      const body = arity
        ? `import {formatUsed} from '../../../../shared-functions.js';\nexport function message(value) { return ${JSON.stringify(marker + ":")} + formatUsed(value); }\n`
        : `export const message = ${JSON.stringify(marker)};\n`;
      await writeFile(
        path.join(generated, `bundler/messages/main/${message}/${locale}.js`),
        body
      );
    }
  }
  const sources = {
    "tiny.js": [
      'import { l } from "./generated/linguini/svelte.js";',
      'export { setLocale } from "./generated/linguini/svelte-locale.js";',
      "export function render() { return l.main.title; }",
      ""
    ].join("\n"),
    "large.js": [
      'import { l } from "./generated/linguini/svelte.js";',
      'export { setLocale } from "./generated/linguini/svelte-locale.js";',
      "export function render() { return [l.main.title, l.main.items(2)]; }",
      ""
    ].join("\n")
  };
  const applications = {};
  for (const [relative, source] of Object.entries(sources)) {
    await writeFile(path.join(root, relative), source);
    const declaration = source.slice(0, source.indexOf("\n"));
    const itemStart = Buffer.from(source).indexOf(Buffer.from("l"));
    const bindingId = `${relative}:binding`;
    const references = [];
    for (const [needle, message, kind, arity] of [
      ["l.main.title", "main.title", "value", 0],
      ["l.main.items", "main.items", "call", 1]
    ]) {
      const start = Buffer.from(source).indexOf(Buffer.from(needle));
      if (start < 0) continue;
      references.push({
        message,
        start,
        end: start + Buffer.byteLength(needle),
        kind,
        local: "l",
        provenance: {
          kind: "imported",
          module_specifier: "./generated/linguini/svelte.js",
          symbol: "l"
        },
        arity,
        binding_id: bindingId
      });
    }
    applications[relative] = {
      source_id: 2147483648 + Object.keys(applications).length,
      sha256: createHash("sha256").update(Buffer.from(source)).digest("hex"),
      byte_length: Buffer.byteLength(source),
      unresolved: [],
      analysis_dynamic_prefixes: [],
      dynamic_references: [],
      references,
      imports: [
        {
          binding_id: bindingId,
          module_specifier: "./generated/linguini/svelte.js",
          imported: "l",
          local: "l",
          declaration_start: 0,
          declaration_end: Buffer.byteLength(declaration),
          item_start: itemStart,
          item_end: itemStart + 1,
          removal_start: 0,
          removal_end: Buffer.byteLength(declaration),
          module_specifier_start: 0,
          module_specifier_end: Buffer.byteLength(declaration),
          imported_start: itemStart,
          imported_end: itemStart + 1,
          local_start: itemStart,
          local_end: itemStart + 1,
          analyzer_exact_uses_only: true,
          analyzer_tracked_uses_only: true,
          transformable: true
        }
      ]
    };
  }
  const locales = (message) =>
    Object.fromEntries(
      ["en", "fr"].filter(locale => message !== "items" || locale !== "fr").map((locale) => [
        locale,
        { module: `bundler/messages/main/${message}/${locale}.js`, source_ids: [] }
      ])
    );
  await mkdir(path.join(generated, "bundler"), { recursive: true });
  await writeFile(
    path.join(generated, "bundler/manifest.json"),
    JSON.stringify({
      version: 1,
      locale_loading: "dynamic",
      base_locale: "en",
      configured_locales: ["en", "fr"],
      effective_locales: ["en", "fr"],
      sources: [],
      runtime_helpers: {
        svelte_locale: { import: "./svelte-locale.js", file: "svelte-locale.js" }
      },
      message_runtimes: {
        en: { module: "locales/en/_runtime.js", source_ids: [] },
        fr: { module: "locales/fr/_runtime.js", source_ids: [] }
      },
      message_semantics: [],
      messages: {
        "main.title": { arity: 0, locales: locales("title") },
        "main.items": { arity: 1, locales: locales("items") },
        "main.unused": { arity: 0, locales: locales("unused") }
      },
      applications
    })
  );
  for (const locale of ["en", "fr"]) {
    await mkdir(path.join(generated, `locales/${locale}`), { recursive: true });
    await writeFile(path.join(generated, `locales/${locale}/_runtime.js`), "export {};\n");
  }
  return { root, generated, sources };
}

test("a production watch rebuild updates slots in untouched members of a locale group", { timeout: 15000 }, async (context) => {
  const { root, generated, sources } = await scopedLocaleProject(context);
  const entry = path.join(root, "pair.js");
  await writeFile(entry, 'export {render as tiny} from "./tiny.js"; export {render as large} from "./large.js";');
  const watcher = await build({
    root, logLevel: "silent",
    plugins: [linguini({ root, buildOnStart: false, localeGroup: () => "pair" })],
    build: {
      watch: {},
      rollupOptions: { input: entry, preserveEntrySignatures: "strict", output: { entryFileNames: "pair.js" } }
    }
  });
  function nextBuild() {
    return new Promise((resolve, reject) => {
      function handle(event) {
        if (event.code !== "END" && event.code !== "ERROR") return;
        watcher.off("event", handle);
        if (event.code === "ERROR") reject(event.error);
        else resolve();
      }
      watcher.on("event", handle);
    });
  }
  try {
    await nextBuild();
    const url = pathToFileURL(path.join(root, "dist/pair.js")).href;
    const before = await import(url);
    assert.equal(before.tiny(), "FR_TITLE");
    assert.deepEqual(before.large(), ["FR_TITLE", "EN_ITEMS:2:DEPENDENCY"]);

    // Removing items moves title from slot 1 to 0 without changing tiny.js.
    const file = path.join(generated, "bundler/manifest.json");
    const manifest = JSON.parse(await readFile(file, "utf8"));
    const apps = manifest.applications;
    apps["large.js"] = { ...apps["tiny.js"], source_id: apps["large.js"].source_id };
    const rebuilt = nextBuild();
    await writeFile(file, JSON.stringify(manifest));
    await writeFile(path.join(root, "large.js"), sources["tiny.js"]);
    await rebuilt;
    const after = await import(url + "?rebuilt");
    assert.equal(after.large(), "FR_TITLE");
    assert.equal(after.tiny(), "FR_TITLE");
  } finally {
    await watcher.close();
  }
});

test("real two-app build folds sparse fallback and owns the transitive locale closure", async (context) => {
  const { root, sources } = await scopedLocaleProject(context);
  context.after(() => { delete globalThis.__linguiniPayloadLoads; });

  const result = await build({
    root,
    logLevel: "silent",
    plugins: [linguini({ root, buildOnStart: false }), {
      name: "observe-locale-payload-evaluation",
      transform(code, id) {
        if (id.startsWith("\0virtual:linguini/locale/")) {
          return `globalThis.__linguiniPayloadLoads ??= [];\nglobalThis.__linguiniPayloadLoads.push(${JSON.stringify(id)});\n${code}`;
        }
      }
    }],
    build: {
      write: false,
      rollupOptions: {
        preserveEntrySignatures: "strict",
        input: { tiny: path.join(root, "tiny.js"), large: path.join(root, "large.js") }
      }
    }
  });
  const chunks = result.output.filter((output) => output.type === "chunk");
  const scopes = Object.fromEntries(
    ["tiny.js", "large.js"].map((relative) => [
      relative,
      Buffer.from(relative.normalize("NFC"), "utf8").toString("hex")
    ])
  );
  const registryChunks = chunks.filter(chunk =>
    Object.keys(chunk.modules).some(id => id.endsWith("/locale-registry.js"))
  );
  assert.equal(registryChunks.length, 1, "the two entries share a single registry implementation");
  const localeChunks = chunks.filter((chunk) =>
    Object.keys(chunk.modules).some((id) => id.includes("\0virtual:linguini/locale/"))
  );
  assert.equal(localeChunks.length, 4);
  for (const [relative, scope] of Object.entries(scopes)) {
    const owned = localeChunks.filter((chunk) =>
      Object.keys(chunk.modules).some((id) => id.includes(`/locale/${scope}/`))
    );
    assert.equal(owned.length, 2);
    for (const chunk of owned) {
      assert.equal(chunk.imports.length, 0, `${relative} locale payload must be self-contained`);
      assert.match(chunk.code, /EN_TITLE|FR_TITLE/);
      assert.doesNotMatch(chunk.code, /main\.title|main\.items|main\.unused/);
      if (relative === "tiny.js") {
        assert.doesNotMatch(chunk.code, /ITEMS|UNUSED/);
        assert.equal(
          Object.keys(chunk.modules).filter((id) => id.includes("/bundler/messages/") && id.includes(`linguini-scope=${scope}`)).length,
          1
        );
      } else {
        assert.match(chunk.code, /ITEMS/);
        assert.match(chunk.code, /EN_ITEMS/);
        assert.match(chunk.code, /DEPENDENCY/);
        assert.doesNotMatch(chunk.code, /FR_ITEMS|FORBIDDEN_HELPER/);
        for (const dependency of ["shared-functions.js", "shared-value.js"]) {
          assert.ok(Object.keys(chunk.modules).some(id => id.includes(dependency + "?linguini-scope=")));
        }
        assert.doesNotMatch(chunk.code, /UNUSED/);
        assert.equal(
          Object.keys(chunk.modules).filter((id) => id.includes("/bundler/messages/") && id.includes(`linguini-scope=${scope}`)).length,
          2
        );
      }
    }
    const entry = chunks.find((chunk) => chunk.isEntry && chunk.name === relative.slice(0, -3));
    assert.ok(entry);
    const modules = Object.keys(entry.modules);
    assert.ok(modules.includes(`\0virtual:linguini/locale-registry/${scope}`));
    const facades = modules.filter(id => id.includes(`/message/${scope}/`));
    // Text is a direct registry read. Callable messages retain their live binding.
    assert.deepEqual(facades, relative === "tiny.js" ? [] : [
      `\0virtual:linguini/message/${scope}/${Buffer.from("main.items").toString("hex")}`
    ]);
    assert.deepEqual(new Set(entry.dynamicImports), new Set(owned.map((chunk) => chunk.fileName)));
  }
  const output = path.join(root, "dist");
  for (const chunk of chunks) {
    const file = path.join(output, chunk.fileName);
    await mkdir(path.dirname(file), { recursive: true });
    await writeFile(file, chunk.code);
  }
  const entries = {};
  for (const name of ["tiny", "large"]) {
    const entry = chunks.find(chunk => chunk.isEntry && chunk.name === name);
    entries[name] = await import(pathToFileURL(path.join(output, entry.fileName)).href);
  }
  assert.equal(entries.tiny.render(), "FR_TITLE");
  assert.deepEqual(entries.large.render(), ["FR_TITLE", "EN_ITEMS:2:DEPENDENCY"]);
  assert.equal(globalThis.__linguiniPayloadLoads.length, 2);
  assert.ok(globalThis.__linguiniPayloadLoads.every(id => id.endsWith("/6672")), "Initial fallback must not evaluate an English payload");
  await entries.tiny.setLocale("en");
  assert.equal(entries.tiny.render(), "EN_TITLE");
  assert.deepEqual(entries.large.render(), ["EN_TITLE", "EN_ITEMS:2:DEPENDENCY"]);
  assert.equal(globalThis.__linguiniPayloadLoads.length, 4);
  assert.equal(globalThis.__linguiniPayloadLoads.filter(id => id.endsWith("/656e")).length, 2);

  await writeFile(path.join(root, "pair.js"), [
    'export {render as tiny, setLocale} from "./tiny.js";',
    'export {render as large} from "./large.js";'
  ].join("\n"));
  const grouped = await build({
    root, logLevel: "silent",
    plugins: [linguini({root, buildOnStart:false, localeGroup(source) {
      assert.ok(Object.hasOwn(sources, source));
      return "tiny.js"; // A group name may coincide with a source path.
    }})],
    build: {outDir:"grouped", rollupOptions: {
      input:path.join(root, "pair.js"), preserveEntrySignatures:"strict"
    }}
  });
  const pair = grouped.output.find(chunk => chunk.isEntry);
  assert.equal(pair.dynamicImports.length, 2);
  const shared = await import(pathToFileURL(path.join(root, "grouped", pair.fileName)).href);
  assert.equal(shared.tiny(), "FR_TITLE");
  assert.deepEqual(shared.large(), ["FR_TITLE", "EN_ITEMS:2:DEPENDENCY"]);
  await shared.setLocale("en");
  assert.equal(shared.tiny(), "EN_TITLE");
  assert.deepEqual(shared.large(), ["EN_TITLE", "EN_ITEMS:2:DEPENDENCY"]);

  await writeFile(path.join(root, "index.html"),
    '<head><meta charset="UTF-8"><script>performance.mark("start")</script></head>' +
    '<script type="module" src="/start.js"></script>');
  await writeFile(path.join(root, "start.js"), [
    'import {render} from "./tiny.js";',
    'document.title = render();',
    'window.more = () => import("./large.js");'
  ].join("\n"));
  const client = await build({
    root, base: "/shop/", logLevel: "silent", html: { cspNonce: "fixture" },
    plugins: [linguini({ root, buildOnStart: false, preloadLocale: "path" })],
    build: { write: false }
  });
  const html = client.output.find(item => item.fileName === "index.html").source;
  assert.match(html, /performance\.mark\("start"\)[\s\S]*<script [^>]*nonce="fixture"[^>]*>if\(location\.pathname/);
  for (const file of ["tiny.js", "large.js"]) {
    const scope = Buffer.from(file).toString("hex");
    const payloads = client.output.filter(item => item.facadeModuleId?.includes(`/locale/${scope}/`));
    assert.equal(payloads.length, 2);
    for (const payload of payloads) {
      assert.equal(html.includes("/shop/" + payload.fileName), file === "tiny.js");
    }
  }
});

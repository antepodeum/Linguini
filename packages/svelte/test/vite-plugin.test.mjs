import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { appendFile, mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import path from "node:path";
import test from "node:test";
import { pathToFileURL } from "node:url";

import {
  discoverLinguiniFiles,
  isLinguiniSource,
  linguini as viteLinguini,
  readProjectLayout
} from "@antepodeum/linguini-vite";
import { linguini, svelteAdapter } from "../dist/vite.js";

test("lazy imports track component expressions and scripts without treating text or types as imports", () => {
  const code = `<script lang="ts">
    type Page = typeof import("./Type.svelte");
    const example = 'import("./Text.svelte")';
    const page = () => import /* route */ ("./Page.svelte");
    const data = () => import("./data.js");
    const custom = () => import(path);
  </script>
  <!-- import("./Comment.svelte") -->
  🥐 {#await import("./Dialog.svelte") then component}{component}{/await}`;
  const imports = svelteAdapter.lazyImports(code, "App.svelte");
  assert.deepEqual(imports.map(item => code.slice(item.start, item.end)).sort(), [
    'import /* route */ ("./Page.svelte")',
    'import("./Dialog.svelte")'
  ]);
});

async function fixture({ bundler = false } = {}) {
  const root = await mkdtemp(path.join(tmpdir(), "linguini-vite-"));
  await mkdir(path.join(root, "src/schema/shop"), { recursive: true });
  await mkdir(path.join(root, "src/locale/shop"), { recursive: true });
  await writeFile(
    path.join(root, "linguini.toml"),
    [
      "# Standard TOML is parsed, not matched with regular expressions.",
      "[paths]",
      'schema = "src/schema"',
      'locale = "src/locale"',
      "",
      "[targets.ts]",
      'out = "build/custom-linguini"',
      ...(bundler ? ["[targets.ts.bundler]", 'sources = ["src"]', 'locale_loading = "eager"'] : []),
      ""
    ].join("\n")
  );
  await writeFile(path.join(root, "src/schema/shop/delivery.lgs"), "delivery()\n");
  await writeFile(path.join(root, "src/locale/shop/ru.lgl"), "delivery = OK\n");
  return root;
}

async function dynamicLocaleFixture({
  configLocaleLoading = "eager",
  manifestLocaleLoading = configLocaleLoading,
  initialLocale = "en",
  messageArity = 0,
  valueModules = false,
  sparseInitialLocale = false
} = {}) {
  const root = await mkdtemp(path.join(tmpdir(), "linguini-vite-locale-"));
  const generated = path.join(root, "build/custom-linguini");
  await mkdir(path.join(root, "src"), { recursive: true });
  await mkdir(path.join(generated, "bundler/messages/main/title"), { recursive: true });
  await writeFile(
    path.join(root, "linguini.toml"),
    [
      "[targets.ts]",
      'out = "build/custom-linguini"',
      "[targets.ts.bundler]",
      'sources = ["src"]',
      `locale_loading = "${configLocaleLoading}"`,
      ""
    ].join("\n")
  );
  await writeFile(
    path.join(generated, "svelte-locale.js"),
    [
      `let current = ${JSON.stringify(initialLocale)};`,
      "const loaders = new Set();",
      "export function getCurrentLocale() { return current; }",
      "export function setCurrentLocale(locale) { current = locale; }",
      "export function registerLocaleLoader(loader) {",
      "  loaders.add(loader);",
      "  let disposed = false;",
      "  return () => {",
      "    if (disposed) return;",
      "    disposed = true;",
      "    loaders.delete(loader);",
      "    globalThis.__linguiniDisposed = (globalThis.__linguiniDisposed ?? 0) + 1;",
      "  };",
      "}",
      "export async function prepareLocale(locale) {",
      "  await Promise.all([...loaders].map((loader) => loader(locale)));",
      "}"
    ].join("\n")
  );
  await writeFile(
    path.join(generated, "bundler/messages/main/title/en.js"),
    messageArity > 0
      ? 'export function message(value) { return `EN:${value}`; }\n'
      : 'export const message = "EN";\n'
  );
  await writeFile(
    path.join(generated, "bundler/messages/main/title/fr.js"),
    messageArity > 0
      ? 'export function message(value) { return `FR:${value}`; }\n'
      : 'export const message = "FR";\n'
  );
  const manifest = {
    version: 1,
    locale_loading: manifestLocaleLoading,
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
    messages: {
      "main.title": {
        arity: messageArity,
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
    message_runtimes: {
      en: { module: "locales/en/_runtime.js", source_ids: [] },
      fr: { module: "locales/fr/_runtime.js", source_ids: [] }
    },
    message_semantics: [],
    applications: {}
  };
  if (sparseInitialLocale && initialLocale !== "en") {
    delete manifest.messages["main.title"].locales[initialLocale];
  }
  for (const locale of ["en", "fr"]) {
    await mkdir(path.join(generated, `locales/${locale}`), { recursive: true });
    await writeFile(path.join(generated, `locales/${locale}/_runtime.js`), "export {};\n");
  }
  await mkdir(path.join(generated, "bundler"), { recursive: true });
  const manifestPath = path.join(generated, "bundler/manifest.json");
  await writeFile(manifestPath, JSON.stringify(manifest));
  return { root, generated, manifestPath, manifest };
}

async function materializeLocaleModules(plugin, data, locales = ["en", "fr"]) {
  const replacements = new Map();
  for (const locale of locales) {
    const publicId = `virtual:linguini/locale/${Buffer.from(locale, "utf8").toString("hex")}`;
    const resolvedId = await plugin.resolveId(publicId);
    const source = plugin.load.call(
      { environment: { config: { consumer: "client" } } },
      resolvedId
    );
    const file = path.join(data.root, `locale-${locale}.mjs`);
    await writeFile(file, source);
    replacements.set(publicId, file);
  }
  return replacements;
}

async function materializeLocaleRegistryModule(plugin, data) {
  const publicId = "virtual:linguini/locale-registry";
  const resolvedId = await plugin.resolveId(publicId);
  const source = plugin.load.call(
    { environment: { config: { consumer: "client" } } },
    resolvedId
  );
  const file = path.join(data.root, "locale-registry.mjs");
  await writeFile(file, source);
  return { publicId, file, source };
}

function byteSpan(source, needle) {
  const bytes = Buffer.from(source, "utf8");
  const start = bytes.indexOf(Buffer.from(needle, "utf8"));
  assert.notEqual(start, -1, `missing fixture needle ${needle}`);
  return [start, start + Buffer.byteLength(needle)];
}

async function bundlerFixture({ source, applicationName = "page.svelte" } = {}) {
  const root = await fixture({ bundler: true });
  const generated = path.join(root, "build/custom-linguini");
  const applicationKey = `src/app/${applicationName}`;
  const application = path.join(root, applicationKey);
  const code =
    source ??
    '<script>\r\nimport { l as tr, helper } from "../../build/custom-linguini/svelte.js";\r\nconst привет = tr.main.title;\r\n</script>\r\n';
  await mkdir(path.dirname(application), { recursive: true });
  await mkdir(path.join(generated, "bundler/messages/main/title"), { recursive: true });
  await writeFile(application, code);
  await writeFile(path.join(generated, "svelte.js"), "export const l = {};\n");
  await writeFile(
    path.join(generated, "svelte-locale.svelte.js"),
    'export function getCurrentLocale() { return "en"; }\n'
  );
  await writeFile(path.join(generated, "svelte-effects.svelte.js"), "globalThis.effects = true;\n");
  await writeFile(
    path.join(generated, "bundler/messages/main/title/en.js"),
    'export function message() { return "Title"; }\n'
  );
  const declarationText = code.includes("l as tr, helper")
    ? 'import { l as tr, helper } from "../../build/custom-linguini/svelte.js";'
    : 'import { l as tr } from "../../build/custom-linguini/svelte.js";';
  const declaration = byteSpan(code, declarationText);
  const item = byteSpan(code, "l as tr");
  const removal = code.includes("l as tr, ") ? byteSpan(code, "l as tr, ") : declaration;
  const reference = byteSpan(code, "tr.main.title");
  const manifest = {
    version: 1,
    locale_loading: "eager",
    base_locale: "en",
    configured_locales: ["en"],
    effective_locales: ["en"],
    sources: [
      { id: 1, path: "src/schema/shop/delivery.lgs" },
      { id: 2, path: "src/locale/shop/ru.lgl" }
    ],
    runtime_helpers: {
      svelte_locale: {
        import: "./svelte-locale.svelte.js",
        file: "svelte-locale.svelte.js"
      },
      svelte_effects: {
        import: "./svelte-effects.svelte.js",
        file: "svelte-effects.svelte.js"
      }
    },
    messages: {
      "main.title": {
        arity: 0,
        locales: {
          en: {
            module: "bundler/messages/main/title/en.js",
            source_ids: [1, 2]
          }
        }
      }
    },
    message_runtimes: {
      en: { module: "locales/en/_runtime.js", source_ids: [1, 2] }
    },
    message_semantics: [],
    applications: {
      [applicationKey]: {
        source_id: 2147483648,
        sha256: createHash("sha256").update(Buffer.from(code)).digest("hex"),
        byte_length: Buffer.byteLength(code),
        unresolved: [],
        analysis_dynamic_prefixes: [],
        dynamic_references: [],
        references: [
          {
            message: "main.title",
            start: reference[0],
            end: reference[1],
            kind: "value",
            local: "tr",
            provenance: {
              kind: "imported",
              module_specifier: "../../build/custom-linguini/svelte.js",
              symbol: "l"
            },
            arity: 0,
            binding_id: "binding"
          }
        ],
        imports: [
          {
            binding_id: "binding",
            module_specifier: "../../build/custom-linguini/svelte.js",
            imported: "l",
            local: "tr",
            declaration_start: declaration[0],
            declaration_end: declaration[1],
            item_start: item[0],
            item_end: item[1],
            removal_start: removal[0],
            removal_end: removal[1],
            module_specifier_start: declaration[0],
            module_specifier_end: declaration[1],
            imported_start: item[0],
            imported_end: item[0] + 1,
            local_start: item[1] - 2,
            local_end: item[1],
            analyzer_exact_uses_only: true,
            analyzer_tracked_uses_only: true,
            transformable: true
          }
        ]
      }
    }
  };
  await mkdir(path.join(generated, "bundler"), { recursive: true });
  await writeFile(path.join(generated, "bundler/manifest.json"), JSON.stringify(manifest));
  return { root, generated, application, applicationKey, code, manifest };
}

async function runtimeFixture() {
  const data = await bundlerFixture();
  data.manifest.locale_loading = "eager";
  data.manifest.sources[0].path = "src/schema/shop/delivery.lgs";
  data.manifest.sources[1].path = "src/locale/shop/ru.lgl";
  data.manifest.messages["main.title"].locales.en.source_ids = [1];
  data.manifest.message_runtimes = {
    en: { module: "locales/en/_runtime.js", source_ids: [2] }
  };
  data.runtimeModule = path.join(data.generated, "locales/en/_runtime.js");
  await mkdir(path.dirname(data.runtimeModule), { recursive: true });
  await writeFile(data.runtimeModule, "export {};\n");
  await writeFile(
    path.join(data.generated, "bundler/manifest.json"),
    JSON.stringify(data.manifest)
  );
  return data;
}

async function semanticFixture() {
  const data = await dynamicLocaleFixture({
    configLocaleLoading: "dynamic",
    manifestLocaleLoading: "dynamic"
  });
  data.manifest.message_semantics = [
    {
      locale: "en",
      kind: "variable",
      name: "title",
      module: "bundler/semantic/en/variable/title.js",
      source_ids: []
    },
    {
      locale: "fr",
      kind: "function",
      name: "formatTitle",
      module: "bundler/semantic/fr/function/format-title.js",
      source_ids: []
    }
  ];
  for (const descriptor of data.manifest.message_semantics) {
    await mkdir(path.dirname(path.join(data.generated, descriptor.module)), { recursive: true });
    await writeFile(path.join(data.generated, descriptor.module), "export {};\n");
  }
  await writeFile(data.manifestPath, JSON.stringify(data.manifest));
  return data;
}

async function semanticHmrFixture() {
  const data = await runtimeFixture();
  data.manifestPath = path.join(data.generated, "bundler/manifest.json");
  data.manifest.message_semantics = [
    {
      locale: "en",
      kind: "variable",
      name: "title",
      module: "bundler/semantic/en/variable/title.js",
      source_ids: [1]
    }
  ];
  data.semanticModule = path.join(
    data.generated,
    "bundler/semantic/en/variable/title.js"
  );
  await mkdir(path.dirname(data.semanticModule), { recursive: true });
  await writeFile(data.semanticModule, "export {};\n");
  await writeFile(data.manifestPath, JSON.stringify(data.manifest));
  return data;
}

async function dynamicBundlerFixture({ applicationName = "dynamic.ts" } = {}) {
  const body = [
    'import { l as tr } from "../../build/custom-linguini/svelte.js";',
    'import { messages as alt } from "../../build/custom-linguini/svelte.js";',
    'const __linguini_dispatch_0 = "user-owned";',
    "export const fixed = tr.main.title;",
    "export const value = tr.main[ /* keep */ ключ ];",
    "export const called = tr.main[action](2);",
    "export const root = tr[rootKey];",
    "export const again = tr.main[keyAgain];",
    "export const proto = tr.main[protoKey];",
    "export const altValue = alt.main[altKey];",
    ""
  ].join("\n");
  const code = applicationName.endsWith(".svelte")
    ? `<script>\n${body}</script>\n`
    : body;
  const data = await bundlerFixture({ source: code, applicationName });
  const declarationText =
    'import { l as tr } from "../../build/custom-linguini/svelte.js";';
  const declaration = byteSpan(code, declarationText);
  const item = byteSpan(code, "l as tr");
  const binding = data.manifest.applications[data.applicationKey].imports[0];
  Object.assign(binding, {
    declaration_start: declaration[0],
    declaration_end: declaration[1],
    item_start: item[0],
    item_end: item[1],
    removal_start: declaration[0],
    removal_end: declaration[1],
    module_specifier_start: declaration[0],
    module_specifier_end: declaration[1],
    imported_start: item[0],
    imported_end: item[0] + 1,
    local_start: item[1] - 2,
    local_end: item[1],
    analyzer_exact_uses_only: false,
    analyzer_tracked_uses_only: true,
    transformable: true
  });
  const application = data.manifest.applications[data.applicationKey];
  const altDeclarationText =
    'import { messages as alt } from "../../build/custom-linguini/svelte.js";';
  const altDeclaration = byteSpan(code, altDeclarationText);
  const altItem = byteSpan(code, "messages as alt");
  const altBinding = {
    ...binding,
    binding_id: "binding-alt",
    imported: "messages",
    local: "alt",
    declaration_start: altDeclaration[0],
    declaration_end: altDeclaration[1],
    item_start: altItem[0],
    item_end: altItem[1],
    removal_start: altDeclaration[0],
    removal_end: altDeclaration[1],
    module_specifier_start: altDeclaration[0],
    module_specifier_end: altDeclaration[1],
    imported_start: altItem[0],
    imported_end: altItem[0] + Buffer.byteLength("messages"),
    local_start: altItem[1] - Buffer.byteLength("alt"),
    local_end: altItem[1]
  };
  application.imports.push(altBinding);
  const staticSpan = byteSpan(code, "tr.main.title");
  application.references = [
    {
      message: "main.title",
      start: staticSpan[0],
      end: staticSpan[1],
      kind: "value",
      local: "tr",
      provenance: {
        kind: "imported",
        module_specifier: binding.module_specifier,
        symbol: "l"
      },
      arity: 0,
      binding_id: binding.binding_id
    }
  ];
  const dynamicReference = (
    needle,
    receiver,
    key,
    prefix,
    referenceKind,
    messages,
    local = "tr",
    importBinding = binding
  ) => {
    const span = byteSpan(code, needle);
    const receiverLength = Buffer.byteLength(receiver);
    const sourceBytes = Buffer.from(code, "utf8");
    const keyStart = sourceBytes.indexOf(Buffer.from(key), span[0] + receiverLength);
    assert.ok(keyStart >= 0 && keyStart < span[1]);
    return {
      kind: "computed",
      prefix,
      span: { start: span[0], end: span[1] },
      receiver_span: { start: span[0], end: span[0] + receiverLength },
      key_span: { start: keyStart, end: keyStart + Buffer.byteLength(key) },
      reference_kind: referenceKind,
      local,
      provenance: {
        kind: "imported",
        module_specifier: importBinding.module_specifier,
        symbol: importBinding.imported
      },
      binding_id: importBinding.binding_id,
      messages
    };
  };
  const mainMessages = [
    { message: "main.__proto__", key: "__proto__", arity: 0 },
    { message: "main.items", key: "items", arity: 1 },
    { message: "main.title", key: "title", arity: 0 }
  ];
  application.dynamic_references = [
    dynamicReference(
      "tr.main[ /* keep */ ключ ]",
      "tr.main",
      " /* keep */ ключ ",
      "main",
      "value",
      mainMessages
    ),
    dynamicReference(
      "tr.main[action]",
      "tr.main",
      "action",
      "main",
      "call",
      mainMessages
    ),
    dynamicReference(
      "tr[rootKey]",
      "tr",
      "rootKey",
      "",
      "value",
      [{ message: "notice", key: "notice", arity: 0 }]
    ),
    dynamicReference(
      "tr.main[keyAgain]",
      "tr.main",
      "keyAgain",
      "main",
      "value",
      mainMessages
    ),
    dynamicReference(
      "tr.main[protoKey]",
      "tr.main",
      "protoKey",
      "main",
      "value",
      mainMessages
    ),
    dynamicReference(
      "alt.main[altKey]",
      "alt.main",
      "altKey",
      "main",
      "value",
      mainMessages,
      "alt",
      altBinding
    )
  ];
  application.analysis_dynamic_prefixes = ["", "main"];
  application.sha256 = createHash("sha256").update(Buffer.from(code)).digest("hex");
  application.byte_length = Buffer.byteLength(code);
  data.manifest.messages["main.items"] = {
    arity: 1,
    locales: {
      en: {
        module: "bundler/messages/main/items/en.js",
        source_ids: [1, 2]
      }
    }
  };
  data.manifest.messages["main.__proto__"] = {
    arity: 0,
    locales: {
      en: {
        module: "bundler/messages/main/__proto__/en.js",
        source_ids: [1, 2]
      }
    }
  };
  data.manifest.messages.notice = {
    arity: 0,
    locales: {
      en: {
        module: "bundler/messages/notice/en.js",
        source_ids: [1, 2]
      }
    }
  };
  for (const [relative, contents] of [
    ["bundler/messages/main/__proto__/en.js", 'export function message() { return "Proto"; }\n'],
    ["bundler/messages/main/items/en.js", 'export function message(value) { return `Items:${value}`; }\n'],
    ["bundler/messages/notice/en.js", 'export function message() { return "Notice"; }\n']
  ]) {
    const file = path.join(data.generated, relative);
    await mkdir(path.dirname(file), { recursive: true });
    await writeFile(file, contents);
  }
  await writeFile(
    path.join(data.generated, "bundler/manifest.json"),
    JSON.stringify(data.manifest)
  );
  return data;
}

function resolvedMessageId(message) {
  return `\0virtual:linguini/message/${Buffer.from(message, "utf8").toString("hex")}`;
}

async function selectiveHmrFixture() {
  const data = await bundlerFixture();
  const files = {
    titleSchema: path.join(data.root, "src/schema/shop/delivery.lgs"),
    titleLocale: path.join(data.root, "src/locale/shop/ru.lgl"),
    itemsSchema: path.join(data.root, "src/schema/shop/items.lgs"),
    itemsLocale: path.join(data.root, "src/locale/shop/items.lgl"),
    sharedSchema: path.join(data.root, "src/schema/shop/shared.lgs"),
    unrelatedSchema: path.join(data.root, "src/schema/shop/unrelated.lgs")
  };
  await writeFile(files.itemsSchema, "items(count: Number)\n");
  await writeFile(files.itemsLocale, "items = Items\n");
  await writeFile(files.sharedSchema, "# shared dependency\n");
  await writeFile(files.unrelatedSchema, "unused\n");
  const itemsModule = path.join(data.generated, "bundler/messages/main/items/en.js");
  await mkdir(path.dirname(itemsModule), { recursive: true });
  await writeFile(itemsModule, 'export function message(count) { return String(count); }\n');
  data.manifest.sources = [
    { id: 1, path: "src/schema/shop/delivery.lgs" },
    { id: 2, path: "src/locale/shop/ru.lgl" },
    { id: 3, path: "src/schema/shop/items.lgs" },
    { id: 4, path: "src/locale/shop/items.lgl" },
    { id: 5, path: "src/schema/shop/shared.lgs" },
    { id: 6, path: "src/schema/shop/unrelated.lgs" }
  ];
  data.manifest.messages["main.title"].locales.en.source_ids = [1, 2, 5];
  data.manifest.messages["main.items"] = {
    arity: 1,
    locales: {
      en: {
        module: "bundler/messages/main/items/en.js",
        source_ids: [3, 4, 5]
      }
    }
  };
  await writeFile(
    path.join(data.generated, "bundler/manifest.json"),
    JSON.stringify(data.manifest)
  );
  return {
    ...data,
    files,
    titleModule: path.join(data.generated, "bundler/messages/main/title/en.js"),
    itemsModule,
    titleVirtual: resolvedMessageId("main.title"),
    itemsVirtual: resolvedMessageId("main.items"),
    manifestPath: path.join(data.generated, "bundler/manifest.json")
  };
}

function mockServer(modules = []) {
  const handlers = new Map();
  const added = [];
  const removed = [];
  const invalidated = [];
  const reloaded = [];
  const events = [];
  return {
    handlers,
    added,
    removed,
    invalidated,
    reloaded,
    events,
    server: {
      watcher: {
        add(files) {
          added.push(...(Array.isArray(files) ? files : [files]));
        },
        async unwatch(files) {
          removed.push(...(Array.isArray(files) ? files : [files]));
        },
        on(event, handler) {
          handlers.set(event, handler);
        }
      },
      moduleGraph: {
        idToModuleMap: new Map(modules.map((module, index) => [String(index), module])),
        invalidateModule(module) {
          invalidated.push(module.id);
        }
      },
      async reloadModule(module) {
        reloaded.push(module.id);
      },
      ws: {
        send(event) {
          events.push(event);
        }
      }
    }
  };
}

test("discovers configured schema and locale files", async (context) => {
  const root = await fixture();
  context.after(() => rm(root, { recursive: true, force: true }));

  const files = (await discoverLinguiniFiles(root)).map((file) => path.relative(root, file));

  assert.deepEqual(files.sort(), [
    "linguini.toml",
    "src/locale/shop/ru.lgl",
    "src/schema/shop/delivery.lgs"
  ]);
});

test("does not add a missing config to the watch set", async (context) => {
  const root = await mkdtemp(path.join(tmpdir(), "linguini-vite-"));
  context.after(() => rm(root, { recursive: true, force: true }));
  assert.deepEqual(await discoverLinguiniFiles(root), []);
});

test("ignores generated output and transaction trees without hiding the manifest", async (context) => {
  const root = await fixture();
  context.after(() => rm(root, { recursive: true, force: true }));

  const plugin = linguini();
  const config = await plugin.config({ root });
  assert.ok(Array.isArray(config.server.watch.ignored));
  assert.equal(config.server.watch.ignored.length, 1);
  const ignored = config.server.watch.ignored[0];
  assert.equal(typeof ignored, "function");

  const generated = path.join(root, "build/custom-linguini");
  const manifest = path.join(generated, "bundler/manifest.json");
  const transaction = path.join(
    root,
    "build/.linguini-transaction-123-456-0/new/bundler/messages/title.js"
  );
  const cases = [
    [path.join(root, "src/routes/page.svelte"), false, "outside generated output"],
    [generated, false, "generated root"],
    [path.join(generated, "bundler"), false, "manifest ancestor"],
    [manifest, false, "manifest"],
    [path.join(generated, "bundler/messages/main/title/en.js"), true, "physical module"],
    [transaction, true, "transaction staging path"]
  ];
  for (const [file, expected, label] of cases) {
    assert.equal(ignored(file), expected, label);
  }
});

test("defaults dynamic builds to top-level-await support and preserves explicit targets", async (context) => {
  for (const localeLoading of ["eager", "dynamic"]) {
    const { root } = await dynamicLocaleFixture({ configLocaleLoading: localeLoading });
    context.after(() => rm(root, { recursive: true, force: true }));
    for (const target of [undefined, "esnext", "modules", ["chrome100", "safari15"]]) {
      const build = target === undefined ? undefined : { target };
      for (const [stateful, createPlugin] of [[true, linguini], [false, viteLinguini]]) {
        const config = await createPlugin().config({ root, build });
        assert.deepEqual(
          config.build,
          stateful && localeLoading === "dynamic" && target === undefined
            ? { target: "es2022" }
            : undefined
        );
      }
      assert.deepEqual(build, target === undefined ? undefined : { target });
    }
  }
});

test("rejects configured paths outside the project", async (context) => {
  const root = await mkdtemp(path.join(tmpdir(), "linguini-vite-"));
  context.after(() => rm(root, { recursive: true, force: true }));
  await writeFile(path.join(root, "linguini.toml"), '[paths]\nschema = "../outside"\n');
  await assert.rejects(readProjectLayout(root), /must stay inside/);
});

test("validates finite dynamic bundler config with CLI parity", async (context) => {
  const root = await mkdtemp(path.join(tmpdir(), "linguini-vite-config-"));
  context.after(() => rm(root, { recursive: true, force: true }));
  const writeConfig = (dynamic) =>
    writeFile(
      path.join(root, "linguini.toml"),
      [
        "[targets.ts]",
        'out = "generated/linguini"',
        "[targets.ts.bundler]",
        'sources = ["src"]',
        "[targets.ts.bundler.dynamic]",
        dynamic,
        ""
      ].join("\n")
    );

  await writeConfig('mode = "bundle"\nallow = ["main.title", "main.items"]');
  await readProjectLayout(root);
  for (const [dynamic, pattern] of [
    ['mode = "bundle"\nallow = []', /allow must be non-empty/],
    ['mode = "error"\nallow = ["main.title"]', /requires mode = "bundle"/],
    ['mode = "unknown"', /mode must be "error" or "bundle"/],
    ['mode = "bundle"\nallow = ["main..title"]', /invalid path/],
    ['mode = "bundle"\nallow = ["main\/title"]', /invalid path/],
    [
      'mode = "bundle"\nallow = ["main.title", "MAIN.TITLE"]',
      /duplicate path/
    ],
    ['mode = "bundle"\nallow = ["main.title"]\nunknown = true', /is unknown/]
  ]) {
    await writeConfig(dynamic);
    await assert.rejects(readProjectLayout(root), pattern);
  }
});

test("locale-loading policy validates config parity and preserves eager/SSR boundaries", async (context) => {
  const dynamic = await dynamicLocaleFixture({
    configLocaleLoading: "dynamic",
    manifestLocaleLoading: "dynamic"
  });
  context.after(() => rm(dynamic.root, { recursive: true, force: true }));
  const dynamicPlugin = linguini({ root: dynamic.root, buildOnStart: false });
  await dynamicPlugin.configResolved({ root: dynamic.root });
  await dynamicPlugin.buildStart.call({ addWatchFile() {} });
  const virtualId = await dynamicPlugin.resolveId(
    "virtual:linguini/message/6d61696e2e7469746c65"
  );
  const dynamicClient = dynamicPlugin.load.call(
    { environment: { config: { consumer: "client" } } },
    virtualId
  );
  assert.match(dynamicClient, /getLocaleMessage/);
  assert.doesNotMatch(dynamicClient, /registerLocaleLoader|import\("virtual:linguini\/locale\//);
  assert.doesNotMatch(dynamicClient, /__linguini_base_locale|not prepared/);
  const dynamicRegistry = dynamicPlugin.load.call(
    { environment: { config: { consumer: "client" } } },
    await dynamicPlugin.resolveId("virtual:linguini/locale-registry")
  );
  assert.match(dynamicRegistry, /registerLocaleLoader/);
  assert.match(dynamicRegistry, /import\("virtual:linguini\/locale\/656e"\)/);
  assert.match(dynamicRegistry, /import\("virtual:linguini\/locale\/6672"\)/);
  assert.match(dynamicRegistry, /await registry\.ready;/);
  assert.doesNotMatch(dynamicRegistry, /import\.meta\.hot\.accept/);

  const dynamicSsr = dynamicPlugin.load.call(
    { environment: { config: { consumer: "server" } } },
    virtualId
  );
  assert.doesNotMatch(dynamicSsr, /registerLocaleLoader|import\(".*title\/fr\.js"\)/);
  const dynamicSsrOptions = dynamicPlugin.load.call({}, virtualId, { ssr: true });
  assert.doesNotMatch(dynamicSsrOptions, /registerLocaleLoader|import\(".*title\/fr\.js"\)/);

  const eager = await dynamicLocaleFixture({ configLocaleLoading: "eager" });
  context.after(() => rm(eager.root, { recursive: true, force: true }));
  const eagerPlugin = linguini({ root: eager.root, buildOnStart: false });
  await eagerPlugin.configResolved({ root: eager.root });
  await eagerPlugin.buildStart.call({ addWatchFile() {} });
  const eagerId = await eagerPlugin.resolveId(
    "virtual:linguini/message/6d61696e2e7469746c65"
  );
  assert.doesNotMatch(
    eagerPlugin.load.call({ environment: { config: { consumer: "client" } } }, eagerId),
    /getLocaleMessage|virtual:linguini\/locale-registry|import\(/
  );

  const configMismatch = await dynamicLocaleFixture({
    configLocaleLoading: "eager",
    manifestLocaleLoading: "dynamic"
  });
  context.after(() => rm(configMismatch.root, { recursive: true, force: true }));
  const mismatchPlugin = linguini({ root: configMismatch.root, buildOnStart: false });
  await mismatchPlugin.configResolved({ root: configMismatch.root });
  await assert.rejects(
    mismatchPlugin.buildStart.call({ addWatchFile() {} }),
    /does not match config targets\.ts\.bundler\.locale_loading/
  );

  const malformedConfig = await dynamicLocaleFixture({ configLocaleLoading: "lazy" });
  context.after(() => rm(malformedConfig.root, { recursive: true, force: true }));
  await assert.rejects(
    readProjectLayout(malformedConfig.root),
    /locale_loading.*must be "eager" or "dynamic"/
  );
});

test("dynamic wrappers support value messages and retain initial locale fallback", async (context) => {
  const data = await dynamicLocaleFixture({
    configLocaleLoading: "dynamic",
    manifestLocaleLoading: "dynamic",
    initialLocale: "fr",
    valueModules: true
  });
  context.after(() => rm(data.root, { recursive: true, force: true }));
  const plugin = linguini({ root: data.root, buildOnStart: false });
  await plugin.configResolved({ root: data.root });
  await plugin.buildStart.call({ addWatchFile() {} });
  const virtualId = await plugin.resolveId(
    "virtual:linguini/message/6d61696e2e7469746c65"
  );
  let source = plugin.load.call(
    { environment: { config: { consumer: "client" } } },
    virtualId
  );
  assert.match(source, /getLocaleMessage/);
  assert.match(source, /return getLocaleMessage\("main\.title"\);/);
  assert.doesNotMatch(source, /getCurrentLocale|\.\.\.args/);
  const registry = await materializeLocaleRegistryModule(plugin, data);
  const localeModules = await materializeLocaleModules(plugin, data);
  let registrySource = registry.source;
  for (const [publicId, file] of localeModules) {
    registrySource = registrySource.replaceAll(JSON.stringify(publicId), JSON.stringify(file));
  }
  await writeFile(registry.file, registrySource);
  source = source.replaceAll(JSON.stringify(registry.publicId), JSON.stringify(registry.file));
  const moduleFile = path.join(data.root, "value-message.mjs");
  await writeFile(moduleFile, source);
  const runtime = await import(`${pathToFileURL(moduleFile).href}?value-test`);
  const helper = await import(pathToFileURL(path.join(data.generated, "svelte-locale.js")).href);
  assert.equal(runtime.message(), "FR");
  helper.setCurrentLocale("en");
  assert.equal(runtime.message(), "FR");
  await helper.prepareLocale("en");
  assert.equal(runtime.message(), "EN");
  helper.setCurrentLocale("de");
  assert.equal(runtime.message(), "FR");
});

test("shared locale registry uses fallback compiled into the selected locale payload", async (context) => {
  const data = await dynamicLocaleFixture({
    configLocaleLoading: "dynamic",
    manifestLocaleLoading: "dynamic",
    initialLocale: "fr",
    sparseInitialLocale: true,
    valueModules: true
  });
  context.after(() => rm(data.root, { recursive: true, force: true }));
  const plugin = linguini({ root: data.root, buildOnStart: false });
  await plugin.configResolved({ root: data.root });
  await plugin.buildStart.call({ addWatchFile() {} });
  const virtualId = await plugin.resolveId(
    "virtual:linguini/message/6d61696e2e7469746c65"
  );
  const source = plugin.load.call(
    { environment: { config: { consumer: "client" } } },
    virtualId
  );
  const registry = await materializeLocaleRegistryModule(plugin, data);
  const localeModules = await materializeLocaleModules(plugin, data);
  const registrySource = [...localeModules].reduce(
    (current, [publicId, file]) => current.replaceAll(JSON.stringify(publicId), JSON.stringify(file)),
    registry.source
  );
  await writeFile(registry.file, registrySource);
  const english = localeModules.get("virtual:linguini/locale/656e");
  const englishSource = await readFile(english, "utf8");
  await rm(english); // Initial French fallback must not fetch the English payload.

  const localizedSource = source.replaceAll(
    JSON.stringify(registry.publicId),
    JSON.stringify(registry.file)
  );
  const moduleFile = path.join(data.root, "sparse-message.mjs");
  await writeFile(moduleFile, localizedSource);
  const runtime = await import(`${pathToFileURL(moduleFile).href}?sparse-test`);
  const helper = await import(pathToFileURL(path.join(data.generated, "svelte-locale.js")).href);
  assert.equal(runtime.message(), "EN");
  helper.setCurrentLocale("fr");
  await helper.prepareLocale("fr");
  assert.equal(runtime.message(), "EN");
  await writeFile(english, englishSource);
  await helper.prepareLocale("en");
  helper.setCurrentLocale("en");
  assert.equal(runtime.message(), "EN");
});

test("dynamic wrappers call parameterized message exports", async (context) => {
  const data = await dynamicLocaleFixture({
    configLocaleLoading: "dynamic",
    manifestLocaleLoading: "dynamic",
    messageArity: 1
  });
  context.after(() => rm(data.root, { recursive: true, force: true }));
  const plugin = linguini({ root: data.root, buildOnStart: false });
  await plugin.configResolved({ root: data.root });
  await plugin.buildStart.call({ addWatchFile() {} });
  const virtualId = await plugin.resolveId(
    "virtual:linguini/message/6d61696e2e7469746c65"
  );
  const source = plugin.load.call(
    { environment: { config: { consumer: "client" } } },
    virtualId
  );
  const registry = await materializeLocaleRegistryModule(plugin, data);
  const localeModules = await materializeLocaleModules(plugin, data);
  const registrySource = [...localeModules].reduce(
    (current, [publicId, file]) => current.replaceAll(JSON.stringify(publicId), JSON.stringify(file)),
    registry.source
  );
  await writeFile(registry.file, registrySource);
  const localizedSource = source.replaceAll(
    JSON.stringify(registry.publicId),
    JSON.stringify(registry.file)
  );
  const moduleFile = path.join(data.root, "parameterized-message.mjs");
  await writeFile(moduleFile, localizedSource);
  const runtime = await import(`${pathToFileURL(moduleFile).href}?arity-test`);
  assert.equal(runtime.message("value"), "EN:value");
});

test("dynamic virtual modules switch locales, retry failures, and dispose on HMR", async (context) => {
  const data = await dynamicLocaleFixture({
    configLocaleLoading: "dynamic",
    manifestLocaleLoading: "dynamic"
  });
  context.after(() => rm(data.root, { recursive: true, force: true }));
  const plugin = linguini({ root: data.root, buildOnStart: false });
  await plugin.configResolved({ root: data.root });
  await plugin.buildStart.call({ addWatchFile() {} });
  const virtualId = await plugin.resolveId(
    "virtual:linguini/message/6d61696e2e7469746c65"
  );
  const helperFile = path.join(data.generated, "svelte-locale.js");
  const frLocaleId = "virtual:linguini/locale/6672";
  let source = plugin.load.call(
    { environment: { config: { consumer: "client" } } },
    virtualId
  );
  const registry = await materializeLocaleRegistryModule(plugin, data);
  const localeModules = await materializeLocaleModules(plugin, data);
  let registrySource = registry.source;
  for (const [publicId, file] of localeModules) {
    registrySource = registrySource.replaceAll(JSON.stringify(publicId), JSON.stringify(file));
  }
  const frImport = `() => import(${JSON.stringify(localeModules.get(frLocaleId))})`;
  assert.ok(registrySource.includes(frImport));
  registrySource = registrySource.replace(
    frImport,
    '() => { if (globalThis.__linguiniFrAttempts++ === 0) throw new Error("transient locale failure"); return Promise.resolve({ messages: { "main.title": "FR" } }); }'
  );
  registrySource = registrySource.replace(
    "if (import.meta.hot) {",
    "if (globalThis.__linguiniHot) {"
  );
  registrySource = registrySource.replaceAll("import.meta.hot", "globalThis.__linguiniHot");
  await writeFile(registry.file, registrySource);
  source = source.replaceAll(JSON.stringify(registry.publicId), JSON.stringify(registry.file));
  const moduleFile = path.join(data.root, "dynamic-message.mjs");
  await writeFile(moduleFile, source);
  globalThis.__linguiniFrAttempts = 0;
  globalThis.__linguiniDisposed = 0;
  const hotDisposers = [];
  globalThis.__linguiniHot = {
    dispose(callback) {
      hotDisposers.push(callback);
    }
  };
  const runtime = await import(`${pathToFileURL(moduleFile).href}?runtime-test`);
  const helper = await import(pathToFileURL(helperFile).href);
  assert.equal(runtime.message(), "EN");
  helper.setCurrentLocale("fr");
  await assert.rejects(helper.prepareLocale("fr"), /transient locale failure/);
  assert.equal(runtime.message(), "EN");
  await helper.prepareLocale("fr");
  assert.equal(runtime.message(), "FR");
  assert.equal(hotDisposers.length, 1);
  hotDisposers[0]();
  hotDisposers[0]();
  assert.equal(globalThis.__linguiniDisposed, 1);
  delete globalThis.__linguiniHot;
  delete globalThis.__linguiniFrAttempts;
  delete globalThis.__linguiniDisposed;
});

test("recognizes only configured Linguini source roots", async (context) => {
  const root = await fixture();
  context.after(() => rm(root, { recursive: true, force: true }));
  const layout = await readProjectLayout(root);

  assert.equal(isLinguiniSource(layout.configPath, root, undefined, layout), true);
  assert.equal(
    isLinguiniSource(path.join(root, "src/schema/shop.lgs"), root, undefined, layout),
    true
  );
  assert.equal(
    isLinguiniSource(path.join(root, "unrelated/shop.lgs"), root, undefined, layout),
    false
  );
  assert.equal(isLinguiniSource(path.join(root, "src/app.ts"), root, undefined, layout), false);
});

test("hot update rebuilds and invalidates only configured output", async (context) => {
  const root = await fixture();
  context.after(() => rm(root, { recursive: true, force: true }));
  const changedFile = path.join(root, "src/schema/shop/delivery.lgs");
  const generated = path.join(root, "build/custom-linguini/index.js");
  const unrelatedGeneratedSubstring = path.join(root, "other/generated/linguini/user.js");
  const builds = [];
  const harness = mockServer([
    { id: generated },
    { id: unrelatedGeneratedSubstring },
    { id: path.join(root, "src/app.js") }
  ]);
  const plugin = linguini({
    root,
    buildOnStart: false,
    debounceMs: 0,
    build: (buildContext) => builds.push(buildContext)
  });

  await plugin.configResolved({ root });
  const result = await plugin.handleHotUpdate({
    file: changedFile,
    server: harness.server,
    timestamp: 42
  });

  assert.deepEqual(result, []);
  assert.equal(builds.length, 1);
  assert.equal(builds[0].reason, "hot-update");
  assert.deepEqual(harness.invalidated, [generated]);
  assert.equal(harness.events[0].event, "linguini:update");
});

test("change during a build schedules a dirty follow-up", async (context) => {
  const root = await fixture();
  context.after(() => rm(root, { recursive: true, force: true }));
  const firstFile = path.join(root, "src/schema/shop/delivery.lgs");
  const secondFile = path.join(root, "src/locale/shop/ru.lgl");
  let releaseFirst;
  let notifyStarted;
  const started = new Promise((resolve) => {
    notifyStarted = resolve;
  });
  const firstPending = new Promise((resolve) => {
    releaseFirst = resolve;
  });
  let builds = 0;
  const harness = mockServer();
  const plugin = linguini({
    root,
    buildOnStart: false,
    debounceMs: 0,
    async build() {
      builds += 1;
      if (builds === 1) {
        notifyStarted();
        await firstPending;
      }
    }
  });

  await plugin.configResolved({ root });
  const first = plugin.handleHotUpdate({
    file: firstFile,
    server: harness.server,
    timestamp: 1
  });
  await started;
  const second = plugin.handleHotUpdate({
    file: secondFile,
    server: harness.server,
    timestamp: 2
  });
  releaseFirst();
  await Promise.all([first, second]);

  assert.equal(builds, 2);
});

test("build errors become Vite overlay errors", async (context) => {
  const root = await fixture();
  context.after(() => rm(root, { recursive: true, force: true }));
  const harness = mockServer();
  const plugin = linguini({
    root,
    buildOnStart: false,
    debounceMs: 0,
    build() {
      throw new Error("schema build failed");
    }
  });

  await plugin.configResolved({ root });
  const result = await plugin.handleHotUpdate({
    file: path.join(root, "src/schema/shop/delivery.lgs"),
    server: harness.server,
    timestamp: 1
  });

  assert.deepEqual(result, []);
  assert.equal(harness.events.at(-1).type, "error");
  assert.match(harness.events.at(-1).err.message, /schema build failed/);
});

test("unlink rebuilds, accepts a restored file and drops watches on a config move", async (context) => {
  const root = await fixture();
  context.after(() => rm(root, { recursive: true, force: true }));
  const removedFile = path.join(root, "src/locale/shop/ru.lgl");
  const harness = mockServer();
  let builds = 0;
  const plugin = linguini({
    root,
    buildOnStart: false,
    debounceMs: 0,
    build() {
      builds += 1;
    }
  });

  await plugin.configResolved({ root });
  await plugin.configureServer(harness.server);
  await rm(removedFile);
  await harness.handlers.get("unlink")(removedFile);

  assert.equal(builds, 1);
  assert.ok(!harness.removed.includes(removedFile));
  await writeFile(removedFile, "title = Restored\n");
  await harness.handlers.get("add")(removedFile);
  assert.equal(builds, 2);
  assert.equal(harness.added.filter((file) => file === removedFile).length, 2);

  const config = path.join(root, "linguini.toml");
  await writeFile(config, '[paths]\nlocale = "new-locale"\n');
  await plugin.handleHotUpdate({ file: config, server: harness.server, timestamp: 3 });
  assert.equal(builds, 3);
  assert.ok(harness.removed.includes(removedFile));
  await harness.handlers.get("unlink")(removedFile);
  assert.equal(builds, 3);
});

test("transforms Unicode Svelte source and loads exact virtual module", async (context) => {
  const fixtureData = await bundlerFixture();
  context.after(() => rm(fixtureData.root, { recursive: true, force: true }));
  const plugin = linguini({ root: fixtureData.root, buildOnStart: false });
  await plugin.configResolved({ root: fixtureData.root });
  const watched = [];
  await plugin.buildStart.call({ addWatchFile: (file) => watched.push(file) });

  const result = await plugin.transform.call(
    {
      async resolve() {
        return { id: path.join(fixtureData.generated, "svelte.js") };
      }
    },
    fixtureData.code,
    fixtureData.application
  );

  assert.match(result.code, /import \{ message as __linguini_message_0 \} from "virtual:linguini\/message\/[0-9a-f]+\/6d61696e2e7469746c65"/);
  assert.match(result.code, /import \{ helper \}/);
  assert.doesNotMatch(result.code, /l as tr/);
  assert.match(result.code, /const привет = __linguini_message_0\(\)/);
  assert.equal(result.map.sourcesContent[0], fixtureData.code);
  assert.ok(watched.includes(fixtureData.application));

  const publicId = "virtual:linguini/message/6d61696e2e7469746c65";
  const resolved = await plugin.resolveId(publicId);
  assert.equal(resolved, `\0${publicId}`);
  const virtual = plugin.load(resolved);
  const index = plugin.load(await plugin.resolveId("virtual:linguini/locale-index"));
  assert.match(index, /indices\[getCurrentLocale\(\)\]/);
  assert.match(virtual, /from "virtual:linguini\/locale-index"/);
  assert.match(virtual, /svelte-effects\.svelte\.js/);
  assert.match(virtual, /bundler\/messages\/main\/title\/en\.js/);
  assert.doesNotMatch(virtual, /(?:^|\/)index(?:\.|["'])|\/svelte\.js["']/m);
  assert.match(virtual, /__linguini_messages\[getLocaleIndex\(\)\]/);
  assert.doesNotMatch(virtual, /\.\.\.args/);
});

test("eager values and functions share locale order and fall back without changing the selected locale", async context => {
  for (const arity of [0, 1]) {
    const data = await dynamicLocaleFixture({ messageArity: arity });
    context.after(() => rm(data.root, { recursive: true, force: true }));
    data.manifest.effective_locales = ["fr", "en"];
    const { en } = data.manifest.messages["main.title"].locales;
    data.manifest.messages["main.fallback"] = { arity, locales: { en } };
    await writeFile(data.manifestPath, JSON.stringify(data.manifest));
    const plugin = linguini({ root: data.root, buildOnStart: false });
    await plugin.configResolved({ root: data.root });
    await plugin.buildStart.call({ addWatchFile() {} });
    const index = "virtual:linguini/locale-index";
    const indexFile = path.join(data.root, "locale-index.mjs");
    await writeFile(indexFile, plugin.load(await plugin.resolveId(index)));
    const load = async key => {
      const id = "virtual:linguini/message/" + Buffer.from("main." + key).toString("hex");
      const source = plugin.load(await plugin.resolveId(id));
      const file = path.join(data.root, key + ".mjs");
      await writeFile(file, source.replace(JSON.stringify(index), JSON.stringify(indexFile)));
      return (await import(pathToFileURL(file).href)).message;
    };
    const title = await load("title");
    const fallback = await load("fallback");
    const helper = await import(pathToFileURL(path.join(data.generated, "svelte-locale.js")).href);
    for (const locale of ["en", "fr", "constructor", "fr"]) {
      helper.setCurrentLocale(locale);
      const suffix = arity ? ":Ada" : "";
      assert.equal(title("Ada"), (locale === "fr" ? "FR" : "EN") + suffix);
      assert.equal(fallback("Ada"), "EN" + suffix);
      assert.equal(helper.getCurrentLocale(), locale);
    }
  }
});

test("transform link mode rewrites safe static Svelte anchors only", async (context) => {
  const source = [
    '<script>import { l as tr } from "../../build/custom-linguini/svelte.js"; const title = tr.main.title;</script>',
    '<a href="/account">Account</a>',
    '<a href="/download" download>Download</a>',
    '<a href="/ignored" data-linguini-ignore>Ignored</a>',
    '<a href={dynamic}>Dynamic</a>',
    '<!-- <a href="/comment">Comment</a> -->',
    ""
  ].join("\n");
  const fixtureData = await bundlerFixture({ source });
  context.after(() => rm(fixtureData.root, { recursive: true, force: true }));
  const plugin = linguini({ root: fixtureData.root, buildOnStart: false, linkModule:"build/custom-linguini/web/link-transform.js" });
  await plugin.configResolved({ root: fixtureData.root });
  await plugin.buildStart.call({ addWatchFile() {} });
  const result = await plugin.transform.call(
    {
      async resolve() {
        return { id: path.join(fixtureData.generated, "svelte.js") };
      }
    },
    source,
    fixtureData.application
  );

  assert.match(result.code, /import \{ localizeTransformedHref as __linguini_localize_href_0 \}/);
  assert.match(result.code, /href=\{__linguini_localize_href_0\("\/account"\)\}/);
  assert.match(result.code, /href="\/download" download/);
  assert.match(result.code, /href="\/ignored" data-linguini-ignore/);
  assert.match(result.code, /href=\{dynamic\}/);
  assert.match(result.code, /<!-- <a href="\/comment">/);
});

test("rejects stale bytes and skips unsafe bindings", async (context) => {
  const fixtureData = await bundlerFixture();
  context.after(() => rm(fixtureData.root, { recursive: true, force: true }));
  const plugin = linguini({ root: fixtureData.root, buildOnStart: false });
  await plugin.configResolved({ root: fixtureData.root });
  await plugin.buildStart.call({ addWatchFile() {} });
  await assert.rejects(
    plugin.transform.call(
      { resolve: async () => ({ id: path.join(fixtureData.generated, "svelte.js") }) },
      fixtureData.code.replace("привет", "hello"),
      fixtureData.application
    ),
    /manifest is stale/
  );
  const unchanged = await plugin.transform.call(
    { resolve: async () => ({ id: path.join(fixtureData.root, "wrong.ts") }) },
    fixtureData.code,
    fixtureData.application
  );
  assert.equal(unchanged, undefined);
  const generatedEntry = path.join(fixtureData.generated, "svelte.js");
  for (const suffix of ["?raw", "?url", "#fragment", "?raw#fragment"]) {
    assert.equal(
      await plugin.transform.call(
        { resolve: async () => ({ id: `${generatedEntry}${suffix}` }) },
        fixtureData.code,
        fixtureData.application
      ),
      undefined
    );
    assert.equal(
      await plugin.transform.call(
        { resolve: async () => ({ id: `${pathToFileURL(generatedEntry).href}${suffix}` }) },
        fixtureData.code,
        fixtureData.application
      ),
      undefined
    );
  }
  assert.ok(
    await plugin.transform.call(
      { resolve: async () => ({ id: pathToFileURL(generatedEntry).href }) },
      fixtureData.code,
      fixtureData.application
    )
  );
  assert.equal(
    await plugin.transform.call(
      { resolve: async () => ({ id: path.join(fixtureData.generated, "svelte.js") }) },
      fixtureData.code,
      `${fixtureData.application}?svelte&type=script`
    ),
    undefined
  );
  const queried = await bundlerFixture({ applicationName: "page.ts" });
  context.after(() => rm(queried.root, { recursive: true, force: true }));
  const queriedPlugin = linguini({ root: queried.root, buildOnStart: false });
  await queriedPlugin.configResolved({ root: queried.root });
  await queriedPlugin.buildStart.call({ addWatchFile() {} });
  assert.ok(
    await queriedPlugin.transform.call(
      { resolve: async () => ({ id: path.join(queried.generated, "svelte.js") }) },
      queried.code,
      queried.application
    )
  );
  for (const suffix of ["?raw", "?url", "?worker", "#fragment", "?raw#fragment"]) {
    assert.equal(
      await queriedPlugin.transform.call(
        { resolve: async () => ({ id: path.join(queried.generated, "svelte.js") }) },
        "transformed payload that must not be hashed",
        `${queried.application}${suffix}`
      ),
      undefined
    );
  }
  for (const unsupported of ["page.vue", "page.astro", "page.css", "page.svelte?raw"]) {
    assert.equal(
      await plugin.transform.call(
        { resolve: async () => ({ id: path.join(fixtureData.generated, "svelte.js") }) },
        fixtureData.code,
        path.join(path.dirname(fixtureData.application), unsupported)
      ),
      undefined
    );
  }
});

test("unresolved generated imports fail without rejecting unrelated namespace imports", async context => {
  const data = await bundlerFixture({applicationName:'unresolved.ts'});
  context.after(() => rm(data.root,{recursive:true,force:true}));
  const application = data.manifest.applications[data.applicationKey];
  application.imports[0].transformable = false;
  application.references = [];
  application.unresolved = [{message:'main.missing',reason:'non_exact_message_path',binding_id:'binding'}];
  await writeFile(path.join(data.generated,'bundler/manifest.json'),JSON.stringify(data.manifest));
  const plugin = linguini({root:data.root,buildOnStart:false});
  await plugin.configResolved({root:data.root});
  await plugin.buildStart.call({addWatchFile(){}});
  await assert.rejects(plugin.transform.call(
    {resolve:async()=>({id:path.join(data.generated,'svelte.js')})},data.code,data.application
  ),/cannot bundle unresolved uses of tr/);
  assert.equal(await plugin.transform.call(
    {resolve:async()=>({id:path.join(data.root,'unrelated.js')})},data.code,data.application
  ),undefined);
});

test("transforms static and dynamic refs with finite frozen dispatches", async (context) => {
  const data = await dynamicBundlerFixture();
  context.after(() => rm(data.root, { recursive: true, force: true }));
  const plugin = linguini({ root: data.root, buildOnStart: false });
  await plugin.configResolved({ root: data.root });
  await plugin.buildStart.call({ addWatchFile() {} });
  const result = await plugin.transform.call(
    { resolve: async () => ({ id: path.join(data.generated, "svelte.js") }) },
    data.code,
    data.application
  );

  const scope = Buffer.from(data.applicationKey, "utf8").toString("hex");
  const encoded = (message) =>
    `virtual:linguini/message/${scope}/${Buffer.from(message, "utf8").toString("hex")}`;
  for (const message of ["main.__proto__", "main.items", "main.title", "notice"]) {
    assert.equal(result.code.split(encoded(message)).length - 1, 1);
  }
  assert.doesNotMatch(result.code, /from "\.\.\/\.\.\/build\/custom-linguini\/svelte\.js"/);
  const titleImport = result.code.match(
    new RegExp(`message as (__linguini_message_\\d+) \\} from "${encoded("main.title")}"`)
  );
  const itemsImport = result.code.match(
    new RegExp(`message as (__linguini_message_\\d+) \\} from "${encoded("main.items")}"`)
  );
  assert.ok(titleImport && itemsImport);
  assert.match(result.code, new RegExp(`fixed = ${titleImport[1]}\\(\\)`));
  const mainDispatch = result.code.match(
    /value = (__linguini_dispatch_\d+)\[ \/\* keep \*\/ ключ \]/
  );
  assert.ok(mainDispatch);
  assert.match(result.code, new RegExp(`called = ${mainDispatch[1]}\\[action\\]\\(2\\)`));
  assert.match(result.code, new RegExp(`again = ${mainDispatch[1]}\\[keyAgain\\]`));
  const rootDispatch = result.code.match(/root = (__linguini_dispatch_\d+)\[rootKey\]/);
  assert.ok(rootDispatch);
  assert.notEqual(rootDispatch[1], mainDispatch[1]);
  const altDispatch = result.code.match(
    /altValue = (__linguini_dispatch_\d+)\[altKey\]/
  );
  assert.ok(altDispatch);
  assert.notEqual(altDispatch[1], mainDispatch[1]);
  assert.notEqual(mainDispatch[1], "__linguini_dispatch_0");
  assert.match(result.code, /Object\.freeze\(Object\.defineProperties\(Object\.create\(null\)/);
  assert.match(
    result.code,
    new RegExp(`\\["title"\\]: \\{ enumerable: true, get: \\(\\) => ${titleImport[1]}\\(\\) \\}`)
  );
  assert.match(
    result.code,
    new RegExp(`\\["items"\\]: \\{ enumerable: true, value: ${itemsImport[1]} \\}`)
  );
  assert.equal(result.map.sourcesContent[0], data.code);

  let runtime = result.code.replace(
    /import \{ message as ([A-Za-z0-9_$]+) \} from "virtual:linguini\/message\/[0-9a-f]+\/([0-9a-f]+)";\n/g,
    (_match, alias, encodedMessage) => {
      const message = Buffer.from(encodedMessage, "hex").toString("utf8");
      if (message === "main.items") {
        return `const ${alias} = (value) => \`Items:\${value}\`;\n`;
      }
      if (message === "main.title") {
        return `const ${alias} = () => ++titleReads;\n`;
      }
      if (message === "main.__proto__") {
        return `const ${alias} = () => "Proto";\n`;
      }
      return `const ${alias} = () => "Notice";\n`;
    }
  );
  runtime = runtime.replaceAll("export const", "const");
  const execute = new Function(
    "ключ",
    "action",
    "rootKey",
    "keyAgain",
    "protoKey",
    "altKey",
    `let titleReads = 0;\n${runtime}\nreturn { fixed, value, called, root, again, proto, altValue, titleReads };`
  );
  const values = execute("missing", "items", "missing", "title", "__proto__", "items");
  assert.equal(values.value, undefined);
  assert.equal(values.root, undefined);
  assert.equal(values.called, "Items:2");
  assert.equal(values.fixed, 1);
  assert.equal(values.again, 2);
  assert.equal(values.proto, "Proto");
  assert.equal(values.titleReads, 2);
  assert.equal(values.altValue(3), "Items:3");
});

test("uses only explicit dynamic references and rejects resolver mismatch", async (context) => {
  const staticOnly = await bundlerFixture({ applicationName: "static.ts" });
  context.after(() => rm(staticOnly.root, { recursive: true, force: true }));
  staticOnly.manifest.applications[staticOnly.applicationKey].analysis_dynamic_prefixes = ["main"];
  await writeFile(
    path.join(staticOnly.generated, "bundler/manifest.json"),
    JSON.stringify(staticOnly.manifest)
  );
  const staticPlugin = linguini({ root: staticOnly.root, buildOnStart: false });
  await staticPlugin.configResolved({ root: staticOnly.root });
  await staticPlugin.buildStart.call({ addWatchFile() {} });
  const staticResult = await staticPlugin.transform.call(
    { resolve: async () => ({ id: path.join(staticOnly.generated, "svelte.js") }) },
    staticOnly.code,
    staticOnly.application
  );
  assert.doesNotMatch(staticResult.code, /__linguini_dispatch_/);
  assert.match(staticResult.code, /__linguini_message_0\(\)/);

  const dynamic = await dynamicBundlerFixture({ applicationName: "resolver.ts" });
  context.after(() => rm(dynamic.root, { recursive: true, force: true }));
  const dynamicPlugin = linguini({ root: dynamic.root, buildOnStart: false });
  await dynamicPlugin.configResolved({ root: dynamic.root });
  await dynamicPlugin.buildStart.call({ addWatchFile() {} });
  await assert.rejects(
    dynamicPlugin.transform.call(
      { resolve: async () => ({ id: path.join(dynamic.generated, "svelte.js") }) },
      dynamic.code.replace("user-owned", "changed"),
      dynamic.application
    ),
    /manifest is stale/
  );
  await assert.rejects(
    dynamicPlugin.transform.call(
      { resolve: async () => null },
      dynamic.code,
      dynamic.application
    ),
    /must resolve to generated svelte\.js/
  );
  await assert.rejects(
    dynamicPlugin.transform.call(
      {
        resolve: async () => {
          throw new Error("resolver failed");
        }
      },
      dynamic.code,
      dynamic.application
    ),
    /could not resolve/
  );
  await assert.rejects(
    dynamicPlugin.transform.call(
      { resolve: async () => ({ id: path.join(dynamic.generated, "index.js") }) },
      dynamic.code,
      dynamic.application
    ),
    /must resolve to generated svelte\.js/
  );
});

test("keeps deduped dynamic helpers inside Svelte script scope", async (context) => {
  const data = await dynamicBundlerFixture({ applicationName: "dynamic.svelte" });
  context.after(() => rm(data.root, { recursive: true, force: true }));
  const plugin = linguini({ root: data.root, buildOnStart: false });
  await plugin.configResolved({ root: data.root });
  await plugin.buildStart.call({ addWatchFile() {} });
  const result = await plugin.transform.call(
    { resolve: async () => ({ id: path.join(data.generated, "svelte.js") }) },
    data.code,
    data.application
  );
  const [beforeClose, afterClose] = result.code.split("</script>");
  assert.match(beforeClose, /^<script>import \{ message as __linguini_message_/);
  assert.match(beforeClose, /Object\.create\(null\)/);
  assert.doesNotMatch(afterClose, /virtual:linguini|__linguini_dispatch_/);
  const scope = Buffer.from(data.applicationKey).toString("hex");
  const titleId = `virtual:linguini/message/${scope}/${Buffer.from("main.title").toString("hex")}`;
  assert.equal(beforeClose.split(titleId).length - 1, 1);
});

test("async components await their own locale before reading messages", async (context) => {
  const data = await dynamicBundlerFixture({ applicationName: "optional.svelte" });
  context.after(() => rm(data.root, { recursive: true, force: true }));
  data.manifest.locale_loading = "dynamic";
  await writeFile(path.join(data.root, "linguini.toml"),
    '[targets.ts]\nout = "build/custom-linguini"\n[targets.ts.bundler]\nsources = ["src"]\nlocale_loading = "dynamic"\n');
  await writeFile(path.join(data.generated, "bundler/manifest.json"), JSON.stringify(data.manifest));
  assert.throws(() => linguini({ deferLocaleUntilMount: "false" }), /boolean/);
  assert.throws(() => linguini({ deferLocaleUntilMount: true, preloadLocale: "path" }), /preload/);
  const plugin = linguini({ root: data.root, buildOnStart: false, deferLocaleUntilMount: true });
  await plugin.configResolved({ root: data.root });
  await plugin.buildStart.call({ addWatchFile() {} });
  const transform = ssr => plugin.transform.call(
    { resolve: async () => ({ id: path.join(data.generated, "svelte.js") }) },
    data.code, data.application, { ssr },
  );
  const { code } = await transform(false);
  const wait = code.indexOf("await __linguini_prepare_locale_");
  const cleanup = code.search(/__linguini_on_destroy_\d+\(/);
  assert.ok(cleanup >= 0 && wait > cleanup && wait < code.indexOf("export const fixed"), code);
  assert.equal(code.match(/await __linguini_prepare_locale_/g).length, 1);
  assert.match(code, /const \[__linguini_message_.*\] = await __linguini_prepare_locale_\d+\(\[/);
  const scope = Buffer.from(data.applicationKey).toString("hex");
  const registry = plugin.load.call({}, await plugin.resolveId("virtual:linguini/locale-registry/" + scope));
  assert.doesNotMatch(registry, /await registry.ready/);
  assert.match(registry, /export const prepareLocale/);
  assert.doesNotMatch((await transform(true)).code, /await __linguini_prepare_locale_/);
});

test("strictly validates dynamic manifest contracts", async (context) => {
  const data = await dynamicBundlerFixture({ applicationName: "malformed.ts" });
  context.after(() => rm(data.root, { recursive: true, force: true }));
  const original = structuredClone(data.manifest);
  const manifestPath = path.join(data.generated, "bundler/manifest.json");
  const reject = async (mutate, pattern) => {
    const manifest = structuredClone(original);
    mutate(manifest.applications[data.applicationKey], manifest);
    await writeFile(manifestPath, JSON.stringify(manifest));
    const plugin = linguini({ root: data.root, buildOnStart: false });
    await plugin.configResolved({ root: data.root });
    await assert.rejects(plugin.buildStart.call({ addWatchFile() {} }), pattern);
  };

  await reject(
    (application) => delete application.imports[0].analyzer_tracked_uses_only,
    /analyzer_tracked_uses_only must be boolean/
  );
  await reject(
    (application) => application.imports[0].retain_import = "true",
    /retain_import must be boolean/
  );
  await reject(
    (application) => application.imports[0].imported = "*",
    /retain_import must be boolean/
  );
  for (const symbol of ["localeModules", "*"]) {
    await reject(
      (application) => {
        application.imports[0].imported = "*";
        application.imports[0].retain_import = false;
        application.dynamic_references[0].provenance.symbol = symbol;
      },
      /does not match a tracked transformable import binding/
    );
  }
  await reject(
    (application) => application.dynamic_references[0].messages.reverse(),
    /messages must be sorted and unique/
  );
  await reject(
    (application) => {
      application.dynamic_references[0].key_span.start =
        application.dynamic_references[0].receiver_span.end;
    },
    /invalid nested dynamic spans/
  );
  await reject(
    (application) => {
      application.dynamic_references[0].messages[0].arity = 1;
    },
    /invalid message, key, or arity/
  );
  await reject(
    (application) => {
      application.dynamic_references[0].messages[0].key = "nested.items";
    },
    /invalid message, key, or arity/
  );
  await reject(
    (application) => {
      application.dynamic_references[0].provenance.symbol = "messages";
    },
    /does not match a tracked transformable import binding/
  );
  await reject(
    (application) => {
      application.dynamic_references[1] = structuredClone(
        application.dynamic_references[0]
      );
    },
    /overlapping static or dynamic spans/
  );
  await reject(
    (application) => {
      application.dynamic_references[0].messages[0].message = "main.unknown";
    },
    /invalid message, key, or arity/
  );
});

test("accepts locale runtimes and dynamic locale loading", async (context) => {
  const data = await dynamicLocaleFixture({
    configLocaleLoading: "dynamic",
    manifestLocaleLoading: "dynamic"
  });
  context.after(() => rm(data.root, { recursive: true, force: true }));
  const plugin = linguini({ root: data.root, buildOnStart: false });
  await plugin.configResolved({ root: data.root });
  await plugin.buildStart.call({ addWatchFile() {} });
  const virtualId = await plugin.resolveId(
    "virtual:linguini/message/6d61696e2e7469746c65"
  );
  const source = plugin.load.call(
    { environment: { config: { consumer: "client" } } },
    virtualId
  );
  assert.match(source, /getLocaleMessage/);
  const registry = plugin.load.call(
    { environment: { config: { consumer: "client" } } },
    await plugin.resolveId("virtual:linguini/locale-registry")
  );
  assert.match(registry, /registerLocaleLoader/);
  assert.match(registry, /virtual:linguini\/locale\/656e/);
  assert.match(registry, /virtual:linguini\/locale\/6672/);
  const localeId = await plugin.resolveId("virtual:linguini/locale/656e");
  const localeSource = plugin.load.call({}, localeId);
  assert.match(localeSource, /title\/en\.js/);
});

test("validates exact locale runtime descriptors", async (context) => {
  const data = await runtimeFixture();
  context.after(() => rm(data.root, { recursive: true, force: true }));
  const original = structuredClone(data.manifest);
  const reject = async (mutate, pattern) => {
    const manifest = structuredClone(original);
    mutate(manifest);
    await writeFile(data.generated + "/bundler/manifest.json", JSON.stringify(manifest));
    const plugin = linguini({ root: data.root, buildOnStart: false });
    await plugin.configResolved({ root: data.root });
    await assert.rejects(plugin.buildStart.call({ addWatchFile() {} }), pattern);
  };

  await reject((manifest) => delete manifest.message_runtimes, /message_runtimes must be an object/);
  await reject(
    (manifest) => delete manifest.message_runtimes.en,
    /must contain exactly one entry for every effective locale/
  );
  await reject(
    (manifest) => {
      manifest.message_runtimes.en.module = "../escape.ts";
    },
    /clean project-relative POSIX path/
  );
  await reject(
    (manifest) => {
      manifest.message_runtimes.en.source_ids = [999];
    },
    /source_ids.*integer id from sources/
  );
  await reject(
    (manifest) => {
      manifest.message_runtimes.en.source_ids = [2, 2];
    },
    /source_ids.*unique/
  );
});

test("accepts semantic descriptors with dynamic locale loading", async (context) => {
  const data = await semanticFixture();
  context.after(() => rm(data.root, { recursive: true, force: true }));
  const plugin = linguini({ root: data.root, buildOnStart: false });
  await plugin.configResolved({ root: data.root });
  await plugin.buildStart.call({ addWatchFile() {} });
  const source = plugin.load.call(
    { environment: { config: { consumer: "client" } } },
    "\0virtual:linguini/message/6d61696e2e7469746c65"
  );
  assert.match(source, /getLocaleMessage/);
  const registry = plugin.load.call(
    { environment: { config: { consumer: "client" } } },
    await plugin.resolveId("virtual:linguini/locale-registry")
  );
  assert.match(registry, /registerLocaleLoader/);
  assert.match(registry, /virtual:linguini\/locale\/656e/);
  const localeSource = plugin.load.call(
    {},
    "\0virtual:linguini/locale/656e"
  );
  assert.match(localeSource, /title\/en\.js/);
  assert.equal(data.manifest.message_semantics.length, 2);
});

test("rejects malformed, duplicate, and escaping semantic descriptors", async (context) => {
  const data = await semanticFixture();
  context.after(() => rm(data.root, { recursive: true, force: true }));
  const original = structuredClone(data.manifest);
  const reject = async (mutate, pattern) => {
    const manifest = structuredClone(original);
    mutate(manifest);
    await writeFile(data.manifestPath, JSON.stringify(manifest));
    const plugin = linguini({ root: data.root, buildOnStart: false });
    await plugin.configResolved({ root: data.root });
    await assert.rejects(plugin.buildStart.call({ addWatchFile() {} }), pattern);
  };
  await reject(
    (manifest) => {
      manifest.message_semantics[0].locale = "de";
    },
    /locale must be an effective locale/
  );
  await reject(
    (manifest) => {
      manifest.message_semantics[0].kind = "constant";
    },
    /kind must be enum, variable, form, or function/
  );
  await reject(
    (manifest) => {
      manifest.message_semantics[0].module = "../escape.ts";
    },
    /clean project-relative POSIX path/
  );
  await reject(
    (manifest) => {
      manifest.message_semantics[1].module = manifest.message_semantics[0].module;
    },
    /unique module paths/
  );
  await reject(
    (manifest) => {
      manifest.message_semantics.push({
        ...manifest.message_semantics[0],
        module: "bundler/semantic/en/variable/title-copy.js"
      });
    },
    /unique locale, kind, and name descriptors/
  );
  await reject(
    (manifest) => {
      manifest.message_semantics[0].extra = true;
    },
    /must contain exactly locale, kind, name, module, and source_ids/
  );
});

test("semantic deltas invalidate source-specific and old/new semantic modules", async (context) => {
  const data = await semanticHmrFixture();
  context.after(() => rm(data.root, { recursive: true, force: true }));
  const movedSemantic = path.join(
    data.generated,
    "bundler/semantic/en/variable/title-next.js"
  );
  await writeFile(movedSemantic, "export {};\n");
  const sourceChange = path.join(data.root, "src/schema/shop/delivery.lgs");
  let nextManifest = structuredClone(data.manifest);
  const harness = mockServer([
    { id: data.semanticModule },
    { id: movedSemantic }
  ]);
  const plugin = linguini({
    root: data.root,
    buildOnStart: false,
    debounceMs: 0,
    async build() {
      await writeFile(data.manifestPath, JSON.stringify(nextManifest));
    }
  });
  await plugin.configResolved({ root: data.root });
  await plugin.buildStart.call({ addWatchFile() {} });
  await plugin.configureServer(harness.server);

  harness.invalidated.length = 0;
  await plugin.handleHotUpdate({ file: sourceChange, server: harness.server, timestamp: 90 });
  assert.deepEqual(harness.invalidated, [data.semanticModule]);

  nextManifest = structuredClone(nextManifest);
  nextManifest.message_semantics[0].module =
    "bundler/semantic/en/variable/title-next.js";
  await writeFile(data.manifestPath, JSON.stringify(nextManifest));
  harness.invalidated.length = 0;
  await plugin.handleHotUpdate({
    file: data.manifestPath,
    server: harness.server,
    timestamp: 91
  });
  assert.deepEqual([...harness.invalidated].sort(), [data.semanticModule, movedSemantic].sort());
});

test("allocates generated aliases around existing JavaScript bindings", async (context) => {
  const source = [
    'import { l as tr, helper } from "../../build/custom-linguini/svelte.js";',
    'const __linguini_message_0 = "user-owned";',
    "const title = tr.main.title;",
    ""
  ].join("\r\n");
  const fixtureData = await bundlerFixture({ applicationName: "collision.ts", source });
  context.after(() => rm(fixtureData.root, { recursive: true, force: true }));
  const plugin = linguini({ root: fixtureData.root, buildOnStart: false });
  await plugin.configResolved({ root: fixtureData.root });
  await plugin.buildStart.call({ addWatchFile() {} });
  const result = await plugin.transform.call(
    { resolve: async () => ({ id: path.join(fixtureData.generated, "svelte.js") }) },
    source,
    fixtureData.application
  );
  assert.match(result.code, /message as __linguini_message_1/);
  assert.match(result.code, /const __linguini_message_0 = "user-owned"/);
  assert.match(result.code, /const title = __linguini_message_1\(\)/);
});

test("keeps virtual imports inside each Svelte script scope and collapses sole import", async (context) => {
  const fixtureData = await bundlerFixture();
  context.after(() => rm(fixtureData.root, { recursive: true, force: true }));
  const source = [
    '<script context="module">',
    'const emoji = "😀";',
    'const __linguini_message_0 = "module-owned";',
    'import { l as moduleL } from "../../build/custom-linguini/svelte.js";',
    "const moduleTitle = moduleL.main.title;",
    "</script>",
    "<script>",
    'const __linguini_message_1 = "instance-owned";',
    'import { messages as instanceL, helper } from "../../build/custom-linguini/svelte.js";',
    "const instanceTitle = instanceL.main.title;",
    "const implicitTitle = implicit.main.title;",
    "</script>",
    ""
  ].join("\r\n");
  const binding = (id, declarationText, itemText, removalText, imported, local) => {
    const declaration = byteSpan(source, declarationText);
    const item = byteSpan(source, itemText);
    const removal = byteSpan(source, removalText);
    return {
      binding_id: id,
      module_specifier: "../../build/custom-linguini/svelte.js",
      imported,
      local,
      declaration_start: declaration[0],
      declaration_end: declaration[1],
      item_start: item[0],
      item_end: item[1],
      removal_start: removal[0],
      removal_end: removal[1],
      module_specifier_start: declaration[0],
      module_specifier_end: declaration[1],
      imported_start: item[0],
      imported_end: item[0] + imported.length,
      local_start: item[1] - local.length,
      local_end: item[1],
      analyzer_exact_uses_only: true,
      analyzer_tracked_uses_only: true,
      transformable: true
    };
  };
  const reference = (needle, bindingId, local) => {
    const span = byteSpan(source, needle);
    return {
      message: "main.title",
      start: span[0],
      end: span[1],
      kind: "value",
      local,
      provenance:
        bindingId === null
          ? { kind: "implicit" }
          : {
              kind: "imported",
              module_specifier: "../../build/custom-linguini/svelte.js",
              symbol: local === "moduleL" ? "l" : "messages"
            },
      arity: 0,
      binding_id: bindingId
    };
  };
  const moduleDeclaration = 'import { l as moduleL } from "../../build/custom-linguini/svelte.js";';
  const instanceDeclaration =
    'import { messages as instanceL, helper } from "../../build/custom-linguini/svelte.js";';
  const application = fixtureData.manifest.applications[fixtureData.applicationKey];
  application.sha256 = createHash("sha256").update(Buffer.from(source)).digest("hex");
  application.byte_length = Buffer.byteLength(source);
  application.imports = [
    binding("module", moduleDeclaration, "l as moduleL", moduleDeclaration, "l", "moduleL"),
    binding(
      "instance",
      instanceDeclaration,
      "messages as instanceL",
      "messages as instanceL, ",
      "messages",
      "instanceL"
    )
  ];
  application.references = [
    reference("moduleL.main.title", "module", "moduleL"),
    reference("instanceL.main.title", "instance", "instanceL"),
    reference("implicit.main.title", null, "implicit")
  ];
  await writeFile(fixtureData.application, source);
  await writeFile(
    path.join(fixtureData.generated, "bundler/manifest.json"),
    JSON.stringify(fixtureData.manifest)
  );
  const plugin = linguini({ root: fixtureData.root, buildOnStart: false });
  await plugin.configResolved({ root: fixtureData.root });
  await plugin.buildStart.call({ addWatchFile() {} });
  const result = await plugin.transform.call(
    { resolve: async () => ({ id: path.join(fixtureData.generated, "svelte.js") }) },
    source,
    fixtureData.application
  );
  const [moduleScript, instanceScript] = result.code.split("</script>");
  assert.match(moduleScript, /message as __linguini_message_2/);
  assert.doesNotMatch(moduleScript, /message as __linguini_message_3/);
  assert.doesNotMatch(moduleScript, /l as moduleL/);
  assert.match(instanceScript, /message as __linguini_message_3/);
  assert.match(instanceScript, /import \{ helper \}/);
  assert.match(instanceScript, /implicit\.main\.title/);
});

test("scopes dynamic Svelte facades and loader lifetime to one application", async (context) => {
  const source = [
    '<script context="module">',
    'import { l as tr } from "../../build/custom-linguini/svelte.js";',
    "export const title = tr.main.title;",
    "</script>",
    '<script data-module="fixture">',
    "export const marker = true;",
    "</script>",
    ""
  ].join("\n");
  const data = await bundlerFixture({ applicationName: "module-only.svelte", source });
  context.after(() => rm(data.root, { recursive: true, force: true }));
  data.manifest.locale_loading = "dynamic";
  await writeFile(
    path.join(data.root, "linguini.toml"),
    [
      "[targets.ts]",
      'out = "build/custom-linguini"',
      "[targets.ts.bundler]",
      'sources = ["src"]',
      'locale_loading = "dynamic"',
      ""
    ].join("\n")
  );
  await writeFile(
    path.join(data.generated, "svelte-locale.svelte.js"),
    [
      'export function getCurrentLocale() { return "en"; }',
      "export function registerLocaleLoader() { return () => {}; }",
      ""
    ].join("\n")
  );
  await writeFile(
    path.join(data.generated, "bundler/manifest.json"),
    JSON.stringify(data.manifest)
  );
  const plugin = linguini({ root: data.root, buildOnStart: false });
  await plugin.configResolved({ root: data.root });
  await plugin.buildStart.call({ addWatchFile() {} });
  const result = await plugin.transform.call(
    { resolve: async () => ({ id: path.join(data.generated, "svelte.js") }) },
    source,
    data.application
  );
  const scope = Buffer.from(data.applicationKey.normalize("NFC"), "utf8").toString("hex");
  const message = Buffer.from("main.title", "utf8").toString("hex");
  assert.match(result.code, new RegExp(`virtual:linguini/message/${scope}/${message}`));
  assert.match(
    result.code,
    /<script data-module="fixture">import \{ onDestroy as __linguini_on_destroy_/
  );
  assert.equal(result.code.match(/<script\b/g)?.length, 2);
  assert.match(result.code, new RegExp(`virtual:linguini/locale-registry/${scope}`));
  assert.match(result.code, /__linguini_on_destroy_\d+\(__linguini_release_locale_loader_\d+\)/);

  const registryId = `virtual:linguini/locale-registry/${scope}`;
  const registry = plugin.load.call(
    { environment: { config: { consumer: "client" } } },
    await plugin.resolveId(registryId)
  );
  assert.match(registry, /export const acquireLocaleLoader = lifetime\.acquireLocaleLoader/);
  assert.match(registry, /scopedLoader\(registerLocaleLoader, registry\.load\)/);
  assert.match(registry, /import\.meta\.hot\.dispose\(lifetime\.dispose\)/);
  assert.match(registry, new RegExp(`virtual:linguini/locale/${scope}/656e`));
  assert.doesNotMatch(registry, /__linguini_required_message_count|__linguini_initial_complete|__linguini_has_all_messages/);
  assert.match(registry, /createLocaleRegistry\(loaders, getCurrentLocale, "en", Array\.isArray\)/);
  assert.doesNotMatch(registry, /createObserver/);
  assert.doesNotMatch(registry, /main\.title|__linguini_required_messages/);

  const scopedMessageId = `virtual:linguini/message/${scope}/${message}`;
  const facade = plugin.load.call(
    { environment: { config: { consumer: "client" } } },
    await plugin.resolveId(scopedMessageId)
  );
  assert.match(facade, /getLocaleMessage\(0\)/);
  assert.doesNotMatch(facade, /main\.title/);

  const localeId = `virtual:linguini/locale/${scope}/656e`;
  const locale = plugin.load.call(
    { environment: { config: { consumer: "client" } } },
    await plugin.resolveId(localeId)
  );
  assert.match(locale, /Object\.freeze\(\[/);
  assert.doesNotMatch(locale, /main\.title|\["main\.title"\]/);
  assert.match(locale, new RegExp(`linguini-scope=${scope}`));

  const legacy = "virtual:linguini/message/6d61696e2e7469746c65";
  assert.equal(await plugin.resolveId(legacy), `\0${legacy}`);
  assert.doesNotMatch(
    plugin.load.call({ environment: { config: { consumer: "server" } } }, `\0${legacy}`),
    /locale-registry|acquireLocaleLoader|import\(/
  );
});

test("scoped locale payloads keep sorted indices across sparse message entries", async (context) => {
  const data = await dynamicBundlerFixture({ applicationName: "indexed.ts" });
  context.after(() => rm(data.root, { recursive: true, force: true }));
  data.manifest.locale_loading = "dynamic";
  data.manifest.configured_locales = ["en", "fr"];
  data.manifest.effective_locales = ["en", "fr"];
  data.manifest.message_runtimes.fr = {
    module: "locales/fr/_runtime.js",
    source_ids: []
  };
  await writeFile(
    path.join(data.root, "linguini.toml"),
    [
      "[targets.ts]",
      'out = "build/custom-linguini"',
      "[targets.ts.bundler]",
      'sources = ["src"]',
      'locale_loading = "dynamic"',
      ""
    ].join("\n")
  );
  await mkdir(path.join(data.generated, "locales/fr"), { recursive: true });
  await writeFile(path.join(data.generated, "locales/fr/_runtime.js"), "export {};\n");
  for (const canonical of ["main.__proto__", "main.title", "notice"]) {
    const message = data.manifest.messages[canonical];
    const module = message.locales.en.module.replace(/\/en\.js$/, "/fr.js");
    message.locales.fr = { module, source_ids: [] };
    await mkdir(path.dirname(path.join(data.generated, module)), { recursive: true });
    await writeFile(
      path.join(data.generated, module),
      message.arity === 0
        ? `export function message() { return ${JSON.stringify(`FR:${canonical}`)}; }\n`
        : 'export function message(value) { return `FR:${value}`; }\n'
    );
  }
  await writeFile(path.join(data.generated, "bundler/manifest.json"), JSON.stringify(data.manifest));

  const plugin = linguini({ root: data.root, buildOnStart: false });
  await plugin.configResolved({ root: data.root });
  await plugin.buildStart.call({ addWatchFile() {} });
  const scope = Buffer.from(data.applicationKey, "utf8").toString("hex");
  const loadScoped = async (kind, encoded) =>
    plugin.load.call(
      { environment: { config: { consumer: "client" } } },
      await plugin.resolveId(`virtual:linguini/${kind}/${scope}/${encoded}`)
    );
  const en = await loadScoped("locale", "656e");
  const fr = await loadScoped("locale", "6672");
  assert.match(en, /Object\.freeze\(\[/);
  assert.match(fr, /Object\.freeze\(\[/);
  assert.doesNotMatch(en, /main\.title|main\.items|main\.unused|Object\.freeze\(\{/);
  assert.doesNotMatch(fr, /main\.title|main\.items|main\.unused|Object\.freeze\(\{/);
  assert.match(en, /__linguini_locale_message_0/);
  assert.match(en, /__linguini_locale_message_1/);
  assert.match(en, /__linguini_locale_message_2/);
  assert.match(en, /__linguini_locale_message_3/);
  assert.match(fr, /Object\.freeze\(\[__linguini_locale_message_0, __linguini_locale_message_1, __linguini_locale_message_2, __linguini_locale_message_3\]\)/);
  assert.match(fr, /main\/items\/en\.js\?linguini-scope=/);

  const title = await loadScoped("message", Buffer.from("main.title").toString("hex"));
  const items = await loadScoped("message", Buffer.from("main.items").toString("hex"));
  assert.match(title, /getLocaleMessage\(2\)/);
  assert.match(items, /getLocaleMessage\(1\)/);
  assert.doesNotMatch(title, /main\.title/);
  assert.doesNotMatch(items, /main\.items/);

  const registry = plugin.load.call(
    { environment: { config: { consumer: "client" } } },
    await plugin.resolveId(`virtual:linguini/locale-registry/${scope}`)
  );
  assert.doesNotMatch(registry, /__linguini_required_message_count|__linguini_initial_complete|__linguini_has_all_messages/);
  assert.match(registry, /createLocaleRegistry\(loaders, getCurrentLocale, "en", Array\.isArray, createObserver\(\)\)/);
  assert.doesNotMatch(registry, /main\.title|main\.items|main\.unused|__linguini_required_messages/);
});

test("missing manifests stay inactive and unknown versions fail", async (context) => {
  const missingRoot = await fixture();
  context.after(() => rm(missingRoot, { recursive: true, force: true }));
  const missingPlugin = linguini({ root: missingRoot, buildOnStart: false });
  await missingPlugin.configResolved({ root: missingRoot });
  await missingPlugin.buildStart.call({ addWatchFile() {} });
  assert.equal(
    await missingPlugin.transform.call(
      { resolve: async () => null },
      "export const untouched = true;\n",
      path.join(missingRoot, "src/app.ts")
    ),
    undefined
  );

  const unknown = await bundlerFixture();
  context.after(() => rm(unknown.root, { recursive: true, force: true }));
  unknown.manifest.version = 2;
  await writeFile(
    path.join(unknown.generated, "bundler/manifest.json"),
    JSON.stringify(unknown.manifest)
  );
  const unknownPlugin = linguini({ root: unknown.root, buildOnStart: false });
  await unknownPlugin.configResolved({ root: unknown.root });
  await assert.rejects(
    unknownPlugin.buildStart.call({ addWatchFile() {} }),
    /unsupported Linguini bundler manifest version 2/
  );

  const escaping = await bundlerFixture();
  context.after(() => rm(escaping.root, { recursive: true, force: true }));
  escaping.manifest.messages["main.title"].locales.en.module = "../escape.ts";
  await writeFile(
    path.join(escaping.generated, "bundler/manifest.json"),
    JSON.stringify(escaping.manifest)
  );
  const escapingPlugin = linguini({ root: escaping.root, buildOnStart: false });
  await escapingPlugin.configResolved({ root: escaping.root });
  await assert.rejects(
    escapingPlugin.buildStart.call({ addWatchFile() {} }),
    /clean project-relative POSIX path/
  );
});

test("application hot update rebuilds without suppressing Vite module update", async (context) => {
  const fixtureData = await bundlerFixture();
  context.after(() => rm(fixtureData.root, { recursive: true, force: true }));
  const harness = mockServer([{ id: fixtureData.application }]);
  let builds = 0;
  const plugin = linguini({
    root: fixtureData.root,
    buildOnStart: false,
    debounceMs: 0,
    build() {
      builds += 1;
    }
  });
  await plugin.configResolved({ root: fixtureData.root });
  await plugin.buildStart.call({ addWatchFile() {} });
  await plugin.configureServer(harness.server);
  const result = await plugin.handleHotUpdate({
    file: fixtureData.application,
    server: harness.server,
    timestamp: 8
  });
  assert.equal(result, undefined);
  assert.equal(builds, 1);
  assert.deepEqual(harness.invalidated, []);
});

test("watches configured application roots so newly added modules rebuild manifest", async (context) => {
  const fixtureData = await bundlerFixture();
  context.after(() => rm(fixtureData.root, { recursive: true, force: true }));
  const configPath = path.join(fixtureData.root, "linguini.toml");
  await writeFile(
    configPath,
    [
      "[paths]",
      'schema = "src/schema"',
      'locale = "src/locale"',
      "[targets.ts]",
      'out = "build/custom-linguini"',

      "[targets.ts.bundler]",
      'sources = ["src/app"]',
      'locale_loading = "eager"',
      ""
    ].join("\n")
  );
  const harness = mockServer();
  let builds = 0;
  const plugin = linguini({
    root: fixtureData.root,
    buildOnStart: false,
    debounceMs: 0,
    build() {
      builds += 1;
    }
  });
  await plugin.configResolved({ root: fixtureData.root });
  await plugin.buildStart.call({ addWatchFile() {} });
  await plugin.configureServer(harness.server);
  const newApplication = path.join(fixtureData.root, "src/app/new.ts");
  await writeFile(newApplication, "export const fresh = true;\n");
  await harness.handlers.get("add")(newApplication);
  assert.equal(builds, 1);
  assert.ok(harness.added.includes(path.join(fixtureData.root, "src/app")));
});

test("selective HMR follows exact message source dependencies", async (context) => {
  const data = await selectiveHmrFixture();
  context.after(() => rm(data.root, { recursive: true, force: true }));
  let nextManifest = structuredClone(data.manifest);
  const unrelatedGenerated = path.join(data.generated, "index.js");
  const addedSource = path.join(data.root, "src/schema/shop/added.lgs");
  const addedModule = path.join(data.generated, "bundler/messages/main/added/en.js");
  const addedVirtual = resolvedMessageId("main.added");
  const harness = mockServer([
    { id: data.titleVirtual },
    { id: data.itemsVirtual },
    { id: data.titleModule },
    { id: data.itemsModule },
    { id: addedModule },
    { id: addedVirtual },
    { id: data.application },
    { id: unrelatedGenerated }
  ]);
  const plugin = linguini({
    root: data.root,
    buildOnStart: false,
    debounceMs: 0,
    async build() {
      await writeFile(data.manifestPath, JSON.stringify(nextManifest));
    }
  });
  await plugin.configResolved({ root: data.root });
  await plugin.buildStart.call({ addWatchFile() {} });
  await plugin.configureServer(harness.server);

  const update = async (file) => {
    harness.invalidated.length = 0;
    const result = await plugin.handleHotUpdate({
      file,
      server: harness.server,
      timestamp: 20
    });
    return {
      invalidated: [...harness.invalidated].sort(),
      returned: (result ?? []).map((module) => module.id).sort()
    };
  };

  assert.deepEqual(await update(data.files.titleSchema), {
    invalidated: [data.titleModule, data.titleVirtual].sort(),
    returned: [data.titleModule, data.titleVirtual].sort()
  });
  assert.deepEqual(harness.reloaded, []);
  assert.deepEqual((await update(data.files.itemsLocale)).invalidated, [
    data.itemsModule,
    data.itemsVirtual
  ].sort());
  assert.deepEqual((await update(data.files.sharedSchema)).invalidated, [
    data.itemsModule,
    data.itemsVirtual,
    data.titleModule,
    data.titleVirtual
  ].sort());
  assert.deepEqual((await update(data.files.unrelatedSchema)).invalidated, []);
  assert.ok(!harness.invalidated.includes(unrelatedGenerated));
  harness.reloaded.length = 0;
  await harness.handlers.get("add")(data.files.unrelatedSchema);
  assert.deepEqual(harness.reloaded, []);

  await mkdir(path.dirname(addedModule), { recursive: true });
  await writeFile(addedModule, 'export function message() { return "added"; }\n');
  await writeFile(addedSource, "added\n");
  nextManifest = structuredClone(nextManifest);
  nextManifest.sources.push({ id: 7, path: "src/schema/shop/added.lgs" });
  nextManifest.messages["main.added"] = {
    arity: 0,
    locales: {
      en: {
        module: "bundler/messages/main/added/en.js",
        source_ids: [7]
      }
    }
  };
  harness.invalidated.length = 0;
  harness.reloaded.length = 0;
  await harness.handlers.get("add")(addedSource);
  assert.deepEqual([...harness.invalidated].sort(), [addedModule, addedVirtual].sort());
  assert.deepEqual([...harness.reloaded].sort(), [addedModule, addedVirtual].sort());

  await rm(addedSource);
  nextManifest = structuredClone(nextManifest);
  nextManifest.sources = nextManifest.sources.filter((source) => source.id !== 7);
  delete nextManifest.messages["main.added"];
  harness.invalidated.length = 0;
  harness.reloaded.length = 0;
  await harness.handlers.get("unlink")(addedSource);
  assert.deepEqual([...harness.invalidated].sort(), [addedModule, addedVirtual].sort());
  assert.deepEqual([...harness.reloaded].sort(), [addedModule, addedVirtual].sort());

  nextManifest = structuredClone(nextManifest);
  nextManifest.messages["main.title"].locales.en.source_ids.push(6);
  await writeFile(data.manifestPath, JSON.stringify(nextManifest));
  harness.invalidated.length = 0;
  harness.reloaded.length = 0;
  await harness.handlers.get("add")(data.manifestPath);
  assert.deepEqual([...harness.invalidated].sort(), [
    data.titleModule,
    data.titleVirtual
  ].sort());
  assert.deepEqual([...harness.reloaded].sort(), [
    data.titleModule,
    data.titleVirtual
  ].sort());

  const configBroad = await update(path.join(data.root, "linguini.toml"));
  assert.ok(configBroad.invalidated.includes(unrelatedGenerated));
  assert.ok(configBroad.invalidated.includes(data.application));
  assert.ok(configBroad.invalidated.includes(data.titleVirtual));

  delete harness.server.reloadModule;
  harness.events.length = 0;
  await harness.handlers.get("add")(data.files.sharedSchema);
  assert.equal(harness.events.at(-1).type, "full-reload");
  assert.equal(harness.events.at(-1).path, "*");
});

test("manifest deltas target applications, renames, and helper transitions", async (context) => {
  const data = await selectiveHmrFixture();
  context.after(() => rm(data.root, { recursive: true, force: true }));
  const unrelatedGenerated = path.join(data.generated, "index.js");
  const enLocaleVirtual = "\0virtual:linguini/locale/656e";
  const harness = mockServer([
    { id: data.titleVirtual },
    { id: data.itemsVirtual },
    { id: resolvedMessageId("main.list") },
    { id: enLocaleVirtual },
    { id: data.titleModule },
    { id: data.itemsModule },
    { id: data.application },
    { id: unrelatedGenerated }
  ]);
  const plugin = linguini({ root: data.root, buildOnStart: false });
  await plugin.configResolved({ root: data.root });
  await plugin.buildStart.call({ addWatchFile() {} });
  await plugin.configureServer(harness.server);

  const reload = async (manifest) => {
    harness.invalidated.length = 0;
    await writeFile(data.manifestPath, JSON.stringify(manifest));
    const result = await plugin.handleHotUpdate({
      file: data.manifestPath,
      server: harness.server,
      timestamp: 30
    });
    return {
      invalidated: [...harness.invalidated].sort(),
      returned: (result ?? []).map((module) => module.id).sort()
    };
  };

  let manifest = structuredClone(data.manifest);
  manifest.applications[data.applicationKey].sha256 = "a".repeat(64);
  assert.deepEqual((await reload(manifest)).invalidated, [data.application]);
  assert.deepEqual((await reload(manifest)).invalidated, []);

  manifest = structuredClone(manifest);
  manifest.messages["main.list"] = manifest.messages["main.items"];
  delete manifest.messages["main.items"];
  const renamed = await reload(manifest);
  assert.deepEqual(renamed.invalidated, [
    enLocaleVirtual,
    data.itemsModule,
    data.itemsVirtual,
    resolvedMessageId("main.list")
  ].sort());
  assert.deepEqual(renamed.returned, renamed.invalidated);

  manifest = structuredClone(manifest);
  manifest.runtime_helpers.svelte_locale = {
    import: "./svelte-locale-alt.svelte.js",
    file: "svelte-locale-alt.svelte.js"
  };
  await writeFile(
    path.join(data.generated, "svelte-locale-alt.svelte.js"),
    'export function getCurrentLocale() { return "en"; }\n'
  );
  const helperBroad = await reload(manifest);
  assert.ok(helperBroad.invalidated.includes(unrelatedGenerated));
  assert.ok(helperBroad.invalidated.includes(data.application));
  assert.ok(helperBroad.invalidated.includes(data.titleVirtual));

});

test("HMR fingerprints dynamic app contracts and message descriptors", async (context) => {
  const data = await dynamicBundlerFixture({ applicationName: "hmr.ts" });
  context.after(() => rm(data.root, { recursive: true, force: true }));
  const manifestPath = path.join(data.generated, "bundler/manifest.json");
  const otherModule = path.join(
    data.generated,
    "bundler/messages/main/other/en.js"
  );
  await mkdir(path.dirname(otherModule), { recursive: true });
  await writeFile(otherModule, 'export function message() { return "Other"; }\n');
  data.manifest.messages["main.other"] = {
    arity: 0,
    locales: {
      en: {
        module: "bundler/messages/main/other/en.js",
        source_ids: [1, 2]
      }
    }
  };
  await writeFile(manifestPath, JSON.stringify(data.manifest));
  const itemsModule = path.join(
    data.generated,
    "bundler/messages/main/items/en.js"
  );
  const itemsVirtual = resolvedMessageId("main.items");
  const otherVirtual = resolvedMessageId("main.other");
  const scope = Buffer.from(data.applicationKey, "utf8").toString("hex");
  const scopedMessage = `\0virtual:linguini/message/${scope}/${Buffer.from("main.items").toString("hex")}`;
  const scopedRegistry = `\0virtual:linguini/locale-registry/${scope}`;
  const scopedLocale = `\0virtual:linguini/locale/${scope}/656e`;
  const harness = mockServer([
    { id: data.application },
    { id: itemsModule },
    { id: itemsVirtual },
    { id: otherModule },
    { id: otherVirtual },
    { id: scopedMessage },
    { id: scopedRegistry },
    { id: scopedLocale }
  ]);
  const plugin = linguini({ root: data.root, buildOnStart: false });
  await plugin.configResolved({ root: data.root });
  await plugin.buildStart.call({ addWatchFile() {} });
  await plugin.configureServer(harness.server);

  const contract = structuredClone(data.manifest);
  for (const reference of contract.applications[data.applicationKey].dynamic_references) {
    if (reference.prefix === "main") {
      reference.messages = [
        { message: "main.items", key: "items", arity: 1 },
        { message: "main.other", key: "other", arity: 0 },
        { message: "main.title", key: "title", arity: 0 }
      ];
    }
  }
  await writeFile(manifestPath, JSON.stringify(contract));
  await plugin.handleHotUpdate({
    file: manifestPath,
    server: harness.server,
    timestamp: 70
  });
  assert.deepEqual(
    [...harness.invalidated].sort(),
    [data.application, scopedLocale, scopedMessage, scopedRegistry].sort()
  );
  assert.ok(!harness.invalidated.includes(otherVirtual));

  harness.invalidated.length = 0;
  const descriptor = structuredClone(contract);
  descriptor.sources.push({ id: 3, path: "src/schema/extra.lgs" });
  descriptor.messages["main.items"].locales.en.source_ids.push(3);
  await writeFile(manifestPath, JSON.stringify(descriptor));
  await plugin.handleHotUpdate({
    file: manifestPath,
    server: harness.server,
    timestamp: 71
  });
  assert.deepEqual(
    [...harness.invalidated].sort(),
    [itemsModule, itemsVirtual, scopedLocale, scopedMessage, scopedRegistry].sort()
  );
  assert.ok(!harness.invalidated.includes(data.application));
});

test("message descriptor deltas invalidate only changed locale modules", async (context) => {
  const data = await selectiveHmrFixture();
  context.after(() => rm(data.root, { recursive: true, force: true }));
  const frModule = path.join(data.generated, "bundler/messages/main/title/fr.js");
  const movedFrModule = path.join(data.generated, "bundler/messages/main/title/fr-next.js");
  await writeFile(frModule, 'export function message() { return "Titre"; }\n');
  await writeFile(movedFrModule, 'export function message() { return "Titre next"; }\n');
  data.manifest.configured_locales.push("fr");
  data.manifest.effective_locales.push("fr");
  data.manifest.messages["main.title"].locales.fr = {
    module: "bundler/messages/main/title/fr.js",
    source_ids: [2]
  };
  data.manifest.message_runtimes.fr = {
    module: "locales/fr/_runtime.js",
    source_ids: [2]
  };
  await writeFile(data.manifestPath, JSON.stringify(data.manifest));
  const frLocaleVirtual = "\0virtual:linguini/locale/6672";
  const harness = mockServer([
    { id: data.titleVirtual },
    { id: frLocaleVirtual },
    { id: data.titleModule },
    { id: frModule },
    { id: movedFrModule }
  ]);
  const plugin = linguini({ root: data.root, buildOnStart: false });
  await plugin.configResolved({ root: data.root });
  await plugin.buildStart.call({ addWatchFile() {} });
  await plugin.configureServer(harness.server);

  let next = structuredClone(data.manifest);
  next.messages["main.title"].locales.fr.source_ids.push(6);
  await writeFile(data.manifestPath, JSON.stringify(next));
  await plugin.handleHotUpdate({
    file: data.manifestPath,
    server: harness.server,
    timestamp: 40
  });
  assert.deepEqual(
    [...harness.invalidated].sort(),
    [data.titleVirtual, frLocaleVirtual, frModule].sort()
  );
  assert.ok(!harness.invalidated.includes(data.titleModule));

  harness.invalidated.length = 0;
  next = structuredClone(next);
  next.messages["main.title"].locales.fr.module =
    "bundler/messages/main/title/fr-next.js";
  await writeFile(data.manifestPath, JSON.stringify(next));
  await plugin.handleHotUpdate({
    file: data.manifestPath,
    server: harness.server,
    timestamp: 41
  });
  assert.deepEqual([...harness.invalidated].sort(), [
    data.titleVirtual,
    frLocaleVirtual,
    frModule,
    movedFrModule
  ].sort());
  assert.ok(!harness.invalidated.includes(data.titleModule));
});

test("runtime deltas invalidate source-specific and old/new runtime modules", async (context) => {
  const data = await runtimeFixture();
  context.after(() => rm(data.root, { recursive: true, force: true }));
  const movedRuntime = path.join(data.generated, "locales/en/runtime-next.js");
  await writeFile(movedRuntime, "export {};\n");
  const sourceChange = path.join(data.root, "src/locale/shop/ru.lgl");
  let nextManifest = structuredClone(data.manifest);
  const harness = mockServer([
    { id: data.runtimeModule },
    { id: movedRuntime },
    { id: data.titleModule },
    { id: data.titleVirtual }
  ]);
  const plugin = linguini({
    root: data.root,
    buildOnStart: false,
    debounceMs: 0,
    async build() {
      await writeFile(data.generated + "/bundler/manifest.json", JSON.stringify(nextManifest));
    }
  });
  await plugin.configResolved({ root: data.root });
  await plugin.buildStart.call({ addWatchFile() {} });
  await plugin.configureServer(harness.server);

  harness.invalidated.length = 0;
  await plugin.handleHotUpdate({ file: sourceChange, server: harness.server, timestamp: 90 });
  assert.deepEqual(harness.invalidated, [data.runtimeModule]);

  nextManifest = structuredClone(nextManifest);
  nextManifest.message_runtimes.en = {
    module: "locales/en/runtime-next.js",
    source_ids: [1]
  };
  await writeFile(data.generated + "/bundler/manifest.json", JSON.stringify(nextManifest));
  harness.invalidated.length = 0;
  await plugin.handleHotUpdate({
    file: data.generated + "/bundler/manifest.json",
    server: harness.server,
    timestamp: 91
  });
  assert.deepEqual([...harness.invalidated].sort(), [data.runtimeModule, movedRuntime].sort());
});


test("application runtime configuration is not a native compiler policy protocol", async context => {
  const root = await fixture();
  context.after(() => rm(root, {recursive:true, force:true}));
  await writeFile(path.join(root, "linguini.config.mjs"), "throw new Error('must never evaluate runtime policy');");
  const compiler = path.join(root, "compiler.mjs");
  await writeFile(compiler, `import {writeFileSync} from 'node:fs';
writeFileSync('native-args.json', JSON.stringify(process.argv.slice(2)));`);
  const plugin = linguini({root, command:process.execPath, args:[compiler, "build"]});
  const watches = [];
  await plugin.buildStart.call({addWatchFile:file => watches.push(file)});
  assert.deepEqual(JSON.parse(await readFile(path.join(root, "native-args.json"), "utf8")), ["build", "--svelte"]);
  assert.ok(!watches.includes(path.join(root, "linguini.config.mjs")));
  assert.equal((await readProjectLayout(root)).modulePlan, undefined);
  const mock = mockServer();
  assert.equal(await plugin.handleHotUpdate({file:path.join(root, "linguini.config.mjs"),server:mock.server,modules:[]}), undefined);
  assert.deepEqual(mock.events, []);
});

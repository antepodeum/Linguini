import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import path from "node:path";
import test from "node:test";
import { pathToFileURL } from "node:url";

import { linguini } from "../src/index.js";
import { fileKey, normalizeGraphFileId, normalizeResolvedFileId } from "../src/paths.js";

test("Windows watcher, manifest and Vite graph paths use one lookup key", () => {
  const native = String.raw`C:\Work\Linguini\generated\ru.js`;
  const key = fileKey(native, path.win32);
  assert.equal(key, "c:/work/linguini/generated/ru.js");
  for (const id of [
    native,
    "c:/work/linguini/generated/ru.js",
    "/@fs/C:/Work/Linguini/generated/ru.js?linguini-scope=global-7275",
    "C:/Work/Linguini/generated/ru.js#part"
  ]) {
    assert.equal(normalizeGraphFileId(id, path.win32), key);
  }
  assert.notEqual(normalizeGraphFileId("D:/Work/Linguini/generated/ru.js", path.win32), key);
  assert.equal(normalizeResolvedFileId(native + "?raw", path.win32), undefined);
  assert.equal(normalizeGraphFileId("\0virtual:linguini/message", path.win32), undefined);
  assert.notEqual(fileKey("/App/a.js", path.posix), fileKey("/app/a.js", path.posix));
  assert.notEqual(fileKey("/app/a\\b.js", path.posix), fileKey("/app/a/b.js", path.posix));
});

async function watcher(context, build) {
  const root = await mkdtemp(path.join(tmpdir(), "linguini-watch-"));
  context.after(() => rm(root, { recursive: true, force: true }));
  const file = (name) => path.join(root, name);
  const config = file("linguini.toml");
  const handlers = new Map();
  const watched = new Set();
  const invalidated = new Set();
  const builds = [];
  const events = [];
  const modules = ["first/api.js", "next/api.js", "other.js"].map(file);
  modules.push(pathToFileURL(file("next/api.js")).href + "?import");
  const server = {
    watcher: {
      on(event, handler) {
        handlers.set(event, (name) => {
          if (event === "unlinkDir") {
            for (const source of watched) {
              if (source.startsWith(name + path.sep)) watched.delete(source);
            }
          }
          return handler(name);
        });
      },
      add: (files) => files.forEach((name) => watched.add(name)),
      unwatch: (files) => files.forEach((name) => watched.delete(name)),
    },
    moduleGraph: {
      idToModuleMap: new Map(modules.map((id) => [id, { id }])),
      invalidateModule: (module) => invalidated.add(module.id),
    },
    ws: { send: (event) => events.push(event) },
  };
  const plugin = linguini({
    root, debounceMs: 0, buildOnStart: false,
    build({ reason }) {
      builds.push(reason);
      return build?.(reason);
    },
  });
  const ignored = (await plugin.config({ root })).server.watch.ignored[0];
  await plugin.configResolved({ root, command: "serve" });
  await plugin.configureServer(server);
  assert.ok(!watched.has(config));
  async function configure(source, out) {
    await mkdir(file(source + "/shop"), { recursive: true });
    await writeFile(file(source + "/shop/label.lgs"), "title\n");
    await writeFile(config, `[paths]\nschema = "${source}"\n[targets.ts]\nout = "${out}"\n`);
    if (watched.has(config)) {
      await plugin.handleHotUpdate({ server, file: config, timestamp: Date.now() });
    } else {
      await handlers.get("add")(config);
    }
    assert.ok(watched.has(config));
  }
  return { file, configure, handlers, builds, watched, invalidated, events, ignored, plugin };
}

test("generated aliases follow the active output without claiming other modules", async (context) => {
  const { file, configure, plugin } = await watcher(context);
  const resolve = (id) => plugin.resolveId.call({ resolve: (target) => target }, id);
  for (const root of ["first", "next"]) {
    await configure("catalog", root);
    assert.equal(await resolve("$linguini"), file(root + "/index.js").replaceAll("\\", "/"));
    assert.equal(await resolve("$linguini/locale.js"), file(root + "/locale.js").replaceAll("\\", "/"));
  }
  for (const id of ["$linguini-other", "$linguini/../private", "$linguini//absolute"]) {
    assert.equal(await resolve(id), undefined);
  }
});

test("directory removal alone drops source watches and rebuilds only the affected project", async (context) => {
  const { file, configure, handlers, watched, builds } = await watcher(context);
  await configure("catalog", "first");
  const remove = handlers.get("unlinkDir");
  await remove(file("catalogue/shop"));
  assert.deepEqual(builds, ["source-added"]);
  await rm(file("catalog/shop"), { recursive: true });
  await remove(file("catalog/shop"));
  await handlers.get("unlink")(file("catalog/shop/label.lgs"));
  assert.deepEqual(builds, ["source-added", "source-directory-removed"]);
  assert.ok(!watched.has(file("catalog/shop/label.lgs")));
  await mkdir(file("catalog/shop"));
  await writeFile(file("catalog/shop/label.lgs"), "restored\n");
  await handlers.get("add")(file("catalog/shop/label.lgs"));
  assert.ok(watched.has(file("catalog/shop/label.lgs")));
  assert.deepEqual(builds, ["source-added", "source-directory-removed", "source-added"]);
});

test("deleting an invalid addition recovers from its failed build", async (context) => {
  let fail = false;
  const { file, configure, handlers, builds, events } = await watcher(context, async () => {
    if (fail) throw new Error("invalid schema");
  });
  await configure("catalog", "first");
  const source = file("catalog/broken.lgs");
  await writeFile(source, "{");
  fail = true;
  await handlers.get("add")(source);
  assert.equal(events.at(-1).type, "error");
  assert.match(events.at(-1).err.message, /invalid schema/);
  fail = false;
  await rm(source);
  await handlers.get("unlink")(source);
  assert.equal(builds.at(-1), "source-removed");
  assert.equal(events.at(-2).event, "linguini:update");
  assert.equal(events.at(-2).data.file, source);
  assert.equal(events.at(-1).type, "full-reload");
});

test("config changes move source watches and invalidation even without a bundler manifest", async (context) => {
  const { file, configure, watched, ignored, invalidated, events } = await watcher(context);
  await configure("catalog", "first");
  assert.equal(ignored(file("first/api.js")), true);
  invalidated.clear();
  await configure("translations", "next");
  assert.equal(ignored(file("next/api.js")), true);
  assert.equal(ignored(file("next/bundler/manifest.json")), false);
  assert.equal(ignored(file("first/api.js")), false);
  assert.ok(!watched.has(file("catalog/shop/label.lgs")));
  assert.ok(watched.has(file("translations/shop/label.lgs")));
  assert.deepEqual(invalidated, new Set([
    file("first/api.js"), file("next/api.js"), pathToFileURL(file("next/api.js")).href + "?import"
  ]));
  assert.ok(!events.some((event) => event.type === "error"));
});

test("SSR transforms wait for a pending application rebuild", async context => {
  let release;
  const gate = new Promise(resolve => { release = resolve; });
  let started;
  const ready = new Promise(resolve => { started = resolve; });
  const { file, handlers, plugin } = await watcher(context, () => { started(); return gate; });
  await mkdir(file("src"));
  await writeFile(file("linguini.toml"), '[targets.ts.bundler]\nsources = ["src"]\n');
  const update = handlers.get("add")(file("linguini.toml"));
  await ready;
  let transformed = false;
  const render = plugin.transform("export default 1", file("src/entry.js"), { ssr: true })
    .then(() => { transformed = true; });
  try {
    await plugin.transform("export default 2", file("unrelated.js"), { ssr: true });
    assert.equal(transformed, false);
  } finally {
    release();
  }
  await update;
  await render;
  assert.equal(transformed, true);
});

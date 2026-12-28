import { execFile } from "node:child_process";
import { createHash } from "node:crypto";
import { lstat, readdir, readFile } from "node:fs/promises";
import path from "node:path";
import { fileURLToPath } from "node:url";
import MagicString from "magic-string";
import { DEFAULT_CONFIG_FILE, DEFAULT_PATHS, resolveProjectPath as resolveWithin } from "@antepodeum/linguini-project";
import { readEcmascriptProject, validateLocaleLoading, isDynamicMessagePath } from "@antepodeum/linguini-project/ecmascript";
import { sourceOffsets } from "./source-offsets.js";
import { lazyComponents } from "./lazy-components.js";
import { localeBuildConfig } from "./build-target.js";
import { catalogLocale, layoutCatalogs, localePreload } from "./locale-preload.js";
import { frameworkAdapter,validatePageRuntime } from "./framework.js";
import { compilePagePayloads, compilePageBundles, pageMessageIndex } from "./page-payloads.js";
import {
  fileKey, normalizeGraphFileId, normalizeResolvedFileId, resolvePayloadDependency,
  scopedPhysicalModuleId, stripQueryAndHash, toVitePath
} from "./paths.js";
import { validatePluralRuntimes } from "./plural-payloads.js";
import { validateFormTables } from "./form-payloads.js";
export {analyzeDeferredImports} from './import-demand.js';

const DEFAULT_SCHEMA_DIR = DEFAULT_PATHS.schema;
const DEFAULT_LOCALE_DIR = DEFAULT_PATHS.locale;
const DEFAULT_DEBOUNCE_MS = 40;
const MAX_DISCOVERY_DEPTH = 64;
const MAX_DISCOVERED_FILES = 100_000;
const MANIFEST_RELATIVE_PATH = "bundler/manifest.json";
const VIRTUAL_MESSAGE_PREFIX = "virtual:linguini/message/";
const RESOLVED_VIRTUAL_MESSAGE_PREFIX = `\0${VIRTUAL_MESSAGE_PREFIX}`;
const VIRTUAL_LOCALE_PREFIX = "virtual:linguini/locale/";
const RESOLVED_VIRTUAL_LOCALE_PREFIX = `\0${VIRTUAL_LOCALE_PREFIX}`;
const VIRTUAL_LOCALE_INDEX_ID = "virtual:linguini/locale-index";
const RESOLVED_VIRTUAL_LOCALE_INDEX_ID = `\0${VIRTUAL_LOCALE_INDEX_ID}`;
const VIRTUAL_LOCALE_REGISTRY_ID = "virtual:linguini/locale-registry";
const RESOLVED_VIRTUAL_LOCALE_REGISTRY_ID = `\0${VIRTUAL_LOCALE_REGISTRY_ID}`;
const VIRTUAL_SCOPED_LOCALE_REGISTRY_PREFIX = `${VIRTUAL_LOCALE_REGISTRY_ID}/`;
const RESOLVED_VIRTUAL_SCOPED_LOCALE_REGISTRY_PREFIX = `\0${VIRTUAL_SCOPED_LOCALE_REGISTRY_PREFIX}`;

function isLinguiniImport(id) {
  return id === "$linguini" || /^\$linguini\/(?:[\w$-]+\/)*[\w$-]+(?:\.[\w-]+)*$/.test(id);
}

export function linguini(options = {}) {
  const catalogs = layoutCatalogs(options.preloadLocale);
  if (options.localeGroup !== undefined && typeof options.localeGroup !== "function") {
    throw new TypeError("localeGroup must be a function");
  }
  const adapter = frameworkAdapter(options.adapter);
  let viteConfig;
  let projectRoot = process.cwd();
  let layout;
  let ignoreGenerated;
  let previousOutput;
  let linkModule;
  let pendingBuild;
  let buildDirty = false;
  let buildReasons = new Set();
  let watchedFiles = new Set();
  let bundlerManifest;
  const lazy = lazyComponents(
    RESOLVED_VIRTUAL_SCOPED_LOCALE_REGISTRY_PREFIX,
    id => {
      const file = normalizeResolvedFileId(id);
      return file !== undefined && isBundlerApplicationSource(file, layout, adapter);
    }
  );

  async function refreshLayout() {
    const next = await readProjectLayout(projectRoot, options.configFile);
    if (layout && layout.generatedRoot !== next.generatedRoot) {
      // Keep the last working output through failed builds and config retries.
      previousOutput ??= layout.generatedRoot;
    }
    layout = next;
    ignoreGenerated = createGeneratedWatchIgnored(layout.generatedRoot);
    linkModule = options.linkModule === undefined ? undefined : toVitePath(resolveWithin(projectRoot, options.linkModule, "linkModule"));
    return layout;
  }

  async function reloadManifest() {
    const previous = bundlerManifest;
    const group = viteConfig?.build?.lib || viteConfig?.build?.ssr ? undefined : options.localeGroup;
    const next = await readBundlerManifest(layout, adapter, viteConfig?.command === "build", group);
    bundlerManifest = next;
    return { previous, next };
  }

  async function drainBuilds() {
    const previous = bundlerManifest;
    try {
      while (buildDirty) {
        const debounceMs = options.debounceMs ?? DEFAULT_DEBOUNCE_MS;
        if (debounceMs > 0) {
          await delay(debounceMs);
        }
        buildDirty = false;
        const reason = [...buildReasons].sort().join("+") || "source-change";
        buildReasons = new Set();
        try {
          await buildProject(projectRoot, options, reason);
          await reloadManifest();
        } catch (error) {
          if (!buildDirty) {
            throw error;
          }
        }
      }
    } finally {
      pendingBuild = undefined;
    }
    return { previous, next: bundlerManifest };
  }

  function runBuild(reason) {
    buildDirty = true;
    buildReasons.add(reason);
    if (!pendingBuild) {
      pendingBuild = drainBuilds();
    }
    return pendingBuild;
  }

  async function reconcileWatches(server) {
    const nextFiles = new Set(await discoverLinguiniFiles(projectRoot, options.configFile));
    nextFiles.add(path.join(layout.generatedRoot, MANIFEST_RELATIVE_PATH));
    for (const application of bundlerManifest?.applicationFiles ?? []) {
      nextFiles.add(application);
    }
    for (const sourceRoot of layout.bundlerSourceRoots) {
      nextFiles.add(sourceRoot);
    }
    const removed = [...watchedFiles].filter((file) => !nextFiles.has(file));
    const added = [...nextFiles].filter((file) => !watchedFiles.has(file));
    if (removed.length > 0 && typeof server.watcher.unwatch === "function") {
      await server.watcher.unwatch(removed);
    }
    if (added.length > 0) {
      server.watcher.add(added);
    }
    watchedFiles = nextFiles;
  }

  function invalidateBroad(server, previous, next, timestamp = Date.now()) {
    const generatedRoots = new Set([
      layout?.generatedRoot,
      previousOutput,
      previous?.generatedRoot,
      next?.generatedRoot
    ]);
    const applicationFiles = new Set([
      ...(previous?.applicationsByFile.keys() ?? []),
      ...(next?.applicationsByFile.keys() ?? [])
    ]);
    const modules = invalidateMatchingModules(server, timestamp, (id) => {
      if (
        id.startsWith(RESOLVED_VIRTUAL_MESSAGE_PREFIX) ||
        id.startsWith(RESOLVED_VIRTUAL_LOCALE_PREFIX) ||
        id === RESOLVED_VIRTUAL_LOCALE_INDEX_ID ||
        id === RESOLVED_VIRTUAL_LOCALE_REGISTRY_ID ||
        id.startsWith(RESOLVED_VIRTUAL_SCOPED_LOCALE_REGISTRY_PREFIX)
      ) {
        return true;
      }
      if (
        [...generatedRoots].some(
          (generatedRoot) =>
            generatedRoot && isGeneratedModule(id, generatedRoot, options)
        )
      ) {
        return true;
      }
      const file = normalizeGraphFileId(id);
      return file !== undefined && applicationFiles.has(file);
    });
    previousOutput = undefined;
    return modules;
  }

  function invalidateDelta(server, transition, changedFile, timestamp, forceBroad = false) {
    const { previous, next } = transition;
    if (
      forceBroad || previousOutput ||
      !previous ||
      !next ||
      manifestContractFingerprint(previous) !== manifestContractFingerprint(next)
    ) {
      return invalidateBroad(server, previous, next, timestamp);
    }
    const delta = manifestDelta(previous, next, changedFile);
    const virtualIds = new Set(
      [...delta.messages].map((message) => `\0${virtualMessageId(message)}`)
    );
    for (const locale of delta.locales) {
      virtualIds.add(`\0${virtualLocaleId(locale)}`);
    }
    if (delta.messages.size > 0 || delta.locales.size > 0) {
      virtualIds.add(RESOLVED_VIRTUAL_LOCALE_REGISTRY_ID);
    }
    const invalidateScopedVirtuals =
      delta.messages.size > 0 ||
      delta.locales.size > 0 ||
      delta.applicationFiles.size > 0;
    return invalidateMatchingModules(server, timestamp, (id) => {
      if (virtualIds.has(id)) {
        return true;
      }
      if (invalidateScopedVirtuals && isResolvedScopedVirtualId(id)) {
        return true;
      }
      const file = normalizeGraphFileId(id);
      return (
        file !== undefined &&
        (delta.physicalFiles.has(file) || delta.applicationFiles.has(file))
      );
    });
  }

  function invalidateMatchingModules(server, timestamp, matches) {
    const invalidated = new Set();
    const moduleMap = server.moduleGraph.idToModuleMap;
    const seenModules = new Set();
    const modules = [...(moduleMap?.values?.() ?? [])]
      .filter((module) => module.id && matches(module.id))
      .sort((left, right) => comparePaths(left.id, right.id))
      .filter((module) => {
        if (seenModules.has(module)) {
          return false;
        }
        seenModules.add(module);
        return true;
      });
    for (const module of modules) {
      server.moduleGraph.invalidateModule(module, invalidated, timestamp, true);
      invalidated.add(module);
    }
    return modules;
  }

  async function rebuildForFile(file, server, reason, timestamp) {
    const absolute = path.resolve(file);
    const previousLayout = layout ?? (await refreshLayout());
    const manifestPath = path.join(previousLayout.generatedRoot, MANIFEST_RELATIVE_PATH);
    if (absolute === manifestPath) {
      const transition = await reloadManifest();
      await reconcileWatches(server);
      const modules = invalidateDelta(server, transition, undefined, timestamp);
      server.ws.send({
        type: "custom",
        event: "linguini:update",
        data: { file: absolute, reason: "manifest-change" }
      });
      return {
        kind: "manifest",
        modules,
        propagate: Boolean(transition.previous || transition.next)
      };
    }
    // The shared watcher drops deleted paths itself. Calling unwatch on them
    // also ignores future additions at those paths, including restored files.
    let wasWatched = watchedFiles.has(absolute);
    if (reason === "source-removed") {
      watchedFiles.delete(absolute);
    } else if (reason === "source-directory-removed") {
      for (const watched of watchedFiles) {
        if (isWithin(absolute, watched)) {
          watchedFiles.delete(watched);
          wasWatched = true;
        }
      }
    }
    const wasApplication =
      bundlerManifest?.applicationsByFile.has(fileKey(absolute)) ||
      isBundlerApplicationSource(absolute, previousLayout, adapter);
    const relevant =
      wasWatched ||
      wasApplication ||
      isLinguiniSource(absolute, projectRoot, options.configFile, previousLayout);
    if (!relevant) {
      return undefined;
    }

    const configChanged = absolute === previousLayout.configPath;
    // Chokidar can deliver child unlinks after unlinkDir has already rebuilt
    // the whole directory. A missing input then has no further effect.
    if (reason === "source-removed" && !wasWatched && !configChanged && !wasApplication) {
      return undefined;
    }
    if (configChanged || reason !== "hot-update") {
      await refreshLayout();
    }
    // Remember new sources even if their first build fails. Removing an
    // invalid file must trigger a new build and clear the error overlay.
    if (reason === "source-added" && !wasWatched) {
      server.watcher.add([absolute]);
      watchedFiles.add(absolute);
    }
    const transition = await runBuild(reason);
    await reconcileWatches(server);
    const modules = invalidateDelta(
      server,
      transition,
      absolute,
      timestamp,
      configChanged
    );
    server.ws.send({
      type: "custom",
      event: "linguini:update",
      data: { file: absolute, reason }
    });
    return {
      kind: wasApplication ? "application" : "source",
      modules,
      propagate: Boolean(transition.previous || transition.next)
    };
  }

  function registerWatcher(server, event, reason) {
    server.watcher.on(event, async (file) => {
      try {
        const rebuilt = await rebuildForFile(file, server, reason, Date.now());
        if (rebuilt?.modules.length > 0) {
          await propagateWatcherModules(server, rebuilt.modules);
        }
        return rebuilt;
      } catch (error) {
        sendViteError(server, error, file);
        return false;
      }
    });
  }

  return {
    name: "vite-plugin-linguini",
    api: {
      compilePages(context, pages, output = {}) {
        return compilePagePayloads(context, pages, bundlerManifest, {
          ...viteConfig, analysisModule:adapter.pageMessages?.analysisModule, build: { ...viteConfig.build, ...output }
        });
      },
      compilePageBundles(context,pages,output = {}) {
        const {deferredVariants,deferredRemainders,...buildOutput} = output;
        if (deferredVariants !== undefined && typeof deferredVariants !== 'boolean') {
          throw new TypeError('Linguini deferredVariants must be a boolean');
        }
        if (deferredRemainders !== undefined && typeof deferredRemainders !== 'boolean') {
          throw new TypeError('Linguini deferredRemainders must be a boolean');
        }
        return compilePageBundles(context,pages,bundlerManifest,{
          ...viteConfig,deferredVariants,deferredRemainders,analysisModule:adapter.pageMessages?.analysisModule,build:{...viteConfig.build,...buildOutput}
        });
      }
    },
    enforce: "pre",
    transformIndexHtml: options.preloadLocale && {
      order: "post",
      handler(_html, context) {
        return localePreload(context, viteConfig, id => {
          if (id?.startsWith(RESOLVED_VIRTUAL_LOCALE_PREFIX)) {
            if (adapter.awaitLocaleInScope) return;
            return decodeScopedVirtualParts(id.slice(RESOLVED_VIRTUAL_LOCALE_PREFIX.length), "locale").value;
          }
          if (catalogs) return catalogLocale(layout.generatedRoot, catalogs, id);
        });
      }
    },
    async config(config) {
      const root = path.resolve(options.root ?? config.root ?? process.cwd());
      const projectLayout = await readProjectLayout(root, options.configFile);
      ignoreGenerated = createGeneratedWatchIgnored(projectLayout.generatedRoot);
      return {
        ...(adapter.localeHelper === undefined || adapter.pageMessages
          ? {}
          : localeBuildConfig(projectLayout.localeLoading, config.build)),
        server: {
          watch: {
            // Keep this as an array so Vite's normal config merge composes it
            // with user and framework-provided ignored matchers.
            ignored: [(file) => ignoreGenerated(file)]
          }
        }
      };
    },
    async configResolved(config) {
      viteConfig = config;
      projectRoot = path.resolve(options.root ?? config.root ?? process.cwd());
      await refreshLayout();
    },
    async buildStart() {
      if (!viteConfig) {
        projectRoot = path.resolve(options.root ?? process.cwd());
        await refreshLayout();
      }
      if (options.buildOnStart ?? true) {
        await runBuild("build-start");
      } else {
        await reloadManifest();
      }
      const files = await discoverLinguiniFiles(projectRoot, options.configFile);
      files.push(path.join(layout.generatedRoot, MANIFEST_RELATIVE_PATH));
      files.push(...(bundlerManifest?.applicationFiles ?? []));
      files.push(...layout.bundlerSourceRoots);
      for (const file of files) {
        this.addWatchFile(file);
      }
    },
    async configureServer(server) {
      await refreshLayout();
      await reconcileWatches(server);
      registerWatcher(server, "add", "source-added");
      registerWatcher(server, "unlink", "source-removed");
      registerWatcher(server, "unlinkDir", "source-directory-removed");
    },
    async handleHotUpdate(ctx) {
      try {
        const rebuilt = await rebuildForFile(
          ctx.file,
          ctx.server,
          "hot-update",
          ctx.timestamp
        );
        if (!rebuilt || rebuilt.kind === "application") {
          return undefined;
        }
        return rebuilt.propagate ? rebuilt.modules : [];
      } catch (error) {
        sendViteError(ctx.server, error, ctx.file);
        return [];
      }
    },
    async resolveId(id, importer) {
      if (lazy.has(id)) return `\0${id}`;
      // Read the live layout so changing targets.ts.out also moves the alias.
      if (layout && isLinguiniImport(id)) {
        const file = id === "$linguini" ? adapter.entry : id.slice("$linguini/".length);
        return this.resolve(toVitePath(path.resolve(layout.generatedRoot, file)), importer, { skipSelf: true });
      }
      const dependency = await resolvePayloadDependency(id, importer, layout?.generatedRoot,
        (source, parent) => this.resolve(source, parent, { skipSelf: true }));
      if (dependency) return dependency;
      if (id === VIRTUAL_LOCALE_INDEX_ID) return RESOLVED_VIRTUAL_LOCALE_INDEX_ID;
      if (id === VIRTUAL_LOCALE_REGISTRY_ID) {
        return RESOLVED_VIRTUAL_LOCALE_REGISTRY_ID;
      }
      if (id.startsWith(VIRTUAL_SCOPED_LOCALE_REGISTRY_PREFIX)) {
        decodeScopeId(id.slice(VIRTUAL_SCOPED_LOCALE_REGISTRY_PREFIX.length));
        return `\0${id}`;
      }
      if (id.startsWith(VIRTUAL_LOCALE_PREFIX)) {
        decodeScopedVirtualParts(id.slice(VIRTUAL_LOCALE_PREFIX.length), "locale");
        return `\0${id}`;
      }
      if (!id.startsWith(VIRTUAL_MESSAGE_PREFIX)) {
        return undefined;
      }
      decodeScopedVirtualParts(id.slice(VIRTUAL_MESSAGE_PREFIX.length), "message");
      return `\0${id}`;
    },
    load(id, options) {
      if (id.startsWith("\0") && lazy.has(id.slice(1))) return lazy.load(this, id.slice(1));
      if (
        !id.startsWith(RESOLVED_VIRTUAL_MESSAGE_PREFIX) &&
        id !== RESOLVED_VIRTUAL_LOCALE_INDEX_ID &&
        id !== RESOLVED_VIRTUAL_LOCALE_REGISTRY_ID &&
        !id.startsWith(RESOLVED_VIRTUAL_SCOPED_LOCALE_REGISTRY_PREFIX) &&
        !id.startsWith(RESOLVED_VIRTUAL_LOCALE_PREFIX)
      ) {
        return undefined;
      }
      if (!bundlerManifest) {
        throw new Error("Linguini bundler manifest v1 is required for virtual messages");
      }
      if (id === RESOLVED_VIRTUAL_LOCALE_INDEX_ID) return renderLocaleIndex(bundlerManifest);
      if (id.startsWith(RESOLVED_VIRTUAL_LOCALE_PREFIX)) {
        const { scope, value: locale } = decodeScopedVirtualParts(
          id.slice(RESOLVED_VIRTUAL_LOCALE_PREFIX.length),
          "locale"
        );
        return renderVirtualLocaleModule(bundlerManifest, locale, scope);
      }
      if (id === RESOLVED_VIRTUAL_LOCALE_REGISTRY_ID) {
        return renderVirtualLocaleRegistryModule(bundlerManifest);
      }
      if (id.startsWith(RESOLVED_VIRTUAL_SCOPED_LOCALE_REGISTRY_PREFIX)) {
        const scope = id.slice(RESOLVED_VIRTUAL_SCOPED_LOCALE_REGISTRY_PREFIX.length);
        decodeScopeId(scope);
        messagesForScope(bundlerManifest, scope);
        const observer = bundlerManifest.effectiveLocales.length > 1 ? adapter.localeObserver : undefined;
        return renderVirtualLocaleRegistryModule(bundlerManifest, scope, observer, adapter.awaitLocaleInScope);
      }
      const { scope, value: message } = decodeScopedVirtualParts(
        id.slice(RESOLVED_VIRTUAL_MESSAGE_PREFIX.length),
        "message"
      );
      if (scope && !messagesForScope(bundlerManifest, scope).has(message)) {
        throw new Error(`Linguini application scope ${scope} does not use message ${message}`);
      }
      const dynamicClient = shouldUseDynamicLocaleLoading(this,options);
      const pageMessages = viteConfig?.command === 'build' ? adapter.pageMessages : undefined;
      if (dynamicClient && pageMessages?.resolve) {
        return Promise.resolve(pageMessages.resolve(message)).then(runtime => renderVirtualMessageModule(
          bundlerManifest,message,dynamicClient,scope,
          runtime === null && bundlerManifest.inlineSingleLocale ? null : validatePageRuntime(runtime)
        ));
      }
      return renderVirtualMessageModule(
        bundlerManifest,
        message,
        dynamicClient,
        scope,
        pageMessages
      );
    },
    async transform(code, id, transformOptions) {
      if (!isRawApplicationModule(id, adapter)) return undefined;
      const file = normalizeResolvedFileId(id);
      // SSR can request the edited file during the watcher's debounce or build.
      // Its reference offsets must come from the same revision as the source.
      if (pendingBuild && viteConfig?.command === "serve" && file &&
          isBundlerApplicationSource(file, layout, adapter)) {
        await pendingBuild;
      }
      if (!bundlerManifest) return undefined;
      if (adapter.entrySideEffects === false
        && file === fileKey(path.resolve(layout.generatedRoot, adapter.entry))) {
        return {code,moduleSideEffects:false};
      }
      const application = bundlerManifest.applicationsByFile.get(file);
      const dynamic = shouldUseDynamicLocaleLoading(this, transformOptions);
      let edits;
      if (dynamic && viteConfig?.command === "build" && adapter.lazyImports && !adapter.pageMessages && !adapter.awaitLocaleInScope
        && bundlerManifest.localeLoading === "dynamic" && !bundlerManifest.inlineSingleLocale
        && isBundlerApplicationSource(file, layout, adapter)) {
        edits = await lazy.rewrite(this, code, id, adapter.lazyImports(code, file), layout.projectRoot);
      }
      if (!application) {
        if (linkModule !== undefined) {
          return transformStaticLinks(code, id, layout.generatedRoot, adapter, linkModule, edits);
        }
        return edits && transformedSource(edits, id);
      }
      return transformApplication.call(
        this,
        code,
        id,
        application,
        bundlerManifest,
        layout.generatedRoot,
        dynamic,
        linkModule,
        adapter,
        viteConfig?.command === "build",
        edits
      );
    }
  };
}

export default linguini;

export async function discoverLinguiniFiles(root, configFile = DEFAULT_CONFIG_FILE) {
  const layout = await readProjectLayout(root, configFile);
  const files = [];
  if (layout.configExists) {
    files.push(layout.configPath);
  }
  files.push(...(await collectFiles(layout.schemaRoot, ".lgs")));
  files.push(...(await collectFiles(layout.localeRoot, ".lgl")));
  return [...new Set(files)].sort(comparePaths);
}

export async function readProjectLayout(root, configFile = DEFAULT_CONFIG_FILE) {
  return readEcmascriptProject(root, configFile);
}

export function isLinguiniSource(
  file,
  root = process.cwd(),
  configFile = DEFAULT_CONFIG_FILE,
  projectLayout
) {
  const projectRoot = path.resolve(root);
  const absolute = path.resolve(file);
  const configPath =
    projectLayout?.configPath ?? resolveWithin(projectRoot, configFile, "config file");
  const schemaRoot =
    projectLayout?.schemaRoot ?? path.resolve(projectRoot, DEFAULT_SCHEMA_DIR);
  const localeRoot =
    projectLayout?.localeRoot ?? path.resolve(projectRoot, DEFAULT_LOCALE_DIR);

  return (
    absolute === configPath ||
    (absolute.endsWith(".lgs") && isWithin(schemaRoot, absolute)) ||
    (absolute.endsWith(".lgl") && isWithin(localeRoot, absolute))
  );
}

async function buildProject(root, options, reason) {
  if (options.build) {
    await options.build({ root, reason });
    return;
  }
  const command = options.command ?? "linguini";
  const args = [...(options.args ?? ["build"])];
  await execFilePromise(command, args, { cwd: root });
}

function execFilePromise(command, args, options) {
  return new Promise((resolve, reject) => {
    const child = execFile(command, args, options, (error, stdout, stderr) => {
      if (error) {
        error.message = [error.message, stderr.trim(), stdout.trim()].filter(Boolean).join("\n");
        reject(error);
      } else {
        resolve({ stdout, stderr });
      }
    });
    child.stdin?.on("error", error => { if (error.code !== "EPIPE") reject(error); });
    child.stdin?.end();
  });
}

async function collectFiles(root, extension) {
  const files = [];
  const pending = [{ directory: root, depth: 0 }];
  while (pending.length > 0) {
    const { directory, depth } = pending.pop();
    if (depth > MAX_DISCOVERY_DEPTH) {
      throw new Error(`Linguini source discovery exceeded depth ${MAX_DISCOVERY_DEPTH}`);
    }
    let entries;
    try {
      const metadata = await lstat(directory);
      if (!metadata.isDirectory() || metadata.isSymbolicLink()) {
        continue;
      }
      entries = await readdir(directory, { withFileTypes: true });
    } catch (error) {
      if (error?.code === "ENOENT") {
        continue;
      }
      throw withContext(error, `cannot discover Linguini sources below ${directory}`);
    }

    entries.sort((left, right) => comparePaths(left.name, right.name));
    for (const entry of entries) {
      const entryPath = path.join(directory, entry.name);
      if (entry.isSymbolicLink()) {
        continue;
      }
      if (entry.isDirectory()) {
        pending.push({ directory: entryPath, depth: depth + 1 });
      } else if (entry.isFile() && entry.name.endsWith(extension)) {
        files.push(entryPath);
        if (files.length > MAX_DISCOVERED_FILES) {
          throw new Error(
            `Linguini source discovery exceeded ${MAX_DISCOVERED_FILES} files`
          );
        }
      }
    }
  }
  return files;
}

function isGeneratedModule(id, generatedRoot, options) {
  if (id.startsWith("virtual:linguini/") || id.startsWith("\0virtual:linguini/")) {
    return true;
  }
  const patterns = options.generatedModulePatterns;
  if (patterns?.some((pattern) => id.includes(pattern))) {
    return true;
  }
  if (!generatedRoot || id.includes("\0")) {
    return false;
  }
  const file = normalizeGraphFileId(id);
  return file !== undefined && isWithin(generatedRoot, file);
}

function createGeneratedWatchIgnored(generatedRoot) {
  const manifestPath = path.join(generatedRoot, MANIFEST_RELATIVE_PATH);
  const bundlerRoot = path.dirname(manifestPath);
  const transactionParent = path.dirname(generatedRoot);
  return (file) => {
    if (typeof file !== "string") {
      return false;
    }
    const absolute = path.resolve(file);
    if (
      absolute === generatedRoot ||
      absolute === bundlerRoot ||
      absolute === manifestPath
    ) {
      return false;
    }
    if (isWithin(generatedRoot, absolute)) {
      return true;
    }
    const relativeToTransactionParent = path.relative(transactionParent, absolute);
    const [directory] = relativeToTransactionParent.split(path.sep);
    return directory.startsWith(".linguini-transaction-");
  };
}

function sendViteError(server, error, file) {
  const message = error instanceof Error ? error.message : String(error);
  const stack = error instanceof Error ? error.stack : undefined;
  server.ws.send({
    type: "error",
    err: {
      message: file ? `${message}\nLinguini source: ${file}` : message,
      stack,
      plugin: "vite-plugin-linguini",
      id: file
    }
  });
}

async function propagateWatcherModules(server, modules) {
  const reloadModule =
    (typeof server.reloadModule === "function" && server.reloadModule.bind(server)) ||
    (typeof server.environments?.client?.reloadModule === "function" &&
      server.environments.client.reloadModule.bind(server.environments.client));
  if (!reloadModule) {
    server.ws.send({ type: "full-reload", path: "*" });
    return;
  }
  const seen = new Set();
  const ordered = [...modules]
    .filter((module) => {
      if (seen.has(module)) {
        return false;
      }
      seen.add(module);
      return true;
    })
    .sort((left, right) => comparePaths(left.id ?? "", right.id ?? ""));
  for (const module of ordered) {
    await reloadModule(module);
  }
}

function isWithin(root, candidate) {
  const relative = path.relative(root, candidate);
  return relative === "" || (!relative.startsWith(`..${path.sep}`) && relative !== ".." && !path.isAbsolute(relative));
}

function comparePaths(left, right) {
  return left.replaceAll("\\", "/").localeCompare(right.replaceAll("\\", "/"), "en");
}

async function readBundlerManifest(layout, adapter, build, localeGroup) {
  if (!layout.bundlerEnabled) {
    return undefined;
  }
  const manifestPath = path.join(layout.generatedRoot, MANIFEST_RELATIVE_PATH);
  let source;
  try {
    source = await readFile(manifestPath, "utf8");
  } catch (error) {
    if (error?.code === "ENOENT") {
      return undefined;
    }
    throw withContext(error, `cannot read Linguini bundler manifest ${manifestPath}`);
  }
  let raw;
  try {
    raw = JSON.parse(source);
  } catch (error) {
    throw withContext(error, `cannot parse Linguini bundler manifest ${manifestPath}`);
  }
  if (!isRecord(raw) || !Number.isInteger(raw.version)) {
    throw new Error(`Linguini bundler manifest ${manifestPath} has no integer version`);
  }
  if (raw.version !== 1) {
    throw new Error(`unsupported Linguini bundler manifest version ${raw.version}`);
  }
  return validateManifest(raw, layout, manifestPath, adapter, build, localeGroup);
}

function validateManifest(raw, layout, manifestPath, adapter, build, localeGroup) {
  const context = `Linguini bundler manifest ${manifestPath}`;
  const localeLoading = validateLocaleLoading(raw.locale_loading, `${context}.locale_loading`);
  if (layout.localeLoading !== localeLoading) {
    throw new Error(
      `${context}.locale_loading ${localeLoading} does not match config targets.ts.bundler.locale_loading ${layout.localeLoading}`
    );
  }
  const baseLocale = requireString(raw.base_locale, `${context}.base_locale`);
  const configuredLocales = requireStringArray(
    raw.configured_locales,
    `${context}.configured_locales`
  );
  const effectiveLocales = requireStringArray(
    raw.effective_locales,
    `${context}.effective_locales`
  );
  if (!effectiveLocales.includes(baseLocale)) {
    throw new Error(`${context}.effective_locales must contain base locale ${baseLocale}`);
  }
  if (new Set(configuredLocales).size !== configuredLocales.length || new Set(effectiveLocales).size !== effectiveLocales.length) {
    throw new Error(`${context} locale arrays must not contain duplicates`);
  }
  if (!Array.isArray(raw.sources)) {
    throw new Error(`${context}.sources must be an array`);
  }
  const sourceIds = new Set();
  const sourceIdsByFile = new Map();
  for (const [index, source] of raw.sources.entries()) {
    if (!isRecord(source) || !isNonnegativeInteger(source.id)) {
      throw new Error(`${context}.sources.${index} must contain an integer id`);
    }
    const sourcePath = validatePortableRelativePath(
      source.path,
      `${context}.sources.${index}.path`
    );
    const key = fileKey(resolveProjectPath(layout.projectRoot, sourcePath, `${context}.sources.${index}.path`));
    if (sourceIds.has(source.id) || sourceIdsByFile.has(key)) {
      throw new Error(`${context}.sources must have unique ids and paths`);
    }
    sourceIds.add(source.id);
    sourceIdsByFile.set(key, source.id);
  }
  const messageRuntimes = validateMessageRuntimes(
    raw.message_runtimes,
    effectiveLocales,
    sourceIds,
    layout,
    context
  );
  const messageSemantics = validateMessageSemantics(
    raw.message_semantics,
    effectiveLocales,
    sourceIds,
    layout,
    context
  );
  if (!isRecord(raw.runtime_helpers)) {
    throw new Error(`${context}.runtime_helpers must be an object`);
  }
  const localeHelper = adapter.localeHelper === undefined
    ? undefined
    : validateRuntimeHelper(
        raw.runtime_helpers[adapter.localeHelper],
        `runtime_helpers.${adapter.localeHelper}`,
        layout.generatedRoot,
        context
      );
  const effectsHelper =
    adapter.effectsHelper === undefined || raw.runtime_helpers[adapter.effectsHelper] === undefined
      ? undefined
      : validateRuntimeHelper(
          raw.runtime_helpers[adapter.effectsHelper],
          `runtime_helpers.${adapter.effectsHelper}`,
          layout.generatedRoot,
          context
        );
  if (!isRecord(raw.messages)) {
    throw new Error(`${context}.messages must be an object`);
  }
  const messages = new Map();
  for (const [canonical, rawMessage] of Object.entries(raw.messages)) {
    if (!canonical || !isRecord(rawMessage) || !isNonnegativeInteger(rawMessage.arity)) {
      throw new Error(`${context}.messages.${canonical} has invalid arity or shape`);
    }
    if (!isRecord(rawMessage.locales) || Object.keys(rawMessage.locales).length === 0) {
      throw new Error(`${context}.messages.${canonical}.locales must be non-empty`);
    }
    const locales = new Map();
    for (const [locale, rawLocale] of Object.entries(rawMessage.locales)) {
      if (!effectiveLocales.includes(locale) || !isRecord(rawLocale)) {
        throw new Error(`${context}.messages.${canonical}.locales.${locale} is invalid`);
      }
      const module = resolveGeneratedPath(
        layout.generatedRoot,
        rawLocale.module,
        `${context}.messages.${canonical}.locales.${locale}.module`
      );
      if (
        !Array.isArray(rawLocale.source_ids) ||
        !rawLocale.source_ids.every(
          (sourceId) => isNonnegativeInteger(sourceId) && sourceIds.has(sourceId)
        )
      ) {
        throw new Error(
          `${context}.messages.${canonical}.locales.${locale}.source_ids must be integers`
        );
      }
      locales.set(locale, { module, sourceIds: [...rawLocale.source_ids] });
    }
    if (!locales.has(baseLocale)) {
      throw new Error(`${context}.messages.${canonical} has no base-locale module`);
    }
    messages.set(canonical, { arity: rawMessage.arity, locales });
  }
  const pluralRuntimes = validatePluralRuntimes(raw.plural_runtimes, {
    messages,
    runtimes: messageRuntimes,
    resolvePath: (value, field) => resolveGeneratedPath(layout.generatedRoot, value, field),
    context,
  });
  const formTables = validateFormTables(raw.form_tables, {
    messages, semantics: messageSemantics, context,
    resolvePath: (value, field) => resolveGeneratedPath(layout.generatedRoot, value, field)
  });
  if (!isRecord(raw.applications)) {
    throw new Error(`${context}.applications must be an object`);
  }
  const applicationsByFile = new Map();
  const applicationFiles = [];
  const applicationSourceIds = new Set();
  const applicationScopes = new Map();
  for (const [relative, rawApplication] of Object.entries(raw.applications)) {
    const file = resolveProjectPath(layout.projectRoot, relative, `${context}.applications`);
    const application = validateApplication(
      rawApplication,
      relative,
      context,
      messages,
      adapter
    );
    if (applicationSourceIds.has(rawApplication.source_id)) {
      throw new Error(`${context}.applications has duplicate source_id ${rawApplication.source_id}`);
    }
    const scope = applicationScopeId(application);
    const key = fileKey(file);
    if (applicationScopes.has(scope) || applicationsByFile.has(key)) {
      throw new Error(`${context}.applications has duplicate normalized path ${relative}`);
    }
    applicationSourceIds.add(rawApplication.source_id);
    applicationScopes.set(scope, messageSlots(application));
    applicationsByFile.set(key, application);
    applicationFiles.push(file);
  }
  const groupedScopes = build && localeLoading === "dynamic" && localeGroup && localeHelper && !adapter.pageMessages
    ? groupLocaleScopes(applicationScopes, localeGroup)
    : new Map();
  return Object.freeze({
    applicationScopes,
    groupedScopes,
    version: raw.version,
    localeLoading,
    manifestPath,
    generatedRoot: layout.generatedRoot,
    baseLocale,
    configuredLocales,
    effectiveLocales,
    inlineSingleLocale: build && adapter.inlineSingleLocale === true && effectiveLocales.length === 1,
    localeHelper,
    effectsHelper,
    sourceIdsByFile,
    messageRuntimes,
    pluralRuntimes,
    formTables,
    messageSemantics,
    messages,
    applicationsByFile,
    applicationFiles: Object.freeze(applicationFiles.sort(comparePaths))
  });
}

function validateRuntimeHelper(raw, field, generatedRoot, context) {
  if (!isRecord(raw)) {
    throw new Error(`${context}.${field} must be an object`);
  }
  const logicalImport = requireString(raw.import, `${context}.${field}.import`);
  const file = resolveGeneratedPath(generatedRoot, raw.file, `${context}.${field}.file`);
  return Object.freeze({ logicalImport, file });
}

function validateMessageRuntimes(raw, effectiveLocales, sourceIds, layout, context) {
  const field = `${context}.message_runtimes`;
  if (!isRecord(raw)) {
    throw new Error(`${field} must be an object`);
  }
  const runtimeLocales = Object.keys(raw);
  const expectedLocales = new Set(effectiveLocales);
  if (
    runtimeLocales.length !== expectedLocales.size ||
    runtimeLocales.some((locale) => !expectedLocales.has(locale))
  ) {
    throw new Error(`${field} must contain exactly one entry for every effective locale`);
  }
  const runtimes = new Map();
  const runtimeModules = new Set();
  for (const locale of effectiveLocales) {
    const entry = raw[locale];
    const entryField = `${field}.${locale}`;
    if (!isRecord(entry)) {
      throw new Error(`${entryField} must be an object`);
    }
    const module = resolveGeneratedPath(
      layout.generatedRoot,
      entry.module,
      `${entryField}.module`
    );
    if (runtimeModules.has(module)) {
      throw new Error(`${field} must have unique module paths`);
    }
    runtimeModules.add(module);
    if (!Array.isArray(entry.source_ids)) {
      throw new Error(`${entryField}.source_ids must be an array of source ids`);
    }
    const ids = entry.source_ids.map((sourceId, index) => {
      if (!isNonnegativeInteger(sourceId) || !sourceIds.has(sourceId)) {
        throw new Error(
          `${entryField}.source_ids.${index} must be an integer id from sources`
        );
      }
      return sourceId;
    });
    if (new Set(ids).size !== ids.length) {
      throw new Error(`${entryField}.source_ids must contain unique source ids`);
    }
    runtimes.set(locale, Object.freeze({ module, sourceIds: Object.freeze(ids) }));
  }
  return runtimes;
}

function validateMessageSemantics(raw, effectiveLocales, sourceIds, layout, context) {
  const field = `${context}.message_semantics`;
  if (!Array.isArray(raw)) {
    throw new Error(`${field} must be an array`);
  }
  const semantics = new Map();
  const semanticModules = new Set();
  const kinds = new Set(["enum", "variable", "form", "function"]);
  for (const [index, entry] of raw.entries()) {
    const entryField = `${field}.${index}`;
    if (!isRecord(entry)) {
      throw new Error(`${entryField} must be an object`);
    }
    const keys = Object.keys(entry).sort();
    if (
      keys.length !== 5 ||
      keys.some((key, keyIndex) =>
        key !== ["kind", "locale", "module", "name", "source_ids"].sort()[keyIndex]
      )
    ) {
      throw new Error(
        `${entryField} must contain exactly locale, kind, name, module, and source_ids`
      );
    }
    const locale = requireString(entry.locale, `${entryField}.locale`);
    if (!effectiveLocales.includes(locale)) {
      throw new Error(`${entryField}.locale must be an effective locale`);
    }
    const kind = requireString(entry.kind, `${entryField}.kind`);
    if (!kinds.has(kind)) {
      throw new Error(`${entryField}.kind must be enum, variable, form, or function`);
    }
    const name = requireString(entry.name, `${entryField}.name`);
    const module = resolveGeneratedPath(
      layout.generatedRoot,
      entry.module,
      `${entryField}.module`
    );
    if (semanticModules.has(module)) {
      throw new Error(`${field} must have unique module paths`);
    }
    semanticModules.add(module);
    if (!Array.isArray(entry.source_ids)) {
      throw new Error(`${entryField}.source_ids must be an array of source ids`);
    }
    const sourceIdsForEntry = entry.source_ids.map((sourceId, sourceIndex) => {
      if (!isNonnegativeInteger(sourceId) || !sourceIds.has(sourceId)) {
        throw new Error(
          `${entryField}.source_ids.${sourceIndex} must be an integer id from sources`
        );
      }
      return sourceId;
    });
    if (new Set(sourceIdsForEntry).size !== sourceIdsForEntry.length) {
      throw new Error(`${entryField}.source_ids must contain unique source ids`);
    }
    const key = `${locale}\u0000${kind}\u0000${name}`;
    if (semantics.has(key)) {
      throw new Error(`${field} must have unique locale, kind, and name descriptors`);
    }
    semantics.set(
      key,
      Object.freeze({
        locale,
        kind,
        name,
        module,
        sourceIds: Object.freeze(sourceIdsForEntry)
      })
    );
  }
  return semantics;
}

function matchesImportedSymbol(binding, symbol) {
  return typeof symbol === "string" && symbol.length > 0 && symbol !== "*" &&
    (binding.imported === "*" || symbol === binding.imported);
}

function validateApplication(raw, relative, context, messages, adapter) {
  const field = `${context}.applications.${relative}`;
  if (
    !isRecord(raw) ||
    !isNonnegativeInteger(raw.source_id) ||
    !isNonnegativeInteger(raw.byte_length) ||
    typeof raw.sha256 !== "string" ||
    !/^[0-9a-f]{64}$/.test(raw.sha256) ||
    !Array.isArray(raw.references) ||
    !Array.isArray(raw.imports) ||
    !Array.isArray(raw.dynamic_references) ||
    !Array.isArray(raw.unresolved) ||
    !Array.isArray(raw.analysis_dynamic_prefixes) ||
    !raw.analysis_dynamic_prefixes.every((value) => typeof value === "string")
  ) {
    throw new Error(`${field} has invalid structural fields`);
  }
  const imports = new Map();
  for (const item of raw.imports) {
    if (!isRecord(item)) {
      throw new Error(`${field}.imports entries must be objects`);
    }
    const bindingId = requireString(item.binding_id, `${field}.imports.binding_id`);
    if (imports.has(bindingId)) {
      throw new Error(`${field}.imports has duplicate binding ${bindingId}`);
    }
    if (typeof item.transformable !== "boolean") {
      throw new Error(`${field}.imports.${bindingId}.transformable must be boolean`);
    }
    const binding = {
      bindingId,
      moduleSpecifier: requireString(
        item.module_specifier,
        `${field}.imports.${bindingId}.module_specifier`
      ),
      imported: requireString(item.imported, `${field}.imports.${bindingId}.imported`),
      local: requireString(item.local, `${field}.imports.${bindingId}.local`),
      retainImport: item.retain_import === undefined && item.imported !== "*"
        ? false
        : requireBoolean(item.retain_import, `${field}.imports.${bindingId}.retain_import`),
      declarationStart: requireOffset(item.declaration_start, `${field}.imports.declaration_start`),
      declarationEnd: requireOffset(item.declaration_end, `${field}.imports.declaration_end`),
      itemStart: requireOffset(item.item_start, `${field}.imports.item_start`),
      itemEnd: requireOffset(item.item_end, `${field}.imports.item_end`),
      removalStart: requireOffset(item.removal_start, `${field}.imports.removal_start`),
      removalEnd: requireOffset(item.removal_end, `${field}.imports.removal_end`),
      moduleSpecifierStart: requireOffset(
        item.module_specifier_start,
        `${field}.imports.module_specifier_start`
      ),
      moduleSpecifierEnd: requireOffset(
        item.module_specifier_end,
        `${field}.imports.module_specifier_end`
      ),
      importedStart: requireOffset(item.imported_start, `${field}.imports.imported_start`),
      importedEnd: requireOffset(item.imported_end, `${field}.imports.imported_end`),
      localStart: requireOffset(item.local_start, `${field}.imports.local_start`),
      localEnd: requireOffset(item.local_end, `${field}.imports.local_end`),
      analyzerTrackedUsesOnly: requireBoolean(
        item.analyzer_tracked_uses_only,
        `${field}.imports.${bindingId}.analyzer_tracked_uses_only`
      ),
      transformable: item.transformable
    };
    if (binding.transformable && !binding.analyzerTrackedUsesOnly) {
      throw new Error(
        `${field}.imports.${bindingId}.transformable requires analyzer_tracked_uses_only`
      );
    }
    validateNestedSpans(binding, raw.byte_length, field, true);
    imports.set(bindingId, binding);
  }
  const references = raw.references.map((item, index) => {
    const itemField = `${field}.references.${index}`;
    if (!isRecord(item)) {
      throw new Error(`${itemField} must be an object`);
    }
    const message = requireString(item.message, `${itemField}.message`);
    const declared = messages.get(message);
    const bindingId =
      item.binding_id === null
        ? null
        : requireString(item.binding_id, `${itemField}.binding_id`);
    const provenance = item.provenance;
    if (
      !declared ||
      item.arity !== declared.arity ||
      (item.kind === "call" && item.arity === 0) ||
      (item.kind !== "call" && item.kind !== "value") ||
      typeof item.local !== "string" ||
      !isRecord(provenance)
    ) {
      throw new Error(`${itemField} has invalid message, binding, arity, kind, or provenance`);
    }
    if (bindingId !== null) {
      const binding = imports.get(bindingId);
      if (
        !binding ||
        provenance.kind !== "imported" ||
        provenance.module_specifier !== binding.moduleSpecifier ||
        !matchesImportedSymbol(binding, provenance.symbol) ||
        item.local !== binding.local
      ) {
        throw new Error(`${itemField} does not match imported binding ${bindingId}`);
      }
    } else {
      const validImplicit = provenance.kind === "implicit";
      const validFactory =
        provenance.kind === "factory" &&
        typeof provenance.factory === "string" &&
        provenance.factory.length > 0;
      if (!validImplicit && !validFactory) {
        throw new Error(`${itemField} has invalid unbound provenance`);
      }
    }
    const start = requireOffset(item.start, `${itemField}.start`);
    const end = requireOffset(item.end, `${itemField}.end`);
    if (start >= end || end > raw.byte_length) {
      throw new Error(`${itemField} span is outside application bytes`);
    }
    return {
      message, bindingId, imported: provenance.symbol,
      kind: item.kind, arity: declared.arity, start, end
    };
  });
  const ordered = [...references].sort((left, right) => left.start - right.start || left.end - right.end);
  let previousEnd = 0;
  for (const reference of ordered) {
    if (reference.start < previousEnd) {
      throw new Error(`${field}.references contains overlapping spans`);
    }
    previousEnd = reference.end;
  }
  const dynamicReferences = validateDynamicReferences(
    raw.dynamic_references,
    field,
    raw.byte_length,
    messages,
    imports,
    adapter
  );
  validateReferenceNonoverlap(references, dynamicReferences, field);
  validateImportRemovalNonoverlap(imports, field);
  validateReferencesOutsideImports(references, dynamicReferences, imports, field);
  for (const [index, unresolved] of raw.unresolved.entries()) {
    if (
      !isRecord(unresolved) ||
      typeof unresolved.reason !== "string" ||
      unresolved.reason.length === 0 ||
      (unresolved.start !== undefined && !isNonnegativeInteger(unresolved.start)) ||
      (unresolved.end !== undefined && !isNonnegativeInteger(unresolved.end))
    ) {
      throw new Error(`${field}.unresolved.${index} has invalid shape`);
    }
  }
  return Object.freeze({
    relative,
    sha256: raw.sha256,
    byteLength: raw.byte_length,
    fingerprint: JSON.stringify({
      sha256: raw.sha256,
      byte_length: raw.byte_length,
      references: raw.references,
      dynamic_references: raw.dynamic_references,
      imports: raw.imports
    }),
    imports,
    references: Object.freeze(references),
    dynamicReferences
  });
}

function validateDynamicReferences(raw, field, byteLength, messages, imports, adapter) {
  if (!Array.isArray(raw)) {
    throw new Error(`${field}.dynamic_references must be an array`);
  }
  const references = raw.map((item, index) => {
    const itemField = `${field}.dynamic_references.${index}`;
    if (!isRecord(item) || item.kind !== "computed") {
      throw new Error(`${itemField} must be a computed dynamic reference`);
    }
    const prefix = requireDynamicPrefix(item.prefix, `${itemField}.prefix`);
    const span = validateByteSpan(item.span, `${itemField}.span`, byteLength);
    const receiverSpan = validateByteSpan(
      item.receiver_span,
      `${itemField}.receiver_span`,
      byteLength
    );
    const keySpan = validateByteSpan(item.key_span, `${itemField}.key_span`, byteLength);
    if (
      receiverSpan.start !== span.start ||
      receiverSpan.end >= keySpan.start ||
      keySpan.end >= span.end ||
      receiverSpan.end > span.end ||
      keySpan.start < span.start
    ) {
      throw new Error(`${itemField} has invalid nested dynamic spans`);
    }
    if (item.reference_kind !== "value" && item.reference_kind !== "call") {
      throw new Error(`${itemField}.reference_kind must be value or call`);
    }
    const bindingId = requireString(item.binding_id, `${itemField}.binding_id`);
    const binding = imports.get(bindingId);
    const provenance = item.provenance;
    if (
      !binding ||
      !binding.transformable ||
      !binding.analyzerTrackedUsesOnly ||
      typeof item.local !== "string" ||
      item.local !== binding.local ||
      !isRecord(provenance) ||
      provenance.kind !== "imported" ||
      provenance.module_specifier !== binding.moduleSpecifier ||
      !matchesImportedSymbol(binding, provenance.symbol) ||
      !adapter.messageExports.includes(provenance.symbol)
    ) {
      throw new Error(`${itemField} does not match a tracked transformable import binding`);
    }
    if (!Array.isArray(item.messages) || item.messages.length === 0) {
      throw new Error(`${itemField}.messages must be a non-empty array`);
    }
    const dynamicMessages = [];
    const keys = new Set();
    let previousMessage;
    for (const [messageIndex, rawMessage] of item.messages.entries()) {
      const messageField = `${itemField}.messages.${messageIndex}`;
      if (!isRecord(rawMessage)) {
        throw new Error(`${messageField} must be an object`);
      }
      const message = requireString(rawMessage.message, `${messageField}.message`);
      const key = requireString(rawMessage.key, `${messageField}.key`);
      const declared = messages.get(message);
      if (
        !declared ||
        rawMessage.arity !== declared.arity ||
        immediateMessageKey(prefix, message) !== key
      ) {
        throw new Error(`${messageField} has invalid message, key, or arity`);
      }
      if (
        previousMessage !== undefined &&
        Buffer.compare(Buffer.from(previousMessage, "utf8"), Buffer.from(message, "utf8")) >= 0
      ) {
        throw new Error(`${itemField}.messages must be sorted and unique`);
      }
      if (keys.has(key)) {
        throw new Error(`${itemField}.messages must have unique immediate keys`);
      }
      previousMessage = message;
      keys.add(key);
      dynamicMessages.push(Object.freeze({ message, key, arity: declared.arity }));
    }
    return Object.freeze({
      kind: "computed",
      prefix,
      span,
      receiverSpan,
      keySpan,
      referenceKind: item.reference_kind,
      bindingId,
      messages: Object.freeze(dynamicMessages)
    });
  });
  return Object.freeze(references);
}

function requireDynamicPrefix(value, field) {
  if (typeof value !== "string") {
    throw new Error(`${field} must be a string`);
  }
  if (value !== "" && !isDynamicMessagePath(value)) {
    throw new Error(`${field} must be a canonical message prefix`);
  }
  return value;
}

function validateByteSpan(raw, field, byteLength) {
  if (!isRecord(raw)) {
    throw new Error(`${field} must be an object`);
  }
  const start = requireOffset(raw.start, `${field}.start`);
  const end = requireOffset(raw.end, `${field}.end`);
  if (start >= end || end > byteLength) {
    throw new Error(`${field} is outside application bytes`);
  }
  return Object.freeze({ start, end });
}

function immediateMessageKey(prefix, message) {
  if (prefix === "") {
    return message.includes(".") ? undefined : message;
  }
  const marker = `${prefix}.`;
  if (!message.startsWith(marker)) {
    return undefined;
  }
  const key = message.slice(marker.length);
  return key.length > 0 && !key.includes(".") ? key : undefined;
}

function validateReferenceNonoverlap(staticReferences, dynamicReferences, field) {
  const spans = [
    ...staticReferences.map((reference) => ({
      start: reference.start,
      end: reference.end
    })),
    ...dynamicReferences.map((reference) => reference.span)
  ].sort((left, right) => left.start - right.start || left.end - right.end);
  for (let index = 1; index < spans.length; index += 1) {
    if (spans[index].start < spans[index - 1].end) {
      throw new Error(`${field} contains overlapping static or dynamic spans`);
    }
  }
}

function validateImportRemovalNonoverlap(imports, field) {
  const spans = [...imports.values()]
    .map((binding) => ({
      start: binding.removalStart,
      end: binding.removalEnd
    }))
    .sort((left, right) => left.start - right.start || left.end - right.end);
  for (let index = 1; index < spans.length; index += 1) {
    if (spans[index].start < spans[index - 1].end) {
      throw new Error(`${field}.imports contains overlapping removal spans`);
    }
  }
}

function validateReferencesOutsideImports(staticReferences, dynamicReferences, imports, field) {
  const references = [
    ...staticReferences.map((reference) => ({
      start: reference.start,
      end: reference.end
    })),
    ...dynamicReferences.map((reference) => reference.span)
  ];
  for (const reference of references) {
    for (const binding of imports.values()) {
      if (
        reference.start < binding.declarationEnd &&
        reference.end > binding.declarationStart
      ) {
        throw new Error(`${field} has a reference span inside an import declaration`);
      }
    }
  }
}

function manifestContractFingerprint(manifest) {
  return JSON.stringify({
    localeLoading: manifest.localeLoading,
    baseLocale: manifest.baseLocale,
    configuredLocales: manifest.configuredLocales,
    effectiveLocales: manifest.effectiveLocales,
    localeHelper: manifest.localeHelper,
    effectsHelper: manifest.effectsHelper,
    pluralRuntimes: [...manifest.pluralRuntimes ?? []].map(([locale, plan]) => [
      locale, plan.module, plan.binding, [...plan.messages], [...plan.variants]
    ])
  });
}

function messageDescriptorFingerprint(message) {
  if (!message) {
    return undefined;
  }
  return JSON.stringify({
    arity: message.arity,
    locales: [...message.locales].map(([locale, entry]) => [
      locale,
      entry.module,
      entry.sourceIds
    ])
  });
}

function manifestDelta(previous, next, changedFile) {
  const changedSourceIds = new Set();
  if (changedFile) {
    const normalized = fileKey(path.resolve(changedFile));
    const previousId = previous.sourceIdsByFile.get(normalized);
    const nextId = next.sourceIdsByFile.get(normalized);
    if (previousId !== undefined) {
      changedSourceIds.add(previousId);
    }
    if (nextId !== undefined) {
      changedSourceIds.add(nextId);
    }
  }
  const messages = new Set();
  const localesChanged = new Set();
  const physicalFiles = new Set();
  const canonicals = new Set([...previous.messages.keys(), ...next.messages.keys()]);
  for (const canonical of [...canonicals].sort()) {
    const previousMessage = previous.messages.get(canonical);
    const nextMessage = next.messages.get(canonical);
    const messageAddedOrRemoved = !previousMessage || !nextMessage;
    const arityChanged =
      previousMessage &&
      nextMessage &&
      previousMessage.arity !== nextMessage.arity;
    const descriptorChanged =
      messageDescriptorFingerprint(previousMessage) !==
      messageDescriptorFingerprint(nextMessage);
    let sourceChanged = false;
    const locales = new Set([
      ...(previousMessage?.locales.keys() ?? []),
      ...(nextMessage?.locales.keys() ?? [])
    ]);
    for (const locale of [...locales].sort()) {
      const previousLocale = previousMessage?.locales.get(locale);
      const nextLocale = nextMessage?.locales.get(locale);
      const localeDescriptorChanged =
        !previousLocale ||
        !nextLocale ||
        previousLocale.module !== nextLocale.module ||
        !sameNumberArray(previousLocale.sourceIds, nextLocale.sourceIds);
      const localeSourceChanged = [previousLocale, nextLocale].some((entry) =>
        entry?.sourceIds.some((sourceId) => changedSourceIds.has(sourceId))
      );
      sourceChanged ||= localeSourceChanged;
      if (
        messageAddedOrRemoved ||
        arityChanged ||
        localeDescriptorChanged ||
        localeSourceChanged
      ) {
        localesChanged.add(locale);
        if (previousLocale) {
          physicalFiles.add(fileKey(previousLocale.module));
        }
        if (nextLocale) {
          physicalFiles.add(fileKey(nextLocale.module));
        }
      }
    }
    if (!descriptorChanged && !sourceChanged) {
      continue;
    }
    messages.add(canonical);
  }
  const runtimeLocales = new Set([
    ...(previous.messageRuntimes?.keys() ?? []),
    ...(next.messageRuntimes?.keys() ?? [])
  ]);
  for (const locale of [...runtimeLocales].sort(comparePaths)) {
    const previousRuntime = previous.messageRuntimes?.get(locale);
    const nextRuntime = next.messageRuntimes?.get(locale);
    const descriptorChanged =
      !previousRuntime ||
      !nextRuntime ||
      previousRuntime.module !== nextRuntime.module ||
      !sameNumberArray(previousRuntime.sourceIds, nextRuntime.sourceIds);
    const sourceChanged = [previousRuntime, nextRuntime].some((runtime) =>
      runtime?.sourceIds.some((sourceId) => changedSourceIds.has(sourceId))
    );
    if (!descriptorChanged && !sourceChanged) {
      continue;
    }
    localesChanged.add(locale);
    if (previousRuntime) {
      physicalFiles.add(fileKey(previousRuntime.module));
    }
    if (nextRuntime) {
      physicalFiles.add(fileKey(nextRuntime.module));
    }
  }
  const semanticDescriptors = new Set([
    ...(previous.messageSemantics?.keys() ?? []),
    ...(next.messageSemantics?.keys() ?? [])
  ]);
  for (const descriptorKey of [...semanticDescriptors].sort(comparePaths)) {
    const previousDescriptor = previous.messageSemantics?.get(descriptorKey);
    const nextDescriptor = next.messageSemantics?.get(descriptorKey);
    const descriptorChanged =
      !previousDescriptor ||
      !nextDescriptor ||
      previousDescriptor.module !== nextDescriptor.module ||
      JSON.stringify(previous.formTables?.get(previousDescriptor.module)) !==
        JSON.stringify(next.formTables?.get(nextDescriptor.module)) ||
      !sameNumberArray(previousDescriptor.sourceIds, nextDescriptor.sourceIds);
    const sourceChanged = [previousDescriptor, nextDescriptor].some((descriptor) =>
      descriptor?.sourceIds.some((sourceId) => changedSourceIds.has(sourceId))
    );
    if (!descriptorChanged && !sourceChanged) {
      continue;
    }
    if (previousDescriptor) {
      localesChanged.add(previousDescriptor.locale);
    }
    if (nextDescriptor) {
      localesChanged.add(nextDescriptor.locale);
    }
    if (previousDescriptor) {
      physicalFiles.add(fileKey(previousDescriptor.module));
    }
    if (nextDescriptor) {
      physicalFiles.add(fileKey(nextDescriptor.module));
    }
  }
  const applicationFiles = new Set();
  const files = new Set([
    ...previous.applicationsByFile.keys(),
    ...next.applicationsByFile.keys()
  ]);
  for (const file of [...files].sort(comparePaths)) {
    if (
      previous.applicationsByFile.get(file)?.fingerprint !==
      next.applicationsByFile.get(file)?.fingerprint
    ) {
      applicationFiles.add(file);
    }
  }
  if (!sameStringArray(bundledMessageNames(previous), bundledMessageNames(next))) {
    for (const locale of new Set([
      ...previous.effectiveLocales,
      ...next.effectiveLocales
    ])) {
      localesChanged.add(locale);
    }
  }
  if (changedFile) {
    applicationFiles.delete(fileKey(path.resolve(changedFile)));
  }
  return { messages, locales: localesChanged, physicalFiles, applicationFiles };
}

function sameNumberArray(left, right) {
  return left.length === right.length && left.every((value, index) => value === right[index]);
}

function sameStringArray(left, right) {
  return left.length === right.length && left.every((value, index) => value === right[index]);
}

function validateNestedSpans(binding, byteLength, field, strict = false) {
  const spans = [
    [binding.declarationStart, binding.declarationEnd, "declaration"],
    [binding.itemStart, binding.itemEnd, "item"],
    [binding.removalStart, binding.removalEnd, "removal"],
    [binding.moduleSpecifierStart, binding.moduleSpecifierEnd, "module specifier"],
    [binding.importedStart, binding.importedEnd, "imported"],
    [binding.localStart, binding.localEnd, "local"]
  ];
  for (const [start, end, name] of spans) {
    if (start >= end || end > byteLength) {
      throw new Error(`${field} has invalid ${name} span`);
    }
  }
  if (
    binding.itemStart < binding.declarationStart ||
    binding.itemEnd > binding.declarationEnd ||
    binding.removalStart < binding.declarationStart ||
    binding.removalEnd > binding.declarationEnd ||
    binding.moduleSpecifierStart < binding.declarationStart ||
    binding.moduleSpecifierEnd > binding.declarationEnd ||
    binding.importedStart < binding.declarationStart ||
    binding.importedEnd > binding.declarationEnd ||
    binding.localStart < binding.declarationStart ||
    binding.localEnd > binding.declarationEnd
  ) {
    throw new Error(`${field} has import spans outside declaration`);
  }
  if (
    strict &&
    (binding.importedStart < binding.itemStart ||
      binding.importedEnd > binding.itemEnd ||
      binding.localStart < binding.itemStart ||
      binding.localEnd > binding.itemEnd ||
      binding.itemStart < binding.removalStart ||
      binding.itemEnd > binding.removalEnd)
  ) {
    throw new Error(`${field} has invalid nested import item spans`);
  }
}

async function transformApplication(
  code,
  id,
  application,
  manifest,
  generatedRoot,
  dynamicClient = false,
  linkModule,
  adapter,
  building = false,
  edits
) {
  const pageMessages = building && Boolean(adapter.pageMessages);
  const bytes = Buffer.from(code, "utf8");
  const digest = createHash("sha256").update(bytes).digest("hex");
  if (bytes.length !== application.byteLength || digest !== application.sha256) {
    throw new Error(
      `Linguini application manifest is stale for ${stripQueryAndHash(id)}; rebuild generated output`
    );
  }
  const toUtf16 = sourceOffsets(bytes, code, application.relative);
  for (const reference of application.references) {
    toUtf16(reference.start);
    toUtf16(reference.end);
  }
  for (const reference of application.dynamicReferences) {
    const start = toUtf16(reference.span.start);
    const end = toUtf16(reference.span.end);
    const receiverEnd = toUtf16(reference.receiverSpan.end);
    const keyStart = toUtf16(reference.keySpan.start);
    const keyEnd = toUtf16(reference.keySpan.end);
    if (code.slice(receiverEnd, keyStart) !== "[" || code.slice(keyEnd, end) !== "]") {
      throw new Error(
        `Linguini dynamic reference has invalid computed-key boundaries in ${application.relative}`
      );
    }
    if (start >= receiverEnd || keyStart >= keyEnd) {
      throw new Error(`Linguini dynamic reference has invalid spans in ${application.relative}`);
    }
  }
  for (const binding of application.imports.values()) {
    for (const offset of [
      binding.declarationStart,
      binding.declarationEnd,
      binding.itemStart,
      binding.itemEnd,
      binding.removalStart,
      binding.removalEnd,
      binding.moduleSpecifierStart,
      binding.moduleSpecifierEnd,
      binding.importedStart,
      binding.importedEnd,
      binding.localStart,
      binding.localEnd
    ]) {
      toUtf16(offset);
    }
  }

  const dynamicBindingIds = new Set(
    application.dynamicReferences.map((reference) => reference.bindingId)
  );
  const generatedEntry = normalizeResolvedFileId(path.resolve(generatedRoot, adapter.entry));
  const acceptedBindings = new Map();
  for (const [bindingId, binding] of application.imports) {
    if (!adapter.messageExports.includes(binding.imported) && binding.imported !== "*") continue;
    const tracked = binding.transformable && binding.analyzerTrackedUsesOnly;
    if (!tracked) {
      if (dynamicBindingIds.has(bindingId)) {
        throw new Error(
          `Linguini dynamic binding ${bindingId} is not tracked and transformable in ${application.relative}`
        );
      }
    }
    let resolved;
    try {
      resolved = await this.resolve(binding.moduleSpecifier, stripQueryAndHash(id), {
        skipSelf: !isLinguiniImport(binding.moduleSpecifier)
      });
    } catch (error) {
      if (dynamicBindingIds.has(bindingId)) {
        throw new Error(
          `Linguini dynamic binding ${bindingId} could not resolve ${binding.moduleSpecifier}`,
          { cause: error }
        );
      }
      continue;
    }
    const resolvedId = typeof resolved === "string" ? resolved : resolved?.id;
    if (normalizeResolvedFileId(resolvedId) !== generatedEntry) {
      if (dynamicBindingIds.has(bindingId)) {
        throw new Error(
          `Linguini dynamic binding ${bindingId} must resolve to generated ${adapter.entry}`
        );
      }
      continue;
    }
    if (!tracked) {
      throw new Error(
        `Linguini cannot bundle unresolved uses of ${binding.local} in ${application.relative}; resolve each message leaf or configure a finite dynamic allow list`
      );
    }
    if (binding.imported === "*" && application.references.some(reference =>
      reference.bindingId === bindingId && !adapter.messageExports.includes(reference.imported)
    )) {
      throw new Error(`Linguini namespace ${binding.local} uses an unsupported message export in ${application.relative}`);
    }
    acceptedBindings.set(bindingId, binding);
  }

  const operations = [
    ...application.references
      .filter(
        (reference) =>
          reference.bindingId !== null && acceptedBindings.has(reference.bindingId)
      )
      .map((reference) => ({
        type: "static",
        start: reference.start,
        end: reference.end,
        bindingId: reference.bindingId,
        reference
      })),
    ...application.dynamicReferences
      .filter((reference) => acceptedBindings.has(reference.bindingId))
      .map((reference) => ({
        type: "dynamic",
        start: reference.span.start,
        end: reference.span.end,
        bindingId: reference.bindingId,
        reference
      }))
  ].sort((left, right) => left.start - right.start || left.end - right.end);
  const linkOperations = linkModule !== undefined
    ? adapter.findStaticLinks?.(code, application.relative) ?? []
    : [];
  if (operations.length === 0 && linkOperations.length === 0) {
    return edits && transformedSource(edits, id);
  }

  const magic = edits ?? new MagicString(code);
  const sourceScope = applicationScopeId(application);
  const scopeId = dynamicClient ? manifest.groupedScopes.get(sourceScope) ?? sourceScope : sourceScope;
  const scopes = new Map();
  const bindingScopes = new Map();
  for (const operation of operations) {
    let scopeKey = bindingScopes.get(operation.bindingId);
    const binding = acceptedBindings.get(operation.bindingId);
    if (!scopeKey) {
      const declarationStart = toUtf16(binding.declarationStart);
      const scopeInfo = adapter.applicationScope?.(code, declarationStart, application.relative)
        ?? { key: "module", insertionByte: 0 };
      scopeKey = scopeInfo.key;
      bindingScopes.set(operation.bindingId, scopeKey);
      if (!scopes.has(scopeKey)) {
        scopes.set(scopeKey, {
          insertionByte: scopeInfo.insertionByte,
          imports: new Map(),
          dispatches: new Map()
        });
      }
    }
  }

  const allocatedAliases = new Set();
  let nextMessageAlias = 0;
  let nextDispatchAlias = 0;
  const allocateAlias = (prefix, nextIndex) => {
    let alias;
    do {
      alias = `${prefix}${nextIndex()}`;
    } while (code.includes(alias) || allocatedAliases.has(alias));
    allocatedAliases.add(alias);
    return alias;
  };
  const allocateMessageAlias = () =>
    allocateAlias("__linguini_message_", () => nextMessageAlias++);
  const allocateDispatchAlias = () =>
    allocateAlias("__linguini_dispatch_", () => nextDispatchAlias++);
  const messageAlias = (scope, message) => {
    let alias = scope.imports.get(message);
    if (!alias) {
      alias = allocateMessageAlias();
      scope.imports.set(message, alias);
    }
    return alias;
  };

  const transformedCounts = new Map();
  const directValues = usesDirectValues(manifest, dynamicClient, pageMessages);
  const scopedRegistry = dynamicClient && manifest.localeLoading === "dynamic" && !directValues && !pageMessages;
  // A sibling can renumber a group's slots while the watcher reuses this transform.
  // Keep the named import boundary for HMR and watched groups.
  const directSlots = building && scopedRegistry && (scopeId === sourceScope || !this.meta?.watchMode);
  const fixedPage = pageMessages && dynamicClient && manifest.inlineSingleLocale;
  const expression = (scope, message, readText) => {
    if (!readText) return messageAlias(scope, message);
    if (directSlots) {
      scope.reader ??= allocateMessageAlias();
      const index = messagesForScope(manifest, scopeId).get(message);
      if (index === undefined) throw new Error(`Unknown Linguini message ${message} in ${application.relative}`);
      return `${scope.reader}(${index})`;
    }
    const alias = messageAlias(scope, message);
    return fixedPage ? `(${alias}_direct ? ${alias} : ${alias}())` : `${alias}()`;
  };
  for (const operation of operations) {
    const scope = scopes.get(bindingScopes.get(operation.bindingId));
    const start = toUtf16(operation.start);
    const end = toUtf16(operation.end);
    if (operation.type === "static") {
      const { message, kind, arity } = operation.reference;
      const readText = kind === "value" && arity === 0 && !directValues;
      magic.overwrite(start, end, expression(scope, message, readText));
    } else {
      const signature = JSON.stringify(
        operation.reference.messages.map(({ message, key, arity }) => [message, key, arity])
      );
      const dispatchKey = JSON.stringify([
        operation.bindingId,
        operation.reference.prefix,
        signature
      ]);
      let dispatch = scope.dispatches.get(dispatchKey);
      if (!dispatch) {
        dispatch = {
          alias: allocateDispatchAlias(),
          entries: operation.reference.messages.map(({ message, key, arity }) => {
            const getter = arity === 0 && !directValues;
            return { key, getter, value: expression(scope, message, getter) };
          })
        };
        scope.dispatches.set(dispatchKey, dispatch);
      }
      const keyStart = toUtf16(operation.reference.keySpan.start);
      const keyEnd = toUtf16(operation.reference.keySpan.end);
      magic.overwrite(start, end, `${dispatch.alias}[${code.slice(keyStart, keyEnd)}]`);
    }
    transformedCounts.set(
      operation.bindingId,
      (transformedCounts.get(operation.bindingId) ?? 0) + 1
    );
  }

  const manifestUseCounts = new Map();
  for (const reference of [...application.references, ...application.dynamicReferences]) {
    if (reference.bindingId !== null) {
      manifestUseCounts.set(
        reference.bindingId,
        (manifestUseCounts.get(reference.bindingId) ?? 0) + 1
      );
    }
  }
  const activeBindings = [...acceptedBindings.values()].filter(
    (binding) =>
      (transformedCounts.get(binding.bindingId) ?? 0) > 0 &&
      !binding.retainImport &&
      transformedCounts.get(binding.bindingId) === manifestUseCounts.get(binding.bindingId)
  );
  const deletions = importDeletions(code, activeBindings, toUtf16, application.relative);
  for (const [start, end] of deletions) {
    magic.remove(start, end);
  }
  for (const scope of scopes.values()) {
    const insertion = toUtf16(scope.insertionByte);
    // Svelte can evaluate independent expressions before an earlier await.
    // Bind every reader to the result so the first render waits for its messages.
    const deferred = scopedRegistry && adapter.awaitLocaleInScope;
    const readers = new Map();
    const imported = alias => {
      if (!deferred) return alias;
      const source = allocateMessageAlias();
      readers.set(alias, source);
      return source;
    };
    const reader = scope.reader
      ? `import { getLocaleMessage as ${imported(scope.reader)} } from ${JSON.stringify(virtualLocaleRegistryId(scopeId))};\n`
      : "";
    const imports = [...scope.imports]
      .map(([message,alias]) => {
        const flag = fixedPage && !manifest.messages.get(message).arity ? `, direct as ${alias}_direct` : "";
        return `import { message as ${imported(alias)}${flag} } from ${JSON.stringify(virtualMessageId(message, scopeId))};\n`;
      })
      .join("");
    const dispatches = [...scope.dispatches.values()]
      .map((dispatch) => renderDynamicDispatch(dispatch.alias, dispatch.entries))
      .join("");
    let prepare = "";
    if (deferred) {
      const alias = allocateAlias("__linguini_prepare_locale_", () => nextMessageAlias++);
      const bindings = values => readers.size === 1 ? values.next().value : `[${[...values].join(", ")}]`;
      prepare = `import { prepareLocale as ${alias} } from ${JSON.stringify(virtualLocaleRegistryId(scopeId))};\n` +
        `const ${bindings(readers.keys())} = await ${alias}(${bindings(readers.values())});\n`;
    }
    magic.prependLeft(insertion, `${reader}${imports}${prepare}${dispatches}`);
  }
  if (linkOperations.length > 0) {
    adapter.applyStaticLinks(magic, code, application.relative, generatedRoot, linkOperations, linkModule);
  }
  if (scopedRegistry) {
    injectLocaleLoaderLifecycle(magic, code, application, scopeId, allocateAlias, adapter);
  }
  return transformedSource(magic, id);
}

function transformedSource(magic, id) {
  return {
    code: magic.toString(),
    map: magic.generateMap({
      hires: true,
      source: stripQueryAndHash(id),
      includeContent: true
    })
  };
}

function transformStaticLinks(code, id, generatedRoot, adapter, linkModule, edits) {
  const sourceName = stripQueryAndHash(id);
  const operations = adapter.findStaticLinks?.(code, sourceName) ?? [];
  if (operations.length === 0) return edits && transformedSource(edits, id);
  const magic = edits ?? new MagicString(code);
  adapter.applyStaticLinks(magic, code, sourceName, generatedRoot, operations, linkModule);
  return transformedSource(magic, id);
}

function renderDynamicDispatch(alias, entries) {
  const descriptors = entries
    .map(({ key, getter, value }) => {
      const field = getter ? `get: () => ${value}` : `value: ${value}`;
      return `[${JSON.stringify(key)}]: { enumerable: true, ${field} }`;
    })
    .join(", ");
  return `const ${alias} = Object.freeze(Object.defineProperties(Object.create(null), { ${descriptors} }));\n`;
}

function injectLocaleLoaderLifecycle(magic, code, application, scope, allocateAlias, adapter) {
  const registry = virtualLocaleRegistryId(scope);
  let lifecycleAlias = 0;
  const allocate = (prefix) => allocateAlias(prefix, () => lifecycleAlias++);
  const acquire = allocate("__linguini_acquire_locale_loader_");
  const release = allocate("__linguini_release_locale_loader_");
  const prelude =
    `import { acquireLocaleLoader as ${acquire} } from ${JSON.stringify(registry)};\n` +
    `const ${release} = ${acquire}();\n`;
  if (adapter.injectLocaleLoaderLifecycle?.(magic, code, application, { prelude, release, allocateAlias: allocate })) return;
  magic.prepend(prelude + `if (import.meta.hot) import.meta.hot.dispose(${release});\n`);
}

function importDeletions(code, bindings, toUtf16, sourceName) {
  const byDeclaration = new Map();
  for (const binding of bindings) {
    const key = `${binding.declarationStart}:${binding.declarationEnd}`;
    const group = byDeclaration.get(key) ?? [];
    group.push(binding);
    byDeclaration.set(key, group);
  }
  const deletions = [];
  for (const group of byDeclaration.values()) {
    const declarationStart = toUtf16(group[0].declarationStart);
    const declarationEnd = toUtf16(group[0].declarationEnd);
    let remaining = code.slice(declarationStart, declarationEnd);
    const relativeRemovals = group
      .map((binding) => [
        toUtf16(binding.removalStart) - declarationStart,
        toUtf16(binding.removalEnd) - declarationStart
      ])
      .sort((left, right) => right[0] - left[0]);
    for (const [start, end] of relativeRemovals) {
      remaining = remaining.slice(0, start) + remaining.slice(end);
    }
    if (/^\s*import\s*\{\s*\}\s*from\s*["'][^"']+["']\s*;?\s*$/s.test(remaining)) {
      deletions.push([declarationStart, declarationEnd]);
    } else {
      for (const binding of group) {
        deletions.push([
          toUtf16(binding.removalStart),
          toUtf16(binding.removalEnd)
        ]);
      }
    }
  }
  deletions.sort((left, right) => left[0] - right[0]);
  for (let index = 1; index < deletions.length; index += 1) {
    if (deletions[index][0] < deletions[index - 1][1]) {
      throw new Error(`Linguini import removal spans overlap in ${sourceName}`);
    }
  }
  return deletions;
}

function shouldUseDynamicLocaleLoading(context, options) {
  const consumer = context?.environment?.config?.consumer;
  if (consumer !== undefined) {
    return consumer !== "server";
  }
  return options?.ssr !== true;
}

function usesDirectValues(manifest, dynamicClient, pageMessages) {
  return !manifest.localeHelper || (manifest.inlineSingleLocale && !(dynamicClient && pageMessages));
}

// Eager messages share one locale order. Keep the reactive read inside the
// accessor so switching locales and concurrent server requests remain isolated.
function renderLocaleIndex({ effectiveLocales, baseLocale, localeHelper }) {
  if (!localeHelper) throw new Error("Linguini locale index requires a locale helper");
  const entries = effectiveLocales.map((locale, index) => `[${JSON.stringify(locale)}]: ${index}`);
  return [
    `import { getCurrentLocale } from ${JSON.stringify(toVitePath(localeHelper.file))};`,
    `const indices = { __proto__: null, ${entries.join(", ")} };`,
    `export function getLocaleIndex() { return indices[getCurrentLocale()] ?? ${effectiveLocales.indexOf(baseLocale)}; }`,
    ""
  ].join("\n");
}

function renderVirtualMessageModule(manifest, canonical, dynamicClient = false, scope, pageMessages) {
  const message = manifest.messages.get(canonical);
  if (!message) {
    throw new Error(`unknown Linguini message ${canonical}`);
  }
  if (usesDirectValues(manifest,dynamicClient,pageMessages)) {
    const entry = message.locales.get(manifest.baseLocale);
    if (!entry) throw new Error(`Linguini message ${canonical} has no base-locale implementation`);
    const effects = manifest.effectsHelper
      ? `import ${JSON.stringify(toVitePath(manifest.effectsHelper.file))};\n`
      : "";
    const source = JSON.stringify(toVitePath(entry.module));
    if (pageMessages === null && !message.arity) {
      return `${effects}export const direct = true;\nexport { message } from ${source};\n`;
    }
    return `${effects}export { message } from ${source};\n`;
  }
  if (dynamicClient && pageMessages) {
    return [
      ...(manifest.inlineSingleLocale && !message.arity ? ["export const direct = false;"] : []),
      ...(manifest.effectsHelper ? [`import ${JSON.stringify(toVitePath(manifest.effectsHelper.file))};`] : []),
      `import { ${pageMessages.export} as getPageMessage } from ${JSON.stringify(pageMessages.module)};`,
      `import { getCurrentLocale } from ${JSON.stringify(toVitePath(manifest.localeHelper.file))};`,
      message.arity === 0 ? "export function message() {" : "export function message(...args) {",
      `  const selected = getPageMessage(${pageMessageIndex(manifest, canonical)}, getCurrentLocale());`,
      message.arity === 0 ? "  return selected;" : "  return selected(...args);",
      "}", ""
    ].join("\n");
  }
  if (dynamicClient && manifest.localeLoading === "dynamic") {
    return renderDynamicVirtualMessageModule(manifest, canonical, message, scope);
  }
  const imports = [`import { getLocaleIndex } from ${JSON.stringify(VIRTUAL_LOCALE_INDEX_ID)};`];
  if (manifest.effectsHelper) {
    imports.push(`import ${JSON.stringify(toVitePath(manifest.effectsHelper.file))};`);
  }
  const locals = new Map();
  for (const [locale, localeEntry] of message.locales) {
    const local = `__linguini_locale_${locals.size}`;
    imports.push(`import { message as ${local} } from ${JSON.stringify(toVitePath(localeEntry.module))};`);
    locals.set(locale, local);
  }
  const entries = manifest.effectiveLocales.map(locale => locals.get(locale));
  const sparse = entries.length !== locals.size;
  const table = sparse
    ? `{ ${entries.flatMap((local, i) => local ? [`${i}: ${local}`] : []).join(", ")} }`
    : `[${entries.join(", ")}]`;
  const selected = "__linguini_messages[getLocaleIndex()]" +
    (sparse ? ` ?? ${locals.get(manifest.baseLocale)}` : "");
  return [
    ...imports,
    `const __linguini_messages = ${table};`,
    ...(message.arity === 0 ? [
      `export function message() { return ${selected}; }`
    ] : [
      "export function message(...args) {",
      `  const selected = ${selected};`,
      "  return selected(...args);",
      "}"
    ]),
    ""
  ].join("\n");
}

function renderVirtualLocaleModule(manifest, locale, scope) {
  if (!manifest.effectiveLocales.includes(locale)) {
    throw new Error(`unknown Linguini locale ${locale}`);
  }
  const imports = [];
  const entries = [];
  const messages = scope
    ? messagesForScope(manifest, scope).keys()
    : bundledMessageNames(manifest);
  for (const canonical of messages) {
    const message = manifest.messages.get(canonical);
    const entry = message.locales.get(locale) ?? message.locales.get(manifest.baseLocale);
    const local = `__linguini_locale_message_${entries.length}`;
    imports.push(
      `import { message as ${local} } from ${JSON.stringify(
        scopedPhysicalModuleId(entry.module, scope, locale)
      )};`
    );
    entries.push(scope ? local : `${JSON.stringify(canonical)}: ${local}`);
  }
  if (scope) {
    return [
      ...imports,
      `const __linguini_locale_messages = Object.freeze([${entries.join(", ")}]);`,
      "export { __linguini_locale_messages as messages };",
      "export default __linguini_locale_messages;",
      ""
    ].join("\n");
  }
  return [
    ...imports,
    `const __linguini_locale_messages = Object.freeze({ ${entries.join(", ")} });`,
    "export { __linguini_locale_messages as messages };",
    "export default __linguini_locale_messages;",
    ""
  ].join("\n");
}

function bundledMessageNames(manifest) {
  const used = new Set();
  for (const application of manifest.applicationsByFile.values()) {
    for (const reference of application.references) {
      used.add(reference.message);
    }
    for (const reference of application.dynamicReferences) {
      for (const message of reference.messages) {
        used.add(message.message);
      }
    }
  }
  return used.size > 0 ? [...used].sort(comparePaths) : [...manifest.messages.keys()];
}

function messageSlots(application) {
  const used = new Set(application.references.map((reference) => reference.message));
  for (const reference of application.dynamicReferences) {
    for (const message of reference.messages) used.add(message.message);
  }
  return sortedSlots(used);
}

function sortedSlots(names) {
  return new Map([...names].sort(comparePaths).map((name, index) => [name, index]));
}

function isResolvedScopedVirtualId(id) {
  if (id.startsWith(RESOLVED_VIRTUAL_SCOPED_LOCALE_REGISTRY_PREFIX)) return true;
  for (const prefix of [
    RESOLVED_VIRTUAL_MESSAGE_PREFIX,
    RESOLVED_VIRTUAL_LOCALE_PREFIX
  ]) {
    if (id.startsWith(prefix) && id.slice(prefix.length).includes("/")) return true;
  }
  return false;
}

function renderVirtualLocaleRegistryModule(manifest, scope, observer, awaitInScope) {
  const imports = [
    `import { getCurrentLocale, registerLocaleLoader } from ${JSON.stringify(
      toVitePath(manifest.localeHelper.file)
    )};`
  ];
  if (manifest.effectsHelper) {
    imports.push(`import ${JSON.stringify(toVitePath(manifest.effectsHelper.file))};`);
  }
  if (observer) {
    imports.push(`import createObserver from ${JSON.stringify(toVitePath(observer))};`);
  }
  const loaders = manifest.effectiveLocales.map(
    (locale) =>
      `[${JSON.stringify(locale)}]: () => import(${JSON.stringify(
        virtualLocaleId(locale, scope)
      )})`
  );
  const runtime = toVitePath(fileURLToPath(new URL("./locale-registry.js", import.meta.url)));
  const helpers = ["createLocaleRegistry"];
  if (scope) helpers.push("scopedLoader");
  if (awaitInScope) helpers.push("prepareComponent");
  const valid = scope ? "Array.isArray" : 'messages => messages && typeof messages === "object"';
  return [
    ...imports,
    `import { ${helpers.join(", ")} } from ${JSON.stringify(runtime)};`,
    `const loaders = { __proto__: null, ${loaders.join(", ")} };`,
    `const registry = createLocaleRegistry(loaders, getCurrentLocale, ${JSON.stringify(manifest.baseLocale)}, ${valid}${observer ? ", createObserver()" : ""});`,
    awaitInScope
      ? "export const prepareLocale = readers => prepareComponent(readers, getCurrentLocale, registry.load);"
      : "await registry.ready;",
    "export const getLocaleMessage = registry.getLocaleMessage;",
    ...(scope ? [
      "export { getCurrentLocale };",
      "export const load = registry.load;",
      "const lifetime = scopedLoader(registerLocaleLoader, registry.load);",
      "export const acquireLocaleLoader = lifetime.acquireLocaleLoader;",
      "if (import.meta.hot) import.meta.hot.dispose(lifetime.dispose);"
    ] : [
      "const dispose = registerLocaleLoader(registry.load);",
      "if (import.meta.hot) import.meta.hot.dispose(() => dispose());"
    ]),
    ""
  ].join("\n");
}

function renderDynamicVirtualMessageModule(manifest, canonical, message, scope) {
  const key = scope
    ? messagesForScope(manifest, scope).get(canonical)
    : JSON.stringify(canonical);
  return [
    `import { getLocaleMessage } from ${JSON.stringify(virtualLocaleRegistryId(scope))};`,
    message.arity === 0
      ? `export function message() { return getLocaleMessage(${key}); }`
      : `export function message(...args) { return getLocaleMessage(${key})(...args); }`,
    ""
  ].join("\n");
}

function virtualLocaleId(locale, scope) {
  const encoded = Buffer.from(locale, "utf8").toString("hex");
  return `${VIRTUAL_LOCALE_PREFIX}${scope ? `${scope}/` : ""}${encoded}`;
}

function decodeLocaleId(encoded) {
  return decodeVirtualId(encoded, "locale");
}

function virtualMessageId(canonical, scope) {
  const encoded = Buffer.from(canonical, "utf8").toString("hex");
  return `${VIRTUAL_MESSAGE_PREFIX}${scope ? `${scope}/` : ""}${encoded}`;
}

function decodeMessageId(encoded) {
  return decodeVirtualId(encoded, "message");
}

function applicationScopeId(application) {
  return Buffer.from(application.relative.normalize("NFC"), "utf8").toString("hex");
}

function groupLocaleScopes(applicationScopes, localeGroup) {
  const groupedScopes = new Map();
  const groups = new Map();
  for (const [scope, names] of applicationScopes) {
    if (!names.size) continue;
    const source = decodeScopeId(scope);
    const group = localeGroup(source);
    if (group === undefined) continue;
    if (typeof group !== "string" || !group) throw new TypeError(`Invalid Linguini locale group for ${source}`);
    // NUL keeps group identifiers disjoint from all legal source paths.
    const id = Buffer.from("\0" + group).toString("hex");
    groupedScopes.set(scope, id);
    if (!groups.has(id)) groups.set(id, new Set());
    for (const name of names.keys()) groups.get(id).add(name);
  }
  for (const [id, names] of groups) applicationScopes.set(id, sortedSlots(names));
  return groupedScopes;
}

function messagesForScope(manifest, scope) {
  const names = manifest.applicationScopes.get(scope);
  if (!names) throw new Error(`unknown Linguini application scope ${scope}`);
  return names;
}

function decodeScopeId(encoded) {
  return decodeVirtualId(encoded, "application scope");
}

function decodeScopedVirtualParts(encoded, kind) {
  const parts = encoded.split("/");
  if (parts.length === 1) {
    return {
      scope: undefined,
      value: kind === "locale" ? decodeLocaleId(parts[0]) : decodeMessageId(parts[0])
    };
  }
  if (parts.length !== 2) {
    throw new Error(`invalid Linguini virtual ${kind} id ${encoded}`);
  }
  decodeScopeId(parts[0]);
  return {
    scope: parts[0],
    value: kind === "locale" ? decodeLocaleId(parts[1]) : decodeMessageId(parts[1])
  };
}

function virtualLocaleRegistryId(scope) {
  return scope
    ? `${VIRTUAL_SCOPED_LOCALE_REGISTRY_PREFIX}${scope}`
    : VIRTUAL_LOCALE_REGISTRY_ID;
}


function decodeVirtualId(encoded, kind) {
  if (!/^(?:[0-9a-f]{2})+$/.test(encoded)) {
    throw new Error(`invalid Linguini virtual ${kind} id ${encoded}`);
  }
  const decoded = Buffer.from(encoded, "hex").toString("utf8");
  if (Buffer.from(decoded, "utf8").toString("hex") !== encoded) {
    throw new Error(`invalid UTF-8 Linguini virtual ${kind} id ${encoded}`);
  }
  return decoded;
}

function isRawApplicationModule(id, adapter) {
  if (id.includes("\0")) {
    return false;
  }
  const file = stripQueryAndHash(id);
  if (id !== file) {
    return false;
  }
  const extension = path.extname(file).toLowerCase();
  return adapter.extensions.includes(extension) || JS_TS_EXTENSIONS.has(extension);
}

function isBundlerApplicationSource(file, projectLayout, adapter) {
  const extension = path.extname(file).toLowerCase();
  if (!adapter.extensions.includes(extension) && !JS_TS_EXTENSIONS.has(extension)) {
    return false;
  }
  const generatedRoot = projectLayout.generatedRoot;
  if (isWithin(generatedRoot, file)) {
    return false;
  }
  if (
    projectLayout.bundlerExcludeRoots.some(
      (excluded) => pathRuleMatches(excluded, file, adapter)
    )
  ) {
    return false;
  }
  return projectLayout.bundlerSourceRoots.some((source) => {
    return pathRuleMatches(source, file, adapter);
  });
}

function pathRuleMatches(rule, file, adapter) {
  const extension = path.extname(rule).toLowerCase();
  if (adapter.extensions.includes(extension) || JS_TS_EXTENSIONS.has(extension)) {
    return file === rule;
  }
  return file === rule || isWithin(rule, file);
}

const JS_TS_EXTENSIONS = new Set([
  ".js",
  ".mjs",
  ".cjs",
  ".jsx",
  ".ts",
  ".mts",
  ".cts",
  ".tsx"
]);

function resolveGeneratedPath(root, value, field) {
  const relative = validatePortableRelativePath(value, field);
  const resolved = path.resolve(root, ...relative.split("/"));
  if (!isWithin(root, resolved)) {
    throw new Error(`${field} must stay inside generated root`);
  }
  return resolved;
}

function resolveProjectPath(root, value, field) {
  const relative = validatePortableRelativePath(value, field);
  const resolved = path.resolve(root, ...relative.split("/"));
  if (!isWithin(root, resolved)) {
    throw new Error(`${field} path must stay inside project root`);
  }
  return resolved;
}

function validatePortableRelativePath(value, field) {
  if (
    typeof value !== "string" ||
    value.length === 0 ||
    value.includes("\\") ||
    value.startsWith("/") ||
    value.split("/").some((component) => !component || component === "." || component === "..")
  ) {
    throw new Error(`${field} must be a clean project-relative POSIX path`);
  }
  return value;
}

function requireString(value, field) {
  if (typeof value !== "string" || value.length === 0) {
    throw new Error(`${field} must be a non-empty string`);
  }
  return value;
}

function requireBoolean(value, field) {
  if (typeof value !== "boolean") {
    throw new Error(`${field} must be boolean`);
  }
  return value;
}

function requireStringArray(value, field) {
  if (!Array.isArray(value) || value.length === 0 || !value.every((item) => typeof item === "string" && item.length > 0)) {
    throw new Error(`${field} must be a non-empty string array`);
  }
  return [...value];
}

function requireOffset(value, field) {
  if (!isNonnegativeInteger(value)) {
    throw new Error(`${field} must be a nonnegative integer`);
  }
  return value;
}

function isRecord(value) {
  return value !== null && typeof value === "object" && !Array.isArray(value);
}

function isNonnegativeInteger(value) {
  return Number.isSafeInteger(value) && value >= 0;
}

function withContext(error, context) {
  const wrapped = new Error(`${context}: ${error instanceof Error ? error.message : error}`);
  if (error instanceof Error) {
    wrapped.cause = error;
  }
  return wrapped;
}

function delay(milliseconds) {
  return new Promise((resolve) => setTimeout(resolve, milliseconds));
}

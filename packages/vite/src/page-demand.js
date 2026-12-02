import path from "node:path";
import { build, version as viteVersion } from "vite";
import {withPreparedMessages} from './deferred-plan.js';
import {emittedImports} from './import-demand.js';
import {assertIndependentReceivers} from './receiver-demand.js';
import {analysisImports} from './preload-analysis.js';
export {emittedImports} from './import-demand.js';

const singleChunk = Number(viteVersion.split(".")[0]) >= 8
  ? { codeSplitting: false }
  : { inlineDynamicImports: true };

const ENTRY = "\0linguini-page-analysis";
const GRAPH = "\0linguini-page-module/";
const BOUNDARY = "\0linguini-page-boundary/";
const MESSAGE = "linguini-page-message:";
const DEFERRED = "linguini-page-deferred:";
const VIRTUAL_MESSAGE = "\0virtual:linguini/message/";

/** Re-shake each page independently, including shared modules with multiple exported functions. */
export async function pageMessageUsage(context, entries, config, followDeferred = false) {
  const {messages,deferred} = await analyzePage(context,entries,config,followDeferred);
  return {messages,deferred};
}

/** Preserve each lazy entry's consumed exports when planning its own message closure. */
export async function pageMessagePlan(context,entries,config) {
  const initial = await analyzePage(context,entries,config,false);
  if (!initial.deferred.some(id => graphHasMessages(context,id))) {
    return {messages:initial.messages,deferred:[]};
  }
  const complete = await analyzePage(context,entries,config,true);
  const deferred = [];
  const demands = new Map();
  for (const boundary of complete.boundaries) {
    if (!graphHasMessages(context,boundary.id)) continue;
    const messages = new Set();
    const children = new Set();
    const variants = [];
    for (const variant of boundary.variants) {
      const usage = await analyzePage(context,[{id:boundary.id,exports:variant.names.map(name => [name])}],config,false,variant.receivers);
      variants.push({exports:variant.names,messages:usage.messages,deferred:usage.deferred});
      for (const name of usage.messages) messages.add(name);
      for (const id of usage.deferred) children.add(id);
    }
    demands.set(boundary.id,variants);
    deferred.push({id:boundary.id,exports:boundary.exports,messages:[...messages].sort(),deferred:[...children].sort()});
  }
  const planned = new Set(deferred.map(boundary => boundary.id));
  const unmapped = initial.deferred.filter(id => graphHasMessages(context,id) && !planned.has(id));
  if (unmapped.length) {
    throw new Error(`Linguini cannot determine deferred boundaries for ${unmapped.join(', ')}`);
  }
  const prepared = withPreparedMessages(initial,deferred,demands);
  const byId = new Map(prepared.map(boundary => [boundary.id,boundary]));
  for (const boundary of prepared) {
    // Export variants may read different messages already guaranteed by every
    // parent path. Only their remaining payload demand must agree.
    const available = new Set(boundary.available);
    let expected;
    let differs = false;
    for (const {messages} of demands.get(boundary.id)) {
      const additional = JSON.stringify(messages.filter(name => !available.has(name)));
      if (expected !== undefined && expected !== additional) {
        differs = true;
      }
      expected = additional;
    }
    if (differs) {
      if (!config.deferredVariants) {
        throw new Error(`Linguini deferred imports of ${boundary.id} require different message sets; adapter must enable call-site preparation`);
      }
      if (!canSplitBoundary(boundary,demands,initial,byId)) {
        throw new Error(`Linguini deferred imports of ${boundary.id} require different message sets; parent paths supply different messages needed by a deferred call`);
      }
      boundary.messageVariants = demands.get(boundary.id).map(({exports,messages}) => ({exports,messages}));
    }
  }
  return {messages:initial.messages,deferred:prepared};
}

/** Splitting must preserve the prepared messages used to compile every downstream payload. */
function canSplitBoundary(boundary,demands,initial,byId) {
  const available = new Set(boundary.available);
  const needed = new Set(boundary.messages.filter(name => !available.has(name)));
  const supplied = messages => messages.some(name => needed.has(name));
  if (initial.deferred.includes(boundary.id) && supplied(initial.messages)) return false;
  for (const parent of byId.values()) {
    if (!parent.deferred.includes(boundary.id)) continue;
    if (supplied(parent.available) || demands.get(parent.id).some(variant =>
      variant.deferred.includes(boundary.id) && supplied(variant.messages))) return false;
  }
  if (!boundary.deferred.length) return true;

  // A conditional parent read is reusable wherever all paths to the reader supply it.
  // Follow only the outgoing imports of exports that actually prepared this message.
  const variants = demands.get(boundary.id);
  for (const name of needed) {
    const providers = variants.filter(variant => variant.messages.includes(name));
    if (providers.length === variants.length) continue;
    const pending = providers.flatMap(variant => variant.deferred);
    const visited = new Set();
    while (pending.length) {
      const id = pending.pop();
      const child = byId.get(id);
      if (!child || visited.has(id)) continue;
      if (child.messages.includes(name) && !child.available.includes(name)) return false;
      visited.add(id);
      pending.push(...child.deferred);
    }
  }
  return true;
}

async function analyzePage(context, entries, config, followDeferred, receivers) {
  const root = entries.map((entry, index) => {
    if (typeof entry === 'string') return `export * as node${index} from ${JSON.stringify(entry)};`;
    const selected = entry.exports.map((parts, binding) =>
      `export const binding${index}_${binding} = node${index}${parts.map(part => `[${JSON.stringify(part)}]`).join('')};`).join('\n');
    return `import * as node${index} from ${JSON.stringify(entry.id)};\n${selected}`;
  }).join("\n");
  const result = await build({
    configFile: false,
    root: config.root,
    logLevel: "silent",
    plugins: [{
      name: "linguini-page-analysis",
      enforce: "pre",
      async resolveId(source, importer) {
        if (source === ENTRY || source.startsWith(GRAPH) || source.startsWith(BOUNDARY)) return source;
        const parent = importer?.startsWith(GRAPH) ? importer.slice(GRAPH.length) : undefined;
        const resolved = source.startsWith("\0") || context.getModuleInfo(source)
          ? { id: source }
          : await context.resolve(source, parent, { skipSelf: false });
        if (!resolved) throw new Error(`Linguini page analysis cannot resolve ${source} from ${parent}`);
        if (resolved.id.startsWith(VIRTUAL_MESSAGE)) {
          const canonical = resolved.id.slice(VIRTUAL_MESSAGE.length).split("/").at(-1);
          return { id: MESSAGE + canonical, external: true, moduleSideEffects: false };
        }
        if (resolved.external) return resolved;
        return GRAPH + resolved.id;
      },
      async resolveDynamicImport(source, importer) {
        // A lazy application boundary is not part of its parent's initial message closure.
        if (typeof source !== 'string') return false;
        const parent = importer?.startsWith(GRAPH) ? importer.slice(GRAPH.length) : undefined;
        const resolved = await context.resolve(source,parent,{skipSelf:false});
        if (!resolved || resolved.external) return {id:source,external:true};
        if (followDeferred) return BOUNDARY + resolved.id;
        return {id:DEFERRED + Buffer.from(resolved.id).toString('base64url'),external:true};
      },
      load(id) {
        if (id === ENTRY) return root;
        if (id.startsWith(BOUNDARY)) {
          const original = id.slice(BOUNDARY.length);
          const source = JSON.stringify(GRAPH + original);
          // Analysis-only async facades preserve lazy entry identities, including pure
          // re-exports and modules also imported eagerly elsewhere in the page.
          const defaults = context.getModuleInfo(original)?.exports?.includes('default')
            ? `export {default} from ${source};` : '';
          return `await 0; export * from ${source}; ${defaults}`;
        }
        if (!id.startsWith(GRAPH)) return;
        const original = id.slice(GRAPH.length);
        const model = config.analysisModule?.(original);
        if (model !== undefined) {
          if (typeof model !== 'string') throw new TypeError(`Linguini analysis module ${original} must contain JavaScript source`);
          return model;
        }
        if (original.startsWith("\0virtual:linguini/locale-registry")) {
          return "export function acquireLocaleLoader() { return () => {}; }";
        }
        const info = context.getModuleInfo(original);
        if (!info || typeof info.code !== "string") {
          throw new Error(`Linguini page analysis needs transformed module ${original}`);
        }
        return {
          code: analysisImports(context,info.code),
          moduleSideEffects: info.moduleSideEffects,
          syntheticNamedExports: info.syntheticNamedExports,
        };
      }
    }],
    build: {
      write: false,
      lib: { entry: ENTRY, formats: ["es"], fileName: "linguini-page-analysis" },
      minify: false,
      // The async facade is an analysis boundary, not code delivered to this target.
      target: followDeferred ? 'esnext' : config.build.target,
      modulePreload: false,
      rollupOptions: {
        input: ENTRY,
        preserveEntrySignatures: "strict",
        // Inlining dynamic imports can retain their entire namespace on some hosts.
        // Keep those boundaries for demand analysis; compiled payloads remain one chunk.
        output: { format: "es", ...(followDeferred ? {} : singleChunk) }
      }
    }
  });
  const used = new Set();
  const deferred = new Set();
  const chunks = new Map((Array.isArray(result) ? result : [result]).flatMap(bundle => bundle.output)
    .filter(chunk => chunk.type === 'chunk').map(chunk => [chunk.fileName,chunk]));
  if (receivers?.size) {
    const entry = [...chunks.values()].find(chunk => chunk.isEntry);
    assertIndependentReceivers(context.parse(entry.code), entries[0].exports, receivers, MESSAGE);
  }
  const boundaries = new Map();
  for (const chunk of chunks.values()) {
    // Some hosts retain removed dependencies in metadata; the emitted program is authoritative.
    for (const imported of emittedImports(context,chunk.code)) {
      const source = imported.source?.value;
      if (typeof source !== 'string') continue;
      if (!imported.dynamic && source.startsWith(MESSAGE)) {
        used.add(Buffer.from(source.slice(MESSAGE.length),"hex").toString("utf8"));
      } else if (imported.dynamic && source.startsWith(DEFERRED)) {
        deferred.add(Buffer.from(source.slice(DEFERRED.length),'base64url').toString('utf8'));
      } else if (imported.dynamic && followDeferred) {
        const target = chunks.get(path.posix.normalize(path.posix.join(path.posix.dirname(chunk.fileName),source)));
        if (!target) continue;
        if (!target.facadeModuleId?.startsWith(BOUNDARY)) {
          throw new Error('Linguini deferred analysis requires a module facade for each lazy entry');
        }
        const id = target.facadeModuleId.slice(BOUNDARY.length);
        const previous = boundaries.get(id);
        const known = context.getModuleInfo(id)?.exports;
        // A callable `then` can replace the import's namespace during Promise resolution.
        // Opaque consumption must use source exports, not an already narrowed facade.
        const requested = [...new Set((known?.includes('then') ? known : imported.exports) ?? known ?? [])].sort();
        const exports = [...new Set([...(previous?.exports.flat() ?? []),...requested])].sort();
        if (!known || exports.some(name => !known.includes(name))) {
          throw new Error(`Linguini deferred analysis cannot resolve consumed exports of ${id}`);
        }
        const variants = previous?.variants ?? [];
        let variant = variants.find(other => JSON.stringify(other.names) === JSON.stringify(requested));
        if (!variant) {
          variant = {names:requested,receivers:new Set()};
          variants.push(variant);
        }
        if (requested.length < known.length) {
          for (const name of imported.receivers) variant.receivers.add(name);
        }
        boundaries.set(id,{id,exports:exports.map(name => [name]),variants});
      }
    }
  }
  return {messages:[...used].sort(),deferred:[...deferred].sort(),
    boundaries:[...boundaries.values()].sort((left,right) => left.id < right.id ? -1 : left.id > right.id ? 1 : 0)};
}


function graphHasMessages(context,entry) {
  const pending = [entry];
  const visited = new Set();
  while (pending.length) {
    const id = pending.pop();
    if (visited.has(id)) continue;
    visited.add(id);
    if (id.startsWith(VIRTUAL_MESSAGE)) return true;
    const info = context.getModuleInfo(id);
    if (info) pending.push(...info.importedIds,...info.dynamicallyImportedIds);
  }
  return false;
}


import {formatterBindings, planFormatterSharing} from "./formatter-sharing.js";
import {pageLiteralPlugin} from "./literal-payloads.js";
import { createHash } from "node:crypto";
import path from "node:path";
import { build, version as viteVersion } from "vite";

import { toVitePath } from "./paths.js";
import { pagePluralPlugin } from "./plural-payloads.js";
import { pageFormPlugin } from "./form-payloads.js";
import { pageArgumentPlugin } from "./argument-payloads.js";

const singleChunk = Number(viteVersion.split(".")[0]) >= 8
  ? { codeSplitting: false }
  : { inlineDynamicImports: true };

const indices = new WeakMap();

// Each message can have multiple calls, each with its own map of literal arguments.
function payloadKey(parts) {
  return JSON.stringify(parts, (_, value) => value instanceof Map ? [...value] : value);
}

export function pageMessageIndex(manifest, canonical) {
  let known = indices.get(manifest);
  if (!known) {
    known = new Map([...manifest.messages.keys()].sort().map((name, index) => [name, index]));
    indices.set(manifest, known);
  }
  return known.get(canonical);
}

export {pageMessageUsage, pageMessagePlan} from "./page-demand.js";
import {pageMessagePlan,emittedImports} from "./page-demand.js";
const ENTRY = "\0linguini-page-payload";

/** Compile initial delivery; integrations without deferred preparation keep failing closed. */
export async function compilePagePayloads(context,pages,manifest,config) {
  return (await compileBundles(context,pages,manifest,config,false)).pages;
}

/** Initial and lazy closures share one emitter and one content cache. */
export async function compilePageBundles(context,pages,manifest,config) {
  return compileBundles(context,pages,manifest,config,true);
}

async function compileBundles(context,pages,manifest,config,allowDeferred) {
  if (!manifest) throw new Error("Linguini page payloads require a native bundler manifest");
  const initial = Object.create(null);
  const deferred = Object.create(null);
  const deferredVariants = Object.create(null);
  const deferredImports = Object.create(null);
  const deferredRemainders = Object.create(null);
  const fixed = allowDeferred && manifest.inlineSingleLocale;
  const initialNames = new Map();
  const lazyNames = new Set();
  const cache = new Map();
  async function compile(names,label,literals = new Map(),sharing = new Map(),page) {
    const calls = new Map([...literals].map(([name,args]) => [pageMessageIndex(manifest,name),args]));
    const key = payloadKey([names,calls,sharing,page]);
    if (!cache.has(key)) cache.set(key,await compileClosure(context,names,manifest,config,label,calls,sharing,page));
    return cache.get(key);
  }
  // The same lazy set can serve multiple routes. A page-relative import would
  // split its URL and force a second download when those routes have different
  // initial code or formatter exports. Keep those sets independently cacheable.
  const plans = [];
  const owners = new Map();
  const standalone = new Set();
  for (const page of pages) {
    const usage = await pageMessagePlan(context,page.entries,config);
    deferredImports[page.id] = usage.deferred.map(boundary => boundary.id);
    const missing = [...new Set(usage.deferred.flatMap(boundary => boundary.messages))]
      .filter(name => !usage.messages.includes(name)).sort();
    if (missing.length && !allowDeferred) {
      throw new Error(`Linguini cannot yet prepare deferred messages ${missing.join(', ')} for page ${page.id}`);
    }
    const sets = [];
    plans.push({page, usage, sets, missing});
    if (fixed || !missing.length) continue;
    const owner = payloadKey([usage.messages, usage.literals, missing]);
    for (const boundary of usage.deferred) {
      if (boundary.messageVariants) sets.push(...boundary.messageVariants.map(v => v.additional));
      else sets.push(boundary.additional);
      for (const {full, parent, remaining} of boundary.remainders ?? []) sets.push(full, parent, remaining);
    }
    for (const names of sets) {
      const key = JSON.stringify(names);
      if (!owners.has(key)) owners.set(key, owner);
      else if (owners.get(key) !== owner) standalone.add(key);
    }
  }
  for (const {page, usage, sets, missing} of plans) {
    const linked = new Set(sets.filter(names => !standalone.has(JSON.stringify(names))).flat());
    const sharing = await planFormatterSharing(context, manifest, usage.messages, [...linked]);
    function lazy(names,label) {
      if (standalone.has(JSON.stringify(names))) return compile(names,label);
      return compile(names,label,undefined,sharing,sharing.size ? initial[page.id] : undefined);
    }
    if (fixed) {
      initialNames.set(page.id, usage.messages);
      for (const name of missing) lazyNames.add(name);
    } else if (usage.messages.length) initial[page.id] = await compile(usage.messages,page.id,usage.literals,sharing);
    const seen = new Set();
    for (const boundary of usage.deferred) {
      for (const {full,parent,remaining} of boundary.remainders ?? []) {
        const key = JSON.stringify([full,parent]);
        if (seen.has(key)) continue;
        seen.add(key);
        const label = `${page.id} deferred ${boundary.id}`;
        (deferredRemainders[page.id] ??= []).push({
          full:await lazy(full,label),parent:await lazy(parent,label),remaining:await lazy(remaining,label),
          supplied:full.filter(name=>!remaining.includes(name)).map(name=>pageMessageIndex(manifest,name)),
        });
      }
      if (boundary.messageVariants) {
        const routes = deferredVariants[boundary.id] ??= Object.create(null);
        routes[page.id] = [];
        for (const variant of boundary.messageVariants) {
          const names = variant.additional;
          routes[page.id].push({exports:variant.exports,payloads:names.length
            ? await lazy(names,`${page.id} deferred ${boundary.id}`) : Object.create(null)});
        }
        continue;
      }
      const names = boundary.additional;
      if (!names.length) continue;
      const entries = deferred[boundary.id] ??= Object.create(null);
      entries[page.id] = await lazy(names,`${page.id} deferred ${boundary.id}`);
    }
  }
  // A virtual message can be shared by an eager route and an action on another
  // route. Keep those records in the payload protocol on both paths.
  const directMessages = new Set();
  for (const [page,names] of initialNames) {
    const shared = [];
    for (const name of names) {
      if (lazyNames.has(name)) shared.push(name);
      else directMessages.add(name);
    }
    if (shared.length) initial[page] = await compile(shared,page);
  }
  return {pages:initial,deferred,...(fixed ? {directMessages} : {}),
    ...(Object.keys(deferredVariants).length ? {deferredVariants} : {}),
    ...(Object.keys(deferredRemainders).length ? {deferredRemainders} : {}),
    deferredImports,localeModule:manifest.localeHelper && toVitePath(manifest.localeHelper.file)};
}

async function compileClosure(context,names,manifest,config,label,calls,sharing,page) {
  const locales = Object.create(null);
  const compiled = new Map();
  for (const locale of manifest.effectiveLocales) {
    const leaves = names.map(name => {
      const message = manifest.messages.get(name);
      if (!message) throw new Error(`Linguini page ${label} uses unknown message ${name}`);
      const leaf = message.locales.get(locale) ?? message.locales.get(manifest.baseLocale);
      if (!leaf) throw new Error(`Linguini page ${label} has no implementation of ${name} for ${locale}`);
      return { file: leaf.module, arity: message.arity };
    });
    const imports = leaves.map(({file}, index) =>
      `import { message as m${index} } from ${JSON.stringify(toVitePath(file))};`);
    const bindings = formatterBindings(sharing.get(locale),page?.[locale]);
    const source = (bindings.entry ?? "") + imports.join("\n") + "\nexport const messages = {" + names.map((name, index) => `${pageMessageIndex(manifest, name)}:m${index}`).join(",") + "};\n";
    const result = await build({
      configFile: false,
      root: config.root,
      logLevel: "silent",
      plugins: [bindings.plugin, pageLiteralPlugin(calls), pagePluralPlugin(manifest,names,locale), pageFormPlugin(manifest,names,locale), pageArgumentPlugin(leaves), {
        name: "linguini-page-payload",
        resolveId(id) { if (id === ENTRY) return id; },
        load(id) { if (id === ENTRY) return source; }
      }],
      build: {
        write: false,
        outDir: path.resolve(config.root, config.build.outDir ?? 'dist', config.build.assetsDir, 'linguini'),
        sourcemap: Boolean(config.build.sourcemap),
        minify: config.build.minify,
        target: config.build.target,
        modulePreload: false,
        rollupOptions: {
          input: ENTRY,
          preserveEntrySignatures: "strict",
          output: { format: "es", entryFileNames: "payload.js", ...singleChunk }
        }
      }
    });
    const chunks = result.output.filter(output => output.type === "chunk");
    if (chunks.length !== 1 || emittedImports(context,chunks[0].code).some(item => !bindings.source || item.dynamic || item.source?.value !== bindings.source)) {
      throw new Error(`Linguini page ${label}/${locale} imports a dependency outside its page`);
    }
    let code = chunks[0].code.replace(/\n?\/\/# sourceMappingURL=[^\n]*\n?$/, "\n");
    let map;
    const name = encodeURIComponent(locale) + '.js';
    if (config.build.sourcemap) {
      const asset = result.output.find(output => output.type === 'asset' && output.fileName.endsWith('.js.map'));
      if (!asset) throw new Error(`Linguini page ${label}/${locale} has no source map`);
      map = JSON.parse(typeof asset.source === 'string' ? asset.source : Buffer.from(asset.source).toString('utf8'));
      map.file = name;
      const absolute = value => /^(?:[a-z][a-z\d+.-]*:|\/)/i.test(value);
      if (!map.sourceRoot || !absolute(map.sourceRoot)) {
        map.sources = map.sources.map(source => source.includes('\0') || absolute(source) ? source : '../' + source);
      }
      if (config.build.sourcemap === 'inline') {
        code += '//# sourceMappingURL=data:application/json;base64,' + Buffer.from(JSON.stringify(map)).toString('base64') + '\n';
      } else if (config.build.sourcemap !== 'hidden') {
        code += '//# sourceMappingURL=' + name + '.map\n';
      }
    }
    compiled.set(locale, {code,map});
  }
  const hash = createHash("sha256").update(JSON.stringify([...compiled])).digest("hex").slice(0, 20);
  for (const [locale, {code,map}] of compiled) {
    const fileName = `${config.build.assetsDir}/linguini/${hash}/${encodeURIComponent(locale)}.js`;
    context.emitFile({ type: "asset", fileName, source: code });
    if (map && config.build.sourcemap !== 'inline') {
      context.emitFile({type:'asset',fileName:fileName + '.map',source:JSON.stringify(map)});
    }
    locales[locale] = { file: fileName, messages: names };
  }
  return locales;
}

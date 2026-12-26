import { mkdir, writeFile } from 'node:fs/promises';
import path from 'node:path';
import MagicString from 'magic-string';
import viteLinguini, { readProjectLayout } from '@antepodeum/linguini-vite';
import { svelteAdapter } from '@antepodeum/linguini-svelte/vite';
import type { LinguiniViteOptions,LinguiniPageBundles,LinguiniPage } from '@antepodeum/linguini-vite';
import type { Plugin, ResolvedConfig } from 'vite';
import { clientPages } from './build/routes.js';
import {clientEntry} from './build/client-entry.js';
import {deferredImports,PREPARE_EXPORT,LOCALE_EXPORT,COVERAGE_EXPORT,RECORDS_EXPORT,PREPARED_EXPORT} from './build/deferred-imports.js';
import {clientNodes,isNodeCapability,SHARED_RUNTIME} from './build/client-nodes.js';
import {clientLoad,CLIENT_LOAD,CLIENT_LOAD_MODEL} from './build/client-load.js';
import {pageManifestSource} from './build/page-manifest.js';
import {deferredPagePayloads,deferredTargets,planDeferredCoverage} from './build/deferred-payloads.js';
import type {DeferredCoverage} from './build/deferred-payloads.js';
import {sharedPreparedRoutes} from './build/prepared-routes.js';

const PAGE_MANIFEST = 'virtual:linguini/page-manifest';

export type LinguiniSvelteKitOptions = Omit<LinguiniViteOptions,'adapter'>;

/** Share the compiler output path with Kit's generated TypeScript configuration. */
export async function linguiniAliases(options: Pick<LinguiniSvelteKitOptions, 'root' | 'configFile'> = {}) {
  const { generatedRoot } = await readProjectLayout(options.root ?? process.cwd(), options.configFile);
  return {
    '$linguini': path.join(generatedRoot, path.parse(svelteAdapter.entry).name),
    '$linguini/*': path.join(generatedRoot, '*'),
  };
}

export default function linguini(options: LinguiniSvelteKitOptions = {}): Plugin[] {
  let compilation: LinguiniPageBundles | undefined;
  let pageRoots: readonly LinguiniPage[] = [];
  const owners = new Set<string>();
  const hosts = new Map<string,string>();
  let sharedRuntime = false;
  let preparedRoutes = false;
  let coverage: DeferredCoverage | undefined;
  let demand: Promise<Set<string>>;
  let resolveDemand: (messages:Set<string>) => void;
  let rejectDemand: (error:unknown) => void;
  function resetDemand() {
    compilation = undefined;
    pageRoots = [];
    owners.clear();hosts.clear();
    sharedRuntime = false;
    preparedRoutes = false;
    coverage = undefined;
    demand = new Promise((resolve,reject) => {resolveDemand=resolve;rejectDemand=reject;});
    void demand.catch(() => {});
  }
  resetDemand();
  const args = [...(options.args ?? ['build'])];
  if (args.includes('build')) {
    if (!args.includes('--svelte')) args.push('--svelte');
    if (!args.includes('--svelte-host-module')) args.push('--svelte-host-module','@antepodeum/linguini-sveltekit/client');
  }
  const core = viteLinguini({...options,args,adapter:{
    ...svelteAdapter,
    pageMessages: {
      module:'@antepodeum/linguini-sveltekit/client',export:'getPageMessage',
      async resolve(canonical) {
        const deferred = await demand;
        if (compilation?.directMessages?.has(canonical)) return null;
        return deferred.has(canonical)
          ? {module:'@antepodeum/linguini-sveltekit/internal/deferred',export:'getDeferredPageMessage'}
          : {module:'@antepodeum/linguini-sveltekit/client',export:'getPageMessage'};
      },
      analysisModule(id) {
        if (isNodeCapability(id)) return 'export {};';
        if (id === CLIENT_LOAD) return CLIENT_LOAD_MODEL;
      },
    },
  }});
  let config: ResolvedConfig;
  const entry = clientEntry(async context => {
    try {
      const outputOptions = config.build.rollupOptions.output;
      const output = Array.isArray(outputOptions) ? outputOptions[0] : outputOptions;
      const pattern = output?.assetFileNames;
      if (typeof pattern !== 'string' || path.posix.dirname(pattern).includes('[')) {
        throw new Error('Unsupported SvelteKit asset output pattern for page payloads');
      }
      const pages = clientPages(context);
      pageRoots = pages;
      compilation = await core.api.compilePageBundles(context,pages,{assetsDir:path.posix.dirname(pattern),deferredVariants:true,deferredRemainders:true});
      const messages = new Set<string>();
      const nodes = new Map(pages.map(page => {
        const leaf = page.entries.at(-1);
        const id = typeof leaf === 'string' ? leaf : leaf?.id;
        if (!id) throw new Error(`Missing SvelteKit page node for ${page.id}`);
        return [page.id,id];
      }));
      for (const [route,locales] of deferredPagePayloads(compilation)) {
        if (!Object.keys(locales).length) continue;
        const owner = nodes.get(route);
        if (!owner) throw new Error(`Missing SvelteKit preparation owner for ${route}`);
        owners.add(owner);
        for (const message of Object.values(locales)[0]?.messages ?? []) messages.add(message);
      }
      preparedRoutes = sharedPreparedRoutes(context,pages,compilation);
      coverage = planDeferredCoverage(compilation);
      sharedRuntime = owners.size>1 || (owners.size>0 && preparedRoutes);
      const host = sharedRuntime ? SHARED_RUNTIME : [...owners][0];
      if (host) for (const target of deferredTargets(compilation)) hosts.set(target,host);
      if (sharedRuntime) context.emitFile({type:'chunk',id:SHARED_RUNTIME,name:'linguini-deferred',preserveSignature:'strict'});
      resolveDemand(messages);
      return 'export {};';
    } catch (error) {
      rejectDemand(error);
      throw error;
    }
  });
  function runtimeSource() {
    if (!compilation?.localeModule) throw new Error('Deferred messages require a locale runtime');
    return [
        'import {prepareDeferredPageMessages,prepareDeferredCurrentPageMessages,prepareDeferredNavigation,registerPagePreparation} from "@antepodeum/linguini-sveltekit/internal/deferred";',
        `import {getCurrentLocale,registerLocaleLoader} from ${JSON.stringify(compilation.localeModule)};`,
        'registerLocaleLoader(prepareDeferredCurrentPageMessages);',
        'registerPagePreparation(prepareDeferredNavigation);',
        `export {prepareDeferredPageMessages as ${PREPARE_EXPORT},getCurrentLocale as ${LOCALE_EXPORT}};`,
        ...(coverage ? [`export {hasDeferredPageCoverage as ${COVERAGE_EXPORT}} from "@antepodeum/linguini-sveltekit/internal/deferred";`] : []),
        ...(compilation.deferredRemainders ? [`export {hasDeferredPageRecords as ${RECORDS_EXPORT}} from "@antepodeum/linguini-sveltekit/internal/deferred";`] : []),
        ...(preparedRoutes ? [`export {hasPreparedDeferredPage as ${PREPARED_EXPORT}} from "@antepodeum/linguini-sveltekit/internal/deferred";`] : []),
    ].join('\n');
  }
  const nodes = clientNodes(async (_context,owner) => {
    await demand;
    if (!owners.has(owner)) return 'export {};';
    return sharedRuntime ? `import ${JSON.stringify(SHARED_RUNTIME)};` : runtimeSource();
  },runtimeSource);
  const loader = clientLoad(async () => {
    if ((await demand).size) return 'deferred';
    return compilation && !Object.keys(compilation.pages).length ? 'direct' : 'initial';
  }, () => !compilation || !!coverage);
  return [core,loader,entry,nodes,deferredImports(() => compilation,target => hosts.get(target) ?? '',() => pageRoots,() => coverage), {
    name: 'linguini-sveltekit-pages',
    config() {
      // Kit virtual imports and Svelte runes both need the SSR transform pipeline.
      return { ssr: { noExternal: ['@antepodeum/linguini-sveltekit', '@antepodeum/linguini-svelte'] } };
    },
    configResolved(value) { config = value; },
    buildStart() {resetDemand();},
    resolveId(id) {
      if (id !== PAGE_MANIFEST) return;
      if (config.command === 'serve') return '\0' + PAGE_MANIFEST;
      if (!config.build.ssr) throw new Error('Linguini page manifest is server-only');
      return {id:PAGE_MANIFEST,external:true};
    },
    load(id) {
      if (id === '\0' + PAGE_MANIFEST) return pageManifestSource({});
    },
    renderChunk(code,chunk) {
      if (!config.build.ssr || !code.includes(PAGE_MANIFEST)) return;
      const magic = new MagicString(code);
      const pending: unknown[] = [this.parse(code)];
      const relative = path.posix.relative(path.posix.dirname(chunk.fileName),'linguini-page-manifest.js');
      const target = relative.startsWith('.') ? relative : './' + relative;
      while (pending.length) {
        const value = pending.pop();
        if (!value || typeof value !== 'object') continue;
        const expression = value as Record<string,unknown>;
        if (expression.type === 'ImportExpression') {
          const source = expression.source as Record<string,unknown>;
          if (source.value === PAGE_MANIFEST && typeof source.start === 'number' && typeof source.end === 'number') {
            magic.overwrite(source.start,source.end,JSON.stringify(target));
          }
        }
        for (const child of Object.values(expression)) {
          if (Array.isArray(child)) pending.push(...child);
          else if (child && typeof child === 'object') pending.push(child);
        }
      }
      return {code:magic.toString(),map:magic.generateMap({hires:true})};
    },
    generateBundle: {
      order: 'post',
      async handler() {
        if (config.build.ssr) return;
        if (!compilation) throw new Error('Linguini requires a prepared SvelteKit client graph');
        const payloads = compilation.pages;
        const manifest: Record<string,Record<string,string>> = Object.create(null);
        for (const [page,locales] of Object.entries(payloads)) {
          const entries = manifest[page] = Object.create(null);
          for (const [locale,payload] of Object.entries(locales)) {
            entries[locale] = payload.file;
          }
        }
        const serverOutput = path.resolve(config.root,config.build.outDir,'../server');
        await mkdir(serverOutput,{recursive:true});
        await writeFile(path.join(serverOutput,'linguini-page-manifest.js'),pageManifestSource(manifest));
      },
    },
  }];
}

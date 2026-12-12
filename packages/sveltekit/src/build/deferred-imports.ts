import path from 'node:path';
import MagicString from 'magic-string';
import type {LinguiniPageBundles,LinguiniPage} from '@antepodeum/linguini-vite';
import {analyzeDeferredImports} from '@antepodeum/linguini-vite';
import type {Plugin,Rollup} from 'vite';
import {CLIENT_ENTRY} from './client-entry.js';
import {projectDeferredReads} from './deferred-projection.js';
import {deferredCallPayloads,deferredTargets,remainingPayloads} from './deferred-payloads.js';
import type {DeferredCoverage,LocalePayloads} from './deferred-payloads.js';

export const PREPARE_EXPORT = '__linguiniPrepare';
export const LOCALE_EXPORT = '__linguiniLocale';
export const COVERAGE_EXPORT = '__linguiniCovered';
export const RECORDS_EXPORT = '__linguiniRecords';
export const PREPARED_EXPORT = '__linguiniPrepared';

/** Lower after shaking, preserving the host's namespace consumption and native live bindings. */
export function deferredImports(bundles: () => LinguiniPageBundles | undefined,host:(target:string)=>string = () => CLIENT_ENTRY,pages:()=>readonly LinguiniPage[] = () => [],coverage:()=>DeferredCoverage | undefined = () => undefined): Plugin {
  const observed = new Set<string>();
  return {
    name:'linguini-sveltekit-deferred-imports',
    apply:'build',
    buildStart() {observed.clear();},
    transform(code,id,options) {
      if (options?.ssr || id.includes('/node_modules/') || !/\.[cm]?js$/.test(id)) return;
      return projectDeferredReads(this,code);
    },
    renderChunk(code,chunk,_options,meta) {
      const plan = bundles();
      if (!plan) return;
      const targets=deferredTargets(plan);
      if (!targets.length) return;
      const targetIds=new Set(targets);
      for (const target of targets) {
        const importers = this.getModuleInfo(target)?.dynamicImporters ?? [];
        if (Object.hasOwn(chunk.modules,target) && importers.some(id => Object.hasOwn(chunk.modules,id))) {
          throw new Error(`Linguini cannot yet prepare deferred messages through an inlined import of ${target}`);
        }
      }
      const allocate = allocator(code);
      const prepare = allocate('__linguiniPrepareBoundary');
      const locale = allocate('__linguiniBoundaryLocale');
      const covered = allocate('__linguiniCoveredBoundary');
      const records = allocate('__linguiniBoundaryRecords');
      const prepared = allocate('__linguiniPreparedBoundary');
      const magic = new MagicString(code);
      const imports = new Set<string>();
      const helpers = new Map([[PREPARE_EXPORT,prepare],[LOCALE_EXPORT,locale]]);
      const declarations: string[] = [];
      const directories = new Map<string,string>();
      const descriptors = new Map<string,string>();
      const coverageLists = new Map<string,string>();
      function directoryBinding(locales:Record<string,{file:string}>,route:string): string {
        const file = Object.values(locales)[0]?.file;
        if (!file) throw new Error(`Missing deferred message payload for ${route}`);
        const directory = relative(chunk.fileName,path.posix.dirname(file)) + '/';
        let binding = directories.get(directory);
        if (!binding) {
          binding = allocate('__linguiniDirectory' + directories.size);
          directories.set(directory,binding);
          declarations.push(`const ${binding}=new URL(${JSON.stringify(directory)},import.meta.url).href;`);
        }
        return binding;
      }
      function binding(bindings:Map<string,string>,prefix:string,source:string): string {
        let name=bindings.get(source);
        if (!name) {
          name=allocate(prefix+bindings.size);
          bindings.set(source,name);
          declarations.push(`const ${name}=${source};`);
        }
        return name;
      }
      function descriptor(routes:[string,LocalePayloads][]): string {
        const entries=routes.map(([route,locales]) =>
          `${JSON.stringify(route)}:${Object.keys(locales).length?directoryBinding(locales,route):'false'}`);
        return binding(descriptors,'__linguiniBoundary',`{${entries.join(',')}}`);
      }
      function list(source:string): string {
        helpers.set(COVERAGE_EXPORT,covered);
        return binding(coverageLists,'__linguiniCoverage',source);
      }
      function preparation(boundary:string,routes:[string,LocalePayloads][]) {
        const key=coveragePlan && coverageSource(coveragePlan,routes,directoryBinding);
        const covering=key && list(key);
        return {covering,call:`${prepare}(${boundary},${locale}${covering?','+covering:''})`};
      }
      const roots = pages();
      const scopes = pageScopes(roots,chunk.fileName,meta.chunks,plan.deferredImports);
      let changed = false;
      const coveragePlan = coverage();
      const isPreloadHelper = (source:string,name:string) => {
        const file=path.posix.normalize(path.posix.join(path.posix.dirname(chunk.fileName),source));
        const helper=meta.chunks[file];
        return !!helper && helper.exports.length===1 && helper.exports[0]===name
          && Object.keys(helper.modules).length===1 && Object.hasOwn(helper.modules,'\0vite/preload-helper.js');
      };
      for (const expression of analyzeDeferredImports(this,code,isPreloadHelper).reverse()) {
        const file = path.posix.normalize(path.posix.join(path.posix.dirname(chunk.fileName),expression.source));
        const dependency = file && meta.chunks[file];
        const target = plannedChunkTarget(dependency||undefined,targetIds);
        if (target && targets.includes(target)) {
          // A shared Rollup chunk without a facade exposes the module as a namespace export.
          const names = dependency && !dependency.facadeModuleId && dependency.isDynamicEntry
            ? expression.projectedExports ?? expression.exports
            : expression.exports;
          const selected=deferredCallPayloads(plan,target,names,roots.length?scopes:undefined);
          const selectedRoutes=Object.entries(selected);
          const payloadRoutes=selectedRoutes.filter(([,locales])=>Object.keys(locales).length);
          if (roots.length && !scopes.size) throw new Error(`Linguini cannot identify the pages using deferred caller ${chunk.fileName}`);
          if ([...scopes].some(route => !Object.hasOwn(selected,route))) {
            throw new Error(`Linguini cannot yet prepare deferred messages from a caller shared with an unrelated page: ${target}`);
          }
          if (selectedRoutes.length && !payloadRoutes.length) continue;
          const entry = Object.values(meta.chunks).find(item => item.facadeModuleId === host(target));
          if (!entry) throw new Error(`Missing SvelteKit preparation owner for ${target}`);
          const boundary=descriptor(selectedRoutes);
          const original = code.slice(expression.start,expression.end);
          const full=preparation(boundary,payloadRoutes);
          let load=full.call;
          for (const {route,supplied,remaining} of remainingPayloads(plan,payloadRoutes)) {
            helpers.set(RECORDS_EXPORT,records);
            const keys=binding(coverageLists,'__linguiniKeys',JSON.stringify(supplied));
            const ready=`${records}(${JSON.stringify(route)},${locale}(),${keys})`;
            const smaller:[string,LocalePayloads][]=[[route,remaining]];
            const {call}=preparation(descriptor(smaller),smaller);
            load=`(${ready}?${call}:${load})`;
          }
          let replacement=`${load}.then(() => ${original})`;
          if (full.covering) replacement=`(${covered}(${full.covering},${locale}())?${original}:${replacement})`;
          if(payloadRoutes.length!==selectedRoutes.length) {
            if(!entry.exports.includes(PREPARED_EXPORT)) throw new Error(`Linguini cannot determine shared deferred caller ownership before chunking: ${target}`);
            replacement=`(${prepared}(${boundary})?${original}:${replacement})`;
            helpers.set(PREPARED_EXPORT,prepared);
          }
          magic.overwrite(expression.start,expression.end,replacement);
          imports.add(entry.fileName);
          observed.add(target);
          changed = true;
        }
      }
      if (!changed) return;
      if (imports.size !== 1) throw new Error('Linguini deferred callers require one preparation owner');
      const [file] = imports;
      const bindings=[...helpers].map(([name,local])=>`${name} as ${local}`).join(',');
      magic.prepend(`import {${bindings}} from ${JSON.stringify(relative(chunk.fileName,file))};\n${declarations.join('\n')}\n`);
      // Rollup supports mutable import metadata; Rolldown's render metadata is read-only.
      const metadata = chunk as typeof chunk & {importedBindings?:Record<string,string[]>};
      if (metadata.importedBindings && Object.getOwnPropertyDescriptor(chunk,'imports')?.writable
        && Object.getOwnPropertyDescriptor(chunk,'importedBindings')?.writable) {
        chunk.imports = [...new Set([...chunk.imports,file])];
        metadata.importedBindings = {...metadata.importedBindings,[file]:[...new Set([
          ...(metadata.importedBindings[file] ?? []),...helpers.keys(),
        ])]};
      }
      return {code:magic.toString(),map:magic.generateMap({hires:true})};
    },
    generateBundle() {
      const plan=bundles();
      for (const target of plan?deferredTargets(plan):[]) {
        if (!observed.has(target)) throw new Error(`Linguini cannot lower deferred message preparation for ${target}`);
      }
    },
  };
}

/** Only link covering directories belonging to the selected routes and exports. */
function coverageSource(
  plan: DeferredCoverage,
  routes: [string,Record<string,{file:string}>][],
  directory: (locales:Record<string,{file:string}>,route:string) => string,
): string | undefined {
  const lists: string[] = [];
  for (const [route,locales] of routes) {
    const file = Object.values(locales)[0]?.file;
    const matches = file && plan.get(route)?.get(file);
    if (!matches) continue;
    const candidates = matches.map(payloads => directory(payloads,route)).sort();
    lists.push(`${JSON.stringify(route)}:[${candidates.join(',')}]`);
  }
  if (lists.length) return `{${lists.join(',')}}`;
}

function allocator(code:string): (prefix:string)=>string {
  const used = new Set<string>();
  return prefix => {
    let name = prefix;
    for (let index = 0; code.includes(name) || used.has(name); index++) name = prefix + index;
    used.add(name);
    return name;
  };
}

function relative(importer: string,target: string): string {
  const value = path.posix.relative(path.posix.dirname(importer),target);
  if (!value) return '.';
  return value.startsWith('.') ? value : './' + value;
}

function pageScopes(pages:readonly LinguiniPage[],file:string,chunks:Record<string,Rollup.RenderedChunk>,planned?:Record<string,readonly string[]>): Set<string> {
  const scopes = new Set<string>();
  for (const page of pages) {
    const roots = new Set(page.entries.map(entry => typeof entry === 'string' ? entry : entry.id));
    const pending = Object.values(chunks).filter(chunk => chunk.facadeModuleId && roots.has(chunk.facadeModuleId)).map(chunk => chunk.fileName);
    const visited = new Set<string>();
    const allowed = new Set(planned?.[page.id] ?? []);
    while (pending.length) {
      const current = pending.pop()!;
      if (visited.has(current)) continue;
      visited.add(current);
      if (current === file) {scopes.add(page.id);break;}
      for (const imported of chunks[current]?.imports ?? []) {
        const dependency = chunks[imported] ? imported : path.posix.normalize(path.posix.join(path.posix.dirname(current),imported));
        if (chunks[dependency]) pending.push(dependency);
      }
      for (const imported of chunks[current]?.dynamicImports ?? []) {
        const dependency = chunks[imported] ? imported : path.posix.normalize(path.posix.join(path.posix.dirname(current),imported));
        if (plannedChunkTarget(chunks[dependency],allowed)) pending.push(dependency);
      }
    }
  }
  return scopes;
}

/** Rollup can share a deferred chunk with its consumer and omit its facade identity. */
function plannedChunkTarget(chunk:Rollup.RenderedChunk|undefined,planned:ReadonlySet<string>): string|undefined {
  if(!chunk) return;
  const targets=Object.keys(chunk.modules).filter(id=>planned.has(id));
  if(targets.length>1) throw new Error(`Linguini cannot identify a single deferred boundary in merged chunk ${chunk.fileName}`);
  if(chunk.facadeModuleId) return planned.has(chunk.facadeModuleId)?chunk.facadeModuleId:undefined;
  return targets[0];
}

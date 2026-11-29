import path from 'node:path';
import MagicString from 'magic-string';
import type {LinguiniPageBundles,LinguiniPage} from '@antepodeum/linguini-vite';
import {analyzeDeferredImports} from '@antepodeum/linguini-vite';
import type {Plugin,Rollup} from 'vite';
import {CLIENT_ENTRY} from './client-entry.js';
import {deferredCallPayloads,deferredTargets,coveringDeferredPayloads} from './deferred-payloads.js';

export const PREPARE_EXPORT = '__linguiniPrepare';
export const LOCALE_EXPORT = '__linguiniLocale';
export const COVERAGE_EXPORT = '__linguiniCovered';

/** Lower after shaking, preserving the host's namespace consumption and native live bindings. */
export function deferredImports(bundles: () => LinguiniPageBundles | undefined,host:(target:string)=>string = () => CLIENT_ENTRY,pages:()=>readonly LinguiniPage[] = () => [],coverage:()=>boolean = () => false): Plugin {
  const observed = new Set<string>();
  return {
    name:'linguini-sveltekit-deferred-imports',
    apply:'build',
    buildStart() {observed.clear();},
    renderChunk(code,chunk,_options,meta) {
      const plan = bundles();
      if (!plan) return;
      const targets=deferredTargets(plan);
      if (!targets.length) return;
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
      const magic = new MagicString(code);
      const imports = new Set<string>();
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
      const roots = pages();
      const scopes = pageScopes(roots,chunk.fileName,meta.chunks,plan.deferredImports);
      let changed = false;
      let usesCoverage = false;
      for (const expression of analyzeDeferredImports(this,code).reverse()) {
        const file = path.posix.normalize(path.posix.join(path.posix.dirname(chunk.fileName),expression.source));
        const dependency = file && meta.chunks[file];
        const target = dependency && dependency.facadeModuleId;
        if (target && targets.includes(target)) {
          const selected=deferredCallPayloads(plan,target,expression.exports,roots.length?scopes:undefined);
          const selectedRoutes=Object.entries(selected);
          if (selectedRoutes.length && selectedRoutes.every(([,locales])=>!Object.keys(locales).length)) continue;
          const entry = Object.values(meta.chunks).find(item => item.facadeModuleId === host(target));
          if (!entry) throw new Error(`Missing SvelteKit preparation owner for ${target}`);
          if (roots.length && !scopes.size) throw new Error(`Linguini cannot identify the pages using deferred caller ${chunk.fileName}`);
          if ([...scopes].some(route => !Object.hasOwn(selected,route)||!Object.keys(selected[route]).length)) {
            throw new Error(`Linguini cannot yet prepare deferred messages from a caller shared with an unrelated page: ${target}`);
          }
          const routes = selectedRoutes.map(([route,locales]) => {
            return `${JSON.stringify(route)}:${directoryBinding(locales,route)}`;
          });
          const source = routes.join(',');
          let descriptor = descriptors.get(source);
          if (!descriptor) {
            descriptor = allocate('__linguiniBoundary' + descriptors.size);
            descriptors.set(source,descriptor);
            declarations.push(`const ${descriptor}={${source}};`);
          }
          const original = code.slice(expression.start,expression.end);
          let replacement=`${prepare}(${descriptor},${locale}).then(() => ${original})`;
          if (coverage() && selectedRoutes.length===1) {
            const [route,locales]=selectedRoutes[0];
            const candidates=coveringDeferredPayloads(plan,route,locales).map(payloads=>directoryBinding(payloads,route));
            if (candidates.length) {
              const key=candidates.join(',');
              let list=coverageLists.get(key);
              if (!list) {
                list=allocate('__linguiniCoverage' + coverageLists.size);
                coverageLists.set(key,list);
                declarations.push(`const ${list}=[${key}];`);
              }
              replacement=`(${covered}(${descriptor},${list},${locale}())?${original}:${replacement})`;
              usesCoverage=true;
            }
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
      magic.prepend(`import {${PREPARE_EXPORT} as ${prepare},${LOCALE_EXPORT} as ${locale}${usesCoverage?`,${COVERAGE_EXPORT} as ${covered}`:''}} from ${JSON.stringify(relative(chunk.fileName,file))};\n${declarations.join('\n')}\n`);
      // Rollup supports mutable import metadata; Rolldown's render metadata is read-only.
      const metadata = chunk as typeof chunk & {importedBindings?:Record<string,string[]>};
      if (metadata.importedBindings && Object.getOwnPropertyDescriptor(chunk,'imports')?.writable
        && Object.getOwnPropertyDescriptor(chunk,'importedBindings')?.writable) {
        chunk.imports = [...new Set([...chunk.imports,file])];
        metadata.importedBindings = {...metadata.importedBindings,[file]:[...new Set([
          ...(metadata.importedBindings[file] ?? []),PREPARE_EXPORT,LOCALE_EXPORT,...(usesCoverage?[COVERAGE_EXPORT]:[]),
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
        const target = chunks[dependency]?.facadeModuleId;
        if (target && allowed.has(target)) pending.push(dependency);
      }
    }
  }
  return scopes;
}

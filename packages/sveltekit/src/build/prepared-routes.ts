import type {LinguiniPage,LinguiniPageBundles} from '@antepodeum/linguini-vite';
import type {Rollup} from 'vite';
import {mixedDeferredRoutes} from './deferred-payloads.js';

/** Source ownership keeps optional route queries out of separate page callers. */
export function sharedPreparedRoutes(context:Pick<Rollup.PluginContext,'getModuleInfo'>,pages:readonly LinguiniPage[],plan:LinguiniPageBundles): boolean {
  const groups=[...mixedDeferredRoutes(plan)];
  if(!groups.length) return false;
  const routes=new Set(groups.flatMap(group=>[...group.initial,...group.additional]));
  const targets=new Set(groups.map(group=>group.target));
  const callers=new Map<string,Set<string>>();
  const modules=new Map<string,Set<string>>();
  for(const page of pages) {
    if(!routes.has(page.id)) continue;
    const allowed=new Set(plan.deferredImports?.[page.id]??[]);
    const pending=page.entries.map(entry=>typeof entry==='string'?entry:entry.id);
    const visited=new Set<string>();
    while(pending.length) {
      const id=pending.pop()!;
      if(visited.has(id)) continue;
      visited.add(id);
      const info=context.getModuleInfo(id);
      pending.push(...(info?.importedIds??[]));
      // Forward dependencies are complete here; Rolldown fills reverse importers later.
      for(const target of info?.dynamicallyImportedIds??[]) {
        if(targets.has(target)) {
          let imported=callers.get(target);
          if(!imported) callers.set(target,imported=new Set());
          imported.add(id);
        }
        if(allowed.has(target)) pending.push(target);
      }
    }
    modules.set(page.id,visited);
  }
  return groups.some(group=>[...(callers.get(group.target)??[])].some(importer=>
    [...group.initial].some(route=>modules.get(route)?.has(importer))
    && [...group.additional].some(route=>modules.get(route)?.has(importer))));
}

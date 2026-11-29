import type {LinguiniPageBundles,LinguiniPagePayload} from '@antepodeum/linguini-vite';

type LocalePayloads = Record<string,LinguiniPagePayload>;

export function deferredTargets(plan:LinguiniPageBundles): string[] {
  return [...new Set([...Object.keys(plan.deferred),...Object.keys(plan.deferredVariants??{})])];
}

export function* deferredPagePayloads(plan:LinguiniPageBundles): Generator<[string,LocalePayloads]> {
  for(const routes of Object.values(plan.deferred)) yield* Object.entries(routes);
  for(const routes of Object.values(plan.deferredVariants??{})) {
    for(const [route,variants] of Object.entries(routes)) {
      for(const variant of variants) yield [route,variant.payloads];
    }
  }
}

/** Resolve one emitted import without merging distinct message closures. */
export function deferredCallPayloads(plan:LinguiniPageBundles,target:string,exports:readonly string[]|undefined,scopes?:ReadonlySet<string>): Record<string,LocalePayloads> {
  const result:Record<string,LocalePayloads> = Object.create(null);
  for(const [route,payloads] of Object.entries(plan.deferred[target]??{})) {
    if(!scopes||scopes.has(route)) result[route]=payloads;
  }
  for(const [route,variants] of Object.entries(plan.deferredVariants?.[target]??{})) {
    if(scopes&&!scopes.has(route)) continue;
    const key=exports&&JSON.stringify([...new Set(exports)].sort());
    const selected=key&&variants.find(variant=>JSON.stringify([...new Set(variant.exports)].sort())===key);
    if(!selected) throw new Error(`Linguini cannot determine call-site exports for deferred messages in ${target}`);
    result[route]=selected.payloads;
  }
  return result;
}

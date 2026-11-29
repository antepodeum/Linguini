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

interface DeferredGroup {
  route:string;
  payloads:LocalePayloads;
  messages:Set<string>;
}

function deferredGroups(plan:LinguiniPageBundles): DeferredGroup[] {
  const groups:DeferredGroup[]=[];
  const seen=new Set<string>();
  for (const [route,payloads] of deferredPagePayloads(plan)) {
    const payload=Object.values(payloads)[0];
    if (!payload) continue;
    const key=JSON.stringify([route,payload.file]);
    if (seen.has(key)) continue;
    seen.add(key);
    groups.push({route,payloads,messages:new Set(payload.messages)});
  }
  return groups;
}

function covers(candidate:DeferredGroup,required:DeferredGroup): boolean {
  if (candidate.route!==required.route || candidate.messages.size<=required.messages.size) return false;
  for (const message of required.messages) if (!candidate.messages.has(message)) return false;
  return true;
}

/** Keep the optional cache query in one owning page until shared-call ownership is exact. */
export function hasDeferredCoverage(plan:LinguiniPageBundles): boolean {
  const groups=deferredGroups(plan);
  return new Set(groups.map(group=>group.route)).size===1
    && groups.some(required=>groups.some(candidate=>covers(candidate,required)));
}

export function coveringDeferredPayloads(plan:LinguiniPageBundles,route:string,payloads:LocalePayloads): LocalePayloads[] {
  const payload=Object.values(payloads)[0];
  if (!payload) return [];
  const required={route,payloads,messages:new Set(payload.messages)};
  return deferredGroups(plan).filter(candidate=>covers(candidate,required)).map(candidate=>candidate.payloads);
}

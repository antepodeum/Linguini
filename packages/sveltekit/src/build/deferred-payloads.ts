import type {LinguiniPageBundles,LinguiniPagePayload} from '@antepodeum/linguini-vite';

export type LocalePayloads = Record<string,LinguiniPagePayload>;
const selectionKey=(exports:readonly string[])=>JSON.stringify([...new Set(exports)].sort());

export function deferredTargets(plan:LinguiniPageBundles): string[] {
  return [...new Set([...Object.keys(plan.deferred),...Object.keys(plan.deferredVariants??{})])];
}

export function* deferredPagePayloads(plan:LinguiniPageBundles): Generator<[string,LocalePayloads]> {
  for(const routes of Object.values(plan.deferred)) yield* Object.entries(routes);
  for(const [route,choices] of Object.entries(plan.deferredRemainders??{})) {
    for(const choice of choices) yield [route,choice.remaining];
  }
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
    const key=exports&&selectionKey(exports);
    const selected=key&&variants.find(variant=>selectionKey(variant.exports)===key);
    if(!selected) throw new Error(`Linguini cannot determine call-site exports for deferred messages in ${target}`);
    result[route]=selected.payloads;
  }
  for(const [route,targets] of Object.entries(plan.deferredImports??{})) {
    if(scopes&&!scopes.has(route)) continue;
    // A planned boundary without an additional payload is already covered by its parents.
    if(targets.includes(target)&&!Object.hasOwn(result,route)) result[route]=Object.create(null);
  }
  return result;
}

/** The linker wraps each choice around the previous one, so the smallest wins. */
export function* remainingPayloads(plan:LinguiniPageBundles,routes:[string,LocalePayloads][]) {
  if (!plan.deferredRemainders) return;
  for (const [route,payloads] of routes) {
    const choices=plan.deferredRemainders[route];
    if (!choices) continue;
    const pending: {remaining:LocalePayloads;supplied:number[]}[]=[{remaining:payloads,supplied:[]}];
    const seen=new Set<string>();
    for (const current of pending) {
      const full=Object.values(current.remaining)[0];
      for (const choice of choices) {
        if (Object.values(choice.full)[0].file!==full.file) continue;
        const next=Object.values(choice.remaining)[0];
        if (next.messages.length>=full.messages.length) throw new Error('Invalid deferred remainder for '+route);
        // The same remainder always omits the same records, independent of
        // which combination of ancestor payloads supplied them.
        if (seen.has(next.file)) continue;
        if (!choice.supplied || choice.supplied.length!==full.messages.length-next.messages.length) {
          throw new Error('Missing deferred record keys for '+route+'; update @antepodeum/linguini-vite');
        }
        seen.add(next.file);
        pending.push({remaining:choice.remaining,supplied:[...current.supplied,...choice.supplied]});
      }
    }
    const matches=pending.slice(1);
    matches.sort((a,b)=>Object.values(b.remaining)[0].messages.length-Object.values(a.remaining)[0].messages.length);
    for (const {supplied,remaining} of matches) yield {route,supplied,remaining};
  }
}

/** Mixed callers need a neutral preparation owner and an initial-payload fast path. */
export function hasPreparedDeferredRoutes(plan:LinguiniPageBundles): boolean {
  return mixedDeferredRoutes(plan).next().done===false;
}

/** Keep export selections separate: uniformly prepared/additional calls need no route query. */
export function* mixedDeferredRoutes(plan:LinguiniPageBundles): Generator<{target:string;initial:Set<string>;additional:Set<string>}> {
  for(const target of deferredTargets(plan)) {
    const selections=new Set(Object.values(plan.deferredVariants?.[target]??{}).flatMap(variants=>variants.map(variant=>selectionKey(variant.exports))));
    for(const key of selections.size?selections:[undefined]) {
      const initial=new Set<string>(),additional=new Set<string>();
      for(const [route,targets] of Object.entries(plan.deferredImports??{})) {
        if(!targets.includes(target)) continue;
        const variants=plan.deferredVariants?.[target]?.[route];
        const selected=variants?.find(variant=>selectionKey(variant.exports)===key);
        if(variants&&!selected) continue;
        const payloads=selected?.payloads??plan.deferred[target]?.[route];
        (payloads&&Object.keys(payloads).length?additional:initial).add(route);
      }
      if(initial.size&&additional.size) yield {target,initial,additional};
    }
  }
}

interface DeferredGroup {
  file: string;
  payloads: LocalePayloads;
  messages: Set<string>;
}

type PayloadCoverage = ReadonlyMap<string, readonly LocalePayloads[]>;
export type DeferredCoverage = ReadonlyMap<string, PayloadCoverage>;

/** A payload can cover a later action only on a route where both are reachable. */
export function planDeferredCoverage(plan: LinguiniPageBundles): DeferredCoverage | undefined {
  const routes = new Map<string, Map<string,DeferredGroup>>();
  for (const [route,payloads] of deferredPagePayloads(plan)) {
    const payload = Object.values(payloads)[0];
    if (!payload) continue;
    let groups = routes.get(route);
    if (!groups) routes.set(route,groups = new Map());
    if (!groups.has(payload.file)) {
      groups.set(payload.file, {file:payload.file, payloads, messages:new Set(payload.messages)});
    }
  }
  const coverage = new Map<string,PayloadCoverage>();
  for (const [route,groups] of routes) {
    const matches = coveringPayloads(groups);
    if (matches.size) coverage.set(route,matches);
  }
  return coverage.size ? coverage : undefined;
}

function coveringPayloads(groups: ReadonlyMap<string,DeferredGroup>): PayloadCoverage {
  const result = new Map<string,LocalePayloads[]>();
  for (const required of groups.values()) {
    for (const candidate of groups.values()) {
      if (candidate.messages.size <= required.messages.size || !covers(candidate.messages, required.messages)) continue;
      const matches = result.get(required.file);
      if (matches) matches.push(candidate.payloads);
      else result.set(required.file, [candidate.payloads]);
    }
  }
  return result;
}

function covers(candidate: ReadonlySet<string>, required: ReadonlySet<string>): boolean {
  for (const message of required) if (!candidate.has(message)) return false;
  return true;
}

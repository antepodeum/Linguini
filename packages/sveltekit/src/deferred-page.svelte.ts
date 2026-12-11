import {page} from '$app/state';
import {getPageMessage,preparePageMessages} from './page.svelte.js';
import type {PageMessages} from './message-payload.js';

interface RequestContext {locale:string}
interface DeferredDirectory {
  ready:string|false;
  pending?:{locale:string;promise:Promise<void>};
}
interface DeferredRequest {
  active:Map<string,DeferredDirectory>;
  messages:Map<string,Record<string,unknown>>;
}
const deferred = new WeakMap<RequestContext,DeferredRequest>();

function emptyRequest(): DeferredRequest {
  return {active:new Map(),messages:new Map()};
}

function requestContext(): RequestContext | undefined {
  return (page.data as {linguini?:RequestContext}).linguini;
}

/** Only the build-linked capability module registers this loader. */
export async function prepareDeferredCurrentPageMessages(locale: string): Promise<void> {
  const request = requestContext();
  const state = request && deferred.get(request);
  if (!request || !state) return;
  let pending: Promise<void>[] | undefined;
  for (const [directory,entry] of state.active) {
    const task = prepareDirectory(request,state,directory,entry,locale);
    if (task) (pending ??= []).push(task);
  }
  if (pending) await Promise.all(pending);
}

type Coverage = Readonly<Record<string,readonly string[]>>;

export async function prepareDeferredPageMessages(routes: Readonly<Record<string,string>>,getLocale: () => string,coverage?:Coverage): Promise<void> {
  const request = requestContext();
  const route = page.route.id;
  const directory = route && Object.hasOwn(routes,route) ? routes[route] : undefined;
  if (!request || !route || !directory) throw abortedDeferred();
  const covering = coverage && Object.hasOwn(coverage,route) ? coverage[route] : undefined;
  let state = deferred.get(request);
  if (!state) {
    state = emptyRequest();
    deferred.set(request,state);
  }
  const entry = state.active.get(directory) ?? {ready:false};
  try {
    for (;;) {
      const locale = getLocale();
      const ready = entry.ready === locale;
      const covered = !ready && covering && await preparePendingCoverage(request,state,route,covering,locale);
      if (requestContext() !== request || page.route.id !== route) throw abortedDeferred();
      if (covering && getLocale() !== locale) continue;
      if (ready) return;
      if (!covered) {
        const task = prepareDirectory(request,state,directory,entry,locale);
        if (task) await task;
      }
      if (requestContext() !== request || page.route.id !== route) throw abortedDeferred();
      if (getLocale() === locale) return;
    }
  } catch (error) {
    if (entry.ready === false) state.active.delete(directory);
    throw error;
  }
}

function prepareDirectory(request: RequestContext,state: DeferredRequest,directory: string,entry: DeferredDirectory,locale: string): Promise<void> | undefined {
  if (entry.ready === locale) return;
  if (entry.pending?.locale === locale) return entry.pending.promise;
  const promise = directoryMessages(directory,locale).then(messages => {
    if (requestContext() === request) storeDirectory(state,directory,entry,locale,messages);
  });
  const pending = {locale,promise};
  entry.pending = pending;
  state.active.set(directory,entry);
  return promise.finally(() => {
    if (entry.pending === pending) entry.pending = undefined;
  });
}

/** Join only a build-proven superset already loading in this request and locale. */
async function preparePendingCoverage(request:RequestContext,state:DeferredRequest,route:string|null,covering:readonly string[],locale:string): Promise<boolean> {
  for (const directory of covering) {
    const entry = state.active.get(directory);
    if (!entry) continue;
    if (entry.ready === locale) return true;
    if (entry.pending?.locale !== locale) continue;
    try {
      await entry.pending.promise;
    } catch {
      // An unrelated message in the larger payload must not prevent this subset's own load.
      continue;
    }
    if (requestContext() !== request || page.route.id !== route) throw abortedDeferred();
    return true;
  }
  return false;
}

function directoryMessages(directory:string,locale:string): Promise<PageMessages> {
  return preparePageMessages({url:directory + encodeURIComponent(locale) + '.js'},locale);
}

function storeDirectory(state:DeferredRequest,directory:string,entry:DeferredDirectory,locale:string,messages:PageMessages): void {
  let values = state.messages.get(locale);
  if (!values) {
    values = Object.create(null) as Record<string,unknown>;
    state.messages.set(locale,values);
  }
  const source = messages as Readonly<Record<string,unknown>>;
  for (const key of Object.keys(messages)) {
    if (!Object.hasOwn(values,key)) values[key] = source[key];
  }
  entry.ready = locale;
  state.active.set(directory,entry);
}

/** Prepare a fresh metadata identity before Kit publishes a reused page component. */
export async function prepareDeferredNavigation<Context extends RequestContext>(incoming:Context,route:string|null|undefined): Promise<Context> {
  const next = {...incoming};
  const current = requestContext();
  const previous = current && route === page.route.id ? deferred.get(current) : undefined;
  if (!previous?.active.size) return next;
  const state = emptyRequest();
  deferred.set(next,state);
  await Promise.all([...previous.active.keys()].map(async directory => {
    const messages = await directoryMessages(directory,incoming.locale);
    storeDirectory(state,directory,{ready:false},incoming.locale,messages);
  }));
  return next;
}

function abortedDeferred(): Error {
  const error = new Error('Linguini deferred import no longer belongs to the active page');
  error.name = 'AbortError';
  return error;
}

export function getDeferredPageMessage(canonical: number,locale: string): unknown {
  const request = requestContext();
  const additional = request && deferred.get(request)?.messages.get(locale);
  if (additional && Object.hasOwn(additional,canonical)) return additional[canonical];
  return getPageMessage(canonical,locale);
}

/** A completed, active superset also prepares its subsets for the same request and locale. */
export function hasDeferredPageCoverage(coverage:Coverage,locale:string): boolean {
  const route=page.route.id;
  if (!route || !Object.hasOwn(coverage,route)) return false;
  const request=requestContext();
  const state=request&&deferred.get(request);
  if (!state) return false;
  const directories=coverage[route];
  for (let index=0;index<directories.length;index++) {
    if (state.active.get(directories[index])?.ready === locale) return true;
  }
  return false;
}

/** False marks a build-proven parent closure, rather than missing ownership. */
export function hasPreparedDeferredPage(routes:Readonly<Record<string,string|false>>): boolean {
  const route=page.route.id;
  return Boolean(requestContext() && route && Object.hasOwn(routes,route) && routes[route]===false);
}

import {page} from '$app/state';
import {coverageEnabled} from './deferred-capabilities.js';
import {getPageMessage,preparePageMessages} from './page.svelte.js';
import type {PageMessages} from './message-payload.js';

export {registerPagePreparation} from './message-payload.js';

interface RequestContext {locale:string}
interface DeferredDirectory {
  ready:string|false;
  covering?:readonly string[];
  pending?:Map<string,Promise<void>>;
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
  if (state) await prepareActive(state,state,locale,request);
}

// A larger action may have become active after a smaller one. Only successful
// loads establish coverage. An incoming navigation gets private readiness state.
async function prepareActive(previous:DeferredRequest,state:DeferredRequest,locale:string,request?:RequestContext): Promise<void> {
  let pending: Promise<void>[] | undefined;
  for (const [directory,entry] of previous.active) {
    if (coverageEnabled && entry.covering?.some(key => previous.active.get(key)?.ready)) continue;
    const target:DeferredDirectory = previous === state ? entry
      : coverageEnabled ? {ready:false,covering:entry.covering} : {ready:false};
    const task = prepareDirectory(request,state,directory,target,locale);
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
  const covering = coverageEnabled && coverage && Object.hasOwn(coverage,route) ? coverage[route] : undefined;
  let state = deferred.get(request);
  if (!state) {
    state = emptyRequest();
    deferred.set(request,state);
  }
  for (;;) {
    const locale = getLocale();
    if (state.active.get(directory)?.ready === locale) return;
    if (coverageEnabled && covering) {
      const covered = await preparePendingCoverage(state,covering,locale);
      if (requestContext() !== request || page.route.id !== route) throw abortedDeferred();
      if (getLocale() !== locale) continue;
      if (covered) return;
    }
    // A concurrent call can activate the directory while we wait for coverage.
    const entry = state.active.get(directory) ?? (coverageEnabled ? {ready:false,covering} : {ready:false});
    await prepareDirectory(request,state,directory,entry,locale);
    if (requestContext() !== request || page.route.id !== route) throw abortedDeferred();
    if (getLocale() === locale) return;
  }
}

function prepareDirectory(request: RequestContext | undefined,state: DeferredRequest,directory: string,entry: DeferredDirectory,locale: string): Promise<void> | undefined {
  if (entry.ready === locale) return;
  // A switch and a cold action can load the same directory in different locales.
  const pending = entry.pending ??= new Map<string,Promise<void>>();
  const loading = pending.get(locale);
  if (loading) return loading;
  const promise = preparePageMessages({url:directory},locale).then(messages => {
    if (request && requestContext() !== request) return;
    storeDirectory(state,locale,messages);
    entry.ready = locale;
  }).finally(() => {
    pending.delete(locale);
    if (pending.size) return;
    entry.pending = undefined;
    if (entry.ready === false) state.active.delete(directory);
  });
  pending.set(locale,promise);
  state.active.set(directory,entry);
  return promise;
}

/** Join only a build-proven superset already loading in this request and locale. */
async function preparePendingCoverage(state:DeferredRequest,covering:readonly string[],locale:string): Promise<boolean> {
  for (const directory of covering) {
    const entry = state.active.get(directory);
    if (!entry) continue;
    if (entry.ready === locale) return true;
    const loading = entry.pending?.get(locale);
    if (!loading) continue;
    try {
      await loading;
    } catch {
      // An unrelated message in the larger payload must not prevent this subset's own load.
      continue;
    }
    return true;
  }
  return false;
}

function storeDirectory(state:DeferredRequest,locale:string,messages:PageMessages): void {
  let values = state.messages.get(locale);
  if (!values) {
    values = Object.create(null) as Record<string,unknown>;
    state.messages.set(locale,values);
  }
  const source = messages as Readonly<Record<string,unknown>>;
  for (const key of Object.keys(messages)) {
    if (!Object.hasOwn(values,key)) values[key] = source[key];
  }
}

/** Prepare a fresh metadata identity before Kit publishes a reused page component. */
export async function prepareDeferredNavigation<Context extends RequestContext>(incoming:Context,route:string|null|undefined): Promise<Context> {
  const next = {...incoming};
  const current = requestContext();
  const previous = current && route === page.route.id ? deferred.get(current) : undefined;
  if (!previous?.active.size) return next;
  const state = emptyRequest();
  deferred.set(next,state);
  await prepareActive(previous,state,incoming.locale);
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

/** A supplier can itself be split across multiple completed payloads. */
export function hasDeferredPageRecords(route:string,locale:string,keys:readonly number[]): boolean {
  if (page.route.id !== route) return false;
  const request = requestContext();
  const records = request && deferred.get(request)?.messages.get(locale);
  if (!records) return false;
  for (const key of keys) if (!Object.hasOwn(records,key)) return false;
  return true;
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

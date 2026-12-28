import type { Plugin, Rollup, ViteDevServer } from "vite";
import type MagicString from "magic-string";

export interface LinguiniStaticLink {
  readonly start: number;
  readonly end: number;
  readonly href: string;
}

/** Build-time syntax and lifecycle hooks; no framework is imported by the Vite core. */
export interface LinguiniFrameworkAdapter {
  readonly entry: string;
  /** False permits direct re-exports to bypass unused entry initialization. */
  readonly entrySideEffects?: boolean;
  readonly messageExports: readonly string[];
  /** Select a stateful locale runtime; omission binds messages to the project's base locale. */
  readonly localeHelper?: string;
  /** Absolute path to a module whose default factory tracks deferred reads on remount. */
  readonly localeObserver?: string;
  /** Await dynamic messages inside each source scope, including component setup. */
  readonly awaitLocaleInScope?: boolean;
  lazyImports?(code: string, filename: string): readonly { start: number; end: number; source: string }[];
  /** Allow production builds with one effective locale to bypass reactive locale reads. */
  readonly inlineSingleLocale?: boolean;
  readonly effectsHelper?: string;
  /** A host that prepares the complete page catalog before publishing its state. */
  readonly pageMessages?: {
    readonly module: string;
    readonly export: string;
    /** Select a runtime after planning the page graph. Return null for directMessages only. */
    readonly resolve?: (canonical: string) => Promise<{module:string;export:string} | null>;
    /** Model integration-only modules whose runtime implementation awaits this analysis. */
    readonly analysisModule?: (id:string) => string | undefined;
  };
  readonly extensions?: readonly string[];
  applicationScope?(code: string, insertion: number, sourceName: string):
    { key: string; insertionByte: number } | undefined;
  findStaticLinks?(code: string, sourceName: string): readonly LinguiniStaticLink[];
  applyStaticLinks?(magic: MagicString, code: string, sourceName: string,
    generatedRoot: string, operations: readonly LinguiniStaticLink[], linkModule?: string): void;
  /** Return true when the adapter owns cleanup; false uses module/HMR cleanup. */
  injectLocaleLoaderLifecycle?(magic: MagicString, code: string,
    application: { readonly relative: string },
    context: { readonly prelude: string; readonly release: string;
      allocateAlias(prefix: string): string }): boolean;
}

export interface LinguiniBuildContext {
  root: string;
  reason: "build-start" | "hot-update" | string;
}

export interface LinguiniViteOptions {
  root?: string;
  configFile?: string;
  /** Project-relative module exporting localizeTransformedHref for static-link transforms. */
  linkModule?: string;
  /** Group components that always load together in dynamic client builds.
   * Return undefined to keep the project-relative source in its own scope. */
  localeGroup?: (source: string) => string | undefined;
  /** Preload eager components' dynamic catalogs for an exact locale prefix after the Vite base. */
  preloadLocale?: "path" | { from: "path"; catalogs: readonly string[] };
  command?: string;
  args?: string[];
  buildOnStart?: boolean;
  debounceMs?: number;
  generatedModulePatterns?: string[];
  adapter?: LinguiniFrameworkAdapter;
  build?: (context: LinguiniBuildContext) => void | Promise<void>;
}

export interface LinguiniPageEntry {
  readonly id: string;
  readonly exports: readonly (readonly string[])[];
}
export interface LinguiniPage {
  readonly id: string;
  readonly entries: readonly (string | LinguiniPageEntry)[];
}
export interface LinguiniPagePayload {
  readonly file: string;
  readonly messages: readonly string[];
}
export interface LinguiniDeferredVariant {
  readonly exports: readonly string[];
  readonly payloads: Record<string,LinguiniPagePayload>;
}
export interface LinguiniDeferredRemainder {
  /** Numeric keys in full that are absent from remaining, in payload order. */
  readonly supplied: readonly number[];
  readonly full: Record<string,LinguiniPagePayload>;
  /** One source of the supplied keys, including another export of the same lazy module. */
  readonly parent: Record<string,LinguiniPagePayload>;
  readonly remaining: Record<string,LinguiniPagePayload>;
}
export interface LinguiniDeferredImport {
  readonly source: string;
  /** JavaScript string offsets (UTF-16 code units), suitable for source edits. */
  readonly start: number;
  readonly end: number;
  /** Undefined means the namespace escapes or its use is opaque. */
  readonly exports?: readonly string[];
  /** Names consumed after a direct .then(chunk => chunk.namespace) projection. */
  readonly projectedExports?: readonly string[];
}
export declare function analyzeDeferredImports(
  context: Pick<Rollup.PluginContext,'parse'>, code:string,
  isPreloadHelper?: (source:string,exportName:string) => boolean,
): LinguiniDeferredImport[];
export interface LinguiniPageBundles {
  /** Fixed-locale bindings that the adapter can resolve directly by returning null. */
  readonly directMessages?: ReadonlySet<string>;
  readonly pages: Record<string,Record<string,LinguiniPagePayload>>;
  readonly deferred: Record<string,Record<string,Record<string,LinguiniPagePayload>>>;
  /** Opt-in, call-site-selected export payloads; an empty payload map needs no preparation. */
  readonly deferredVariants?: Record<string,Record<string,readonly LinguiniDeferredVariant[]>>;
  /** Completed payloads let the adapter load just the missing records on this route. */
  readonly deferredRemainders?: Record<string,readonly LinguiniDeferredRemainder[]>;
  /** Build-only message-bearing lazy targets per page, including transit-only modules. */
  readonly deferredImports?: Record<string,readonly string[]>;
  readonly localeModule?: string;
}
export interface LinguiniVitePlugin extends Plugin {
  api: {
    compilePages(context: Pick<Rollup.PluginContext, 'getModuleInfo'|'resolve'|'emitFile'|'parse'>,
      pages: readonly LinguiniPage[], output?: { assetsDir?: string }): Promise<Record<string, Record<string, LinguiniPagePayload>>>;
    compilePageBundles(context: Pick<Rollup.PluginContext,'getModuleInfo'|'resolve'|'emitFile'|'parse'>,
      pages: readonly LinguiniPage[], output?: {assetsDir?:string;deferredVariants?:boolean;deferredRemainders?:boolean}): Promise<LinguiniPageBundles>;
  };
}
export declare function linguini(options?: LinguiniViteOptions): LinguiniVitePlugin;
export default linguini;

export declare function discoverLinguiniFiles(
  root: string,
  configFile?: string
): Promise<string[]>;

export type LinguiniProjectLayout = import("@antepodeum/linguini-project/ecmascript").EcmascriptProjectLayout;

export declare function readProjectLayout(
  root: string,
  configFile?: string
): Promise<LinguiniProjectLayout>;

export declare function isLinguiniSource(
  file: string,
  root?: string,
  configFile?: string,
  layout?: LinguiniProjectLayout
): boolean;

export type { ViteDevServer };

# ECMAScript backend migration baseline

This historical inventory records the original artifact contracts and intermediate migration
stages. The TypeScript runtime paths, paired APIs, and generated web/SvelteKit modules below
are retired. Current generation emits JavaScript plus declarations; reusable runtime adapters
live in npm packages. Use the [migration notes](./migrations.md#canonical-javascript-generation)
and [current reference](./reference.md) for supported APIs and paths. Final architecture-wide
verification remains tracked by ESM-M11 in the remediation checklist.

## Historical generated artifact ownership

| Stage | Implementation artifacts | Declaration companions |
| --- | --- | --- |
| Schema | `shared.ts`, `messages.ts` | `shared.d.ts`, `messages.d.ts` |
| Locale runtime | `locales/<locale>/_runtime.ts` | none |
| Locale semantics | optional aggregate `locales/<locale>/_globals.ts`; bundler mode also owns one encoded leaf per required enum, variable, form, or function | types are re-exported through locale declarations |
| Locale messages | `locales/<locale>/<namespace>.ts`, `locales/<locale>.ts` | matching namespace and locale `.d.ts` files |
| Project runtime | `locale.ts`, `index.ts` | `locale.d.ts`, `index.d.ts` |
| Web leaves | optional `web.ts`, `web/{path,cookie,local-storage,accept-language,routes,link-transform,runtime-links,server-cookie,switch-route}.ts`; all selected web leaves have checked-JavaScript compilers | matching `.d.ts` files |
| Svelte | optional `svelte-locale.svelte.ts`, `svelte-effects.svelte.ts`, `svelte-control.ts`, `svelte.ts` | matching `.d.ts` files |
| SvelteKit | optional `sveltekit-control.ts`, `sveltekit.ts` | `sveltekit-control.d.ts`, ambient `linguini-app.d.ts` |
| Bundler leaves | `bundler/messages/<encoded-message>/<encoded-locale>.ts`, `bundler/semantic/<locale>/<kind>/<encoded-name>.ts`, and one shared `locales/<locale>/_runtime.ts` | JavaScript/JSDoc compilation changes leaf extensions to `.js`; no separate declaration companion yet |
| Metadata | optional `.gitignore`, `bundler/manifest.json`, `.linguini-generated-manifest` | none |

## Import-edge baseline

- `shared` and `messages` are schema roots. `messages` has one type-only edge to `shared`.
- A locale runtime is self-contained. Locale globals import exact schema types/helpers from
  `shared` and demand-selected formatter/plural helpers from their locale runtime.
- Namespace modules import exact schema types/helpers from `shared`, exact runtime helpers from
  `_runtime`, and exact global semantic bindings from `_globals`. Locale barrels additionally
  import their namespace modules and export one default locale object.
- `index` imports the base locale eagerly, owns finite loaders for the remaining locale barrels,
  imports locale metadata from `locale`, and re-exports schema/message types.
- Web source leaves are self-contained except for link/server/switch leaves, which import the
  public web facade and, where required, Svelte locale/effect state. The web facade owns the
  selected source/route edges only.
- Svelte modules import project `locale`/`index` state plus only enabled web controls. SvelteKit
  modules additionally import the selected `$app/*` and `@sveltejs/kit` capabilities.
- A physical bundler message imports only its direct semantic leaves, exact shared types/helpers,
  and exact locale-runtime helpers. A semantic leaf imports only its direct semantic dependencies,
  exact shared types/helpers, and exact locale-runtime helpers. JavaScript leaves use `.js`
  specifiers and omit type-only edges.

## Paths, maps, and manifests

- Project paths are validated for case-folded uniqueness and portable components before output.
  Bundler message and semantic paths use deterministic encoded components and a 240-byte bound.
- Every physical message and semantic leaf owns an adjacent `<module>.map`. Public locale-runtime,
  locale-global, namespace, locale-barrel, and project-entry artifact compilers also return
  target-owned maps. Trailers name the map basename. Locale artifact `sources`/`sourcesContent`
  come from ordered source records and mappings point at semantic source spans; generated-only
  `locale`/`index` entry maps have no source records. The source-only `generate_typescript_project_files` API
  preserves its established return contract through the same artifact plan. The CLI uses
  `compile_ecmascript_project_files`, which owns adjacent maps for every implementation. All
  generated-only web/Svelte/SvelteKit artifact compilers also return target-owned maps.
- `bundler/manifest.json` version 1 owns `base_locale`, `configured_locales`,
  `effective_locales`, `sources`, and `messages`; bundler mode also owns `locale_loading`,
  `applications`, `message_runtimes`, `message_semantics`, and `runtime_helpers`.
- `.linguini-generated-manifest` is the atomic output ownership list. Migration stages may not
  bypass its collision, stale-file cleanup, or rollback rules.

## Public Rust boundary

- `ValidatedTypeScriptProject::try_new` is the production validation gate.
- `compile_ecmascript_project_files` owns mapped project output;
  `generate_typescript_project_files` uses the same artifact plan for source-only output.
- `message_artifacts`, `semantic_artifacts`, `locale_runtime_artifacts`,
  `locale_globals_artifacts`, `locale_artifacts`, and `project_artifacts` own deterministic physical
  metadata.
- The TypeScript and JavaScript message/semantic compile functions own exact leaf rendering.
- The TypeScript and JavaScript locale-runtime and locale-global artifact compilers own shared
  target-aware runtime and aggregate-global rendering.
- The TypeScript and JavaScript locale artifact compilers own fallback-composed namespace and
  barrel rendering, including recursive namespace/default exports.
- The TypeScript and JavaScript project artifact compilers own `locale` metadata, eager/dynamic
  loaders, and public configure/prepare runtime rendering.
- `compile_typescript_web_routes_module` and `compile_javascript_web_routes_module` render the
  selected route-exclusion helper from one target-aware body.
- `compile_typescript_web_path_module` and `compile_javascript_web_path_module` render the
  selected path-locale resolver from one target-aware body.
- `compile_typescript_web_cookie_module` and `compile_javascript_web_cookie_module` render the
  selected cookie-locale resolver from one target-aware body.
- `compile_typescript_web_local_storage_module` and `compile_javascript_web_local_storage_module`
  render the selected local-storage resolver from one target-aware body.
- `compile_typescript_web_accept_language_module` and
  `compile_javascript_web_accept_language_module` render the selected Accept-Language resolver
  from one target-aware body.
- `compile_typescript_web_link_transform_module` and
  `compile_javascript_web_link_transform_module` render the selected transformed-link helper from
  one target-aware body and target-owned imports.
- `EcmaModule`, its import/statement/source records, `TypeModel`, and the TypeScript/JSDoc type
  renderers are the common backend surface to extend; target-specific assembly must not create a
  second production runtime.

## Frozen evidence

- Server cookie/switch-route TS/JS/declaration snapshots, strict target types, delegation identity,
  base paths, route suffixes, malformed encodings, same-origin query/referrer safety, redirect
  status, and path/cookie transport parity: `tests/fixtures/golden/snapshots/js-web-server`.

- Svelte facade TS/JS/declaration snapshots and strict types, real generated message-provider
  integration, live getters, preparation failures, forwarded controls, and HMR loader disposal:
  `tests/fixtures/golden/snapshots/js-svelte-facade`.

- Svelte lightweight-control TS/JS/declaration snapshots and strict types across both frameworks
  and closed capabilities, plus frozen-runtime parity for preparation ordering, denied persistence,
  disabled transports/options, navigation failures, live getters, and forwarded link APIs:
  `tests/fixtures/golden/snapshots/js-svelte-control`.

- Svelte browser-effect TS/JS snapshots and checked types across standalone/SvelteKit and all
  closed source capabilities, with SSR, denied-getter, runtime-link, and HMR cleanup parity:
  `tests/fixtures/golden/snapshots/js-svelte-effects`.

- Svelte locale TypeScript/JavaScript byte snapshots, strict positive/negative JSDoc,
  target-owned maps, real Svelte client/server rune compilation, loader snapshots/disposal,
  failure handling, and request-data parity:
  `tests/fixtures/golden/snapshots/js-svelte-locale`.

- Browser runtime-link TypeScript/JavaScript byte snapshots, checked DOM/lifecycle JSDoc,
  generated-only maps, frame/timer budgets, mutation overflow, and cleanup parity:
  `tests/fixtures/golden/snapshots/js-web-runtime-links`.

- Byte snapshots: `tests/fixtures/golden/snapshots/ts`, `ts-runtime`, and `js`.
- Message/semantic JavaScript, JSDoc, dependency, and source-map fixtures:
  `crates/linguini-codegen-ecmascript/src/module/message.rs` and `semantic.rs` tests.
- Locale-global TypeScript/JavaScript byte snapshots, strict JSDoc checks, source maps, and
  executable form/function parity: `tests/fixtures/golden/snapshots/js-globals`.
- Locale namespace/barrel TypeScript/JavaScript byte snapshots, strict JSDoc checks, fallback
  source maps, recursive namespaces, and executable parity:
  `tests/fixtures/golden/snapshots/js-locale`.
- Project-entry TypeScript/JavaScript byte snapshots, strict JSDoc positive/negative checks,
  target-owned source maps, and executable loader/provider parity:
  `tests/fixtures/golden/snapshots/js-project`.
- Web route TypeScript/JavaScript byte snapshots, strict JSDoc, target-owned maps, and exact,
  recursive, predicate, and regex parity: `tests/fixtures/golden/snapshots/js-web-routes`.
- Web path TypeScript/JavaScript byte snapshots, strict JSDoc, target-owned maps, and base-path,
  boundary, invalid-URL, and locale-casing parity: `tests/fixtures/golden/snapshots/js-web-path`.
- Web cookie TypeScript/JavaScript byte snapshots, strict JSDoc, target-owned maps, and cookie
  boundary, decoding, and malformed-value parity: `tests/fixtures/golden/snapshots/js-web-cookie`.
- Web local-storage TypeScript/JavaScript byte snapshots, strict JSDoc, target-owned maps, and
  stored, absent, and denied-value parity: `tests/fixtures/golden/snapshots/js-web-local-storage`.
- Web Accept-Language TypeScript/JavaScript byte snapshots, strict JSDoc, target-owned maps, and
  quality, specificity, wildcard, navigator, and hostile-getter parity:
  `tests/fixtures/golden/snapshots/js-web-accept-language`.
- Web transformed-link TypeScript/JavaScript byte snapshots, strict JSDoc, target-owned maps, and
  selected/ignored-link parity: `tests/fixtures/golden/snapshots/js-web-link-transform`.
- Runtime behavior: Rust project-codegen tests plus `crates/linguini-codegen-ecmascript/tests/*.test.ts`.
- Manifest, atomic output, and cleanup behavior: `crates/linguini-cli/src/tests.rs` and
  `crates/linguini-cli/src/project/output.rs` tests.
- Consumer integration: Vite plugin tests, real-site builds, npm launcher tests, and VSIX tests.

Each migration stage updates this baseline only when it intentionally changes ownership. Otherwise
the relevant snapshot, typecheck, executable runtime, source-map, manifest, and consumer checks
must remain green before the displaced assembly code is deleted.

The closed project web facade now has `compile_typescript_web_module` and
`compile_javascript_web_module` entry points. Both use the same selected physical locale-source
modules, URL/request policy, public type model, and target-owned source maps. The superseded
TypeScript web template is retained only as a frozen test oracle. Checked target types, closed
source matrices, URL/link/cookie safety, and concurrent request preparation run in quick/full gates
through `tests/fixtures/golden/snapshots/js-web`.

SvelteKit server adapters now use one target-aware builder through
`compile_typescript_sveltekit_module`, `compile_javascript_sveltekit_module`,
`compile_typescript_sveltekit_control_module`, and `compile_javascript_sveltekit_control_module`.
The generated message and metadata adapters preserve request-local contexts, streaming page
transforms, reroutes, canonical redirects, safe locale-switch routes, and selected cookie writes.
Their superseded implementation templates are frozen test oracles only. Installed-SvelteKit type
checks and executable TS/JS/frozen-runtime parity are registered quick/full gates under
`tests/fixtures/golden/snapshots/js-sveltekit`.

ESM-M8 is complete. All web/Svelte/SvelteKit runtime families now have shared target-aware
compilers. All 55 registered full-profile gates are verified, including the packaged-source gate
run after the implementation commit. The refreshed 1,356-file site artifact passes all seven
site gates. ESM-M9 subsequently moved project-wide output ownership and map emission onto these artifacts.

`compile_ecmascript_project_files(project, target, sources)` now enumerates a complete native
TypeScript or JavaScript project through the shared module builders. It emits an owned map beside
every implementation; declarations follow the validated declaration setting. Source paths are
relative to the output root and are rebased to each map directory. Missing/duplicate source
identities and output collisions fail before filesystem writes. The established
`generate_typescript_project_files` API renders source-only output from that same artifact plan.
The CLI now consumes mapped project artifacts through its existing atomic ownership transaction.
JavaScript namespace typedefs retain the full message API even when declarations are disabled.
The integrated fixture is `tests/fixtures/golden/snapshots/js-complete-project`.


At ESM-M10, the remaining production source templates were removed. Schema dispatch and argument helpers,
locale formatter helpers, plural operands, locale resolution, and lazy project providers each have
one runtime body. Target differences are explicit TypeScript/JSDoc annotations consumed by
`ecmascript::RuntimeCode`; whole modules and their maps still belong to `EcmaModule`. Locale
formatter lowering lives in `module/formatter_codegen.rs`, independent of expression lowering.
Project entry metadata, imports, and runtime bodies live in cohesive `module/entry/` modules.
At that milestone, production codegen sources contained no JavaScript/TypeScript runtime files
or template includes. The `runtime_ownership` integration test guarded that boundary and retired emitter names. Frozen
oracles remain outside production sources, with test-only substitution in `module/test_templates.rs`.
Byte snapshots, source maps, all 151 codegen tests, and strict Clippy pass after removal.

ESM-M11 is complete for source `1cbc4c6`. All 57 local full-profile gates and strict workspace
Clippy with all targets/features pass. [CI run 39110695824](https://github.com/antepodeum/Linguini/actions/runs/39110695824)
passes all 17 jobs, including complete Linux, Windows, and macOS workspace suites, Rust 1.76,
Vite 5–8, and the production SvelteKit site. Fresh Linux npm archives compile real sources,
execute generated messages, and preserve source-map provenance. The extracted native VSIX
passes activation, restart, and nonempty hover containing the schema documentation. The
remaining CLDR, schema-only provenance, WASM, and broader release criteria remain separately
tracked in `AUDIT_REMEDIATION_CHECKLIST.md`.

The output-maintenance contract is shared JS/TS templates rendered only during project builds.
Rust owns validated semantic plans, dependency selection, and compile-time CLDR pattern
resolution. Templates own executable source syntax; target-specific type/JSDoc fragments share
the same bodies. Output must specialize to the project's used patterns and capabilities,
without embedding a general CLDR interpreter. Generated runtime implementation artifacts do
not belong in production sources. ESM-M12 tracks conversion from the earlier inline Rust
fragment representation; shared schema dispatch is the first converted runtime family.

`linguini-codegen` owns shared type models, formatter/plural requirement analysis, and semantic
message dependency slicing with source provenance. `linguini-codegen-ecmascript` consumes those
plans and owns target syntax, canonical JavaScript/declaration templates, identifier escaping,
and module rendering.

The canonical runtime transition supersedes the intermediate paired APIs above: runtime output
is JavaScript only, with adjacent declarations for TypeScript consumers. See
[migration notes](./migrations.md#canonical-javascript-generation) for the current Rust API names
and generated artifact paths. Earlier TS implementations remain historical parity evidence,
not production runtime backends.


## Single-runtime completion audit

The production-source audit at `1de150f` verifies ESM-A7 independently of the remaining template
extraction and page-delivery work. Public runtime compilers emit JavaScript; `EcmaModuleKind`
contains only `JavaScript` and `Declaration`. ECMAScript, Vite, and thin Svelte bindings expose
no paired TypeScript runtime API or per-template TS implementation branch. Type rendering and
`.d.ts` generation remain part of the common semantic contract. Reusable npm runtime adapters
maintain one TypeScript implementation and emit JavaScript/types during their package build.

The `runtime_ownership` regression guards retired compiler APIs, runtime sources under Rust
`src/`, and paired template branches. Executed generated modules, strict JSDoc and TypeScript
consumers without `allowJs`, native `tsc` build/watch, and packed-package consumers verify the
boundary. Frozen TypeScript fixtures above remain historical comparison oracles. This completion
does not close CLDR specialization, remaining inline syntax extraction, exact composed-page
payloads, or final cross-platform architecture verification.

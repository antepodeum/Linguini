# @antepodeum/linguini-vite

Vite plugin for Linguini projects. Use `@antepodeum/linguini-sveltekit/vite` for SvelteKit
and `@antepodeum/linguini-svelte/vite` for standalone Svelte. These adapters compose the
framework-neutral core with Svelte script scopes, component cleanup, and static-link
transforms. Maintained TypeScript npm packages own request and navigation behavior.

Vue uses `@antepodeum/linguini-vue/vite`; React uses this package directly alongside
its official Vite plugin. Framework syntax and lifecycle implementations live in their
owning packages.

Import the adapter's generated entry as `$linguini`. Use `import { lgl } from "$linguini"`
in plain Vite, React and Vue, or `import { l } from "$linguini"` in Svelte. Generated
submodules such as `$linguini/locale.js` resolve relative to `targets.ts.out`.

For TypeScript outside SvelteKit, match the output directory in `tsconfig.json`.
For standalone Svelte, replace `index` with `svelte`.

```json
{
  "compilerOptions": {
    "paths": {
      "$linguini": ["./generated/linguini/index"],
      "$linguini/*": ["./generated/linguini/*"]
    }
  }
}
```

The main package entry exports the Vite core without framework imports or syntax. Its
`adapter` option selects generated entry/export names, runtime-helper descriptors, additional
source extensions, and optional scope/link/lifecycle hooks. Other integrations can supply a
matching native manifest through the build callback. The default uses `index.js` and the
`lgl` export, which is bound to the project’s base locale. It links directly to compiled
message leaves without locale lookup, wrappers, loaders, or top-level await; the re-export
facades disappear during bundling. A stateful adapter selects a `localeHelper` descriptor
for its runtime. The native Svelte manifest uses the Svelte adapter; the core does not
infer an adapter from TOML.

Page builds can narrow a grammatical table when all surviving calls use the same literal
variant. Calls that accept dynamic values or share a message with a lazy import keep the
general implementation. A lazy payload can import shared number and date helpers from
its page's already loaded locale module. Deploy the hashed asset directories together.

Namespace imports use the same exact selection: `catalog.lgl.main.title` for the base-locale
entry, or `catalog.l.main.title` and `catalog.messages.main.title` for Svelte. Quoted members,
callable leaves, and finite computed access follow the same rules as named imports. Separate
metadata/control exports such as `catalog.setLocale` remain usable. Escaping the namespace,
unknown computed roots, and provider/catalog exports are rejected instead of retaining all
messages. Use matching native compiler and Vite adapter versions when rebuilding.

An adapter may declare `entrySideEffects: false` when its generated entry has no required
initialization effects. This allows direct re-exports to bypass unused entry code. The
Svelte adapter uses this contract so a setter-only import drops the message provider and
all catalog loaders. Custom host factories must keep construction free of required effects;
register application effects explicitly in their owning lifecycle.

It watches `linguini.toml`, `.lgs`/`.lgl` files below the configured source roots, and
configured application sources. Changes are debounced and serialized, including changes
that arrive during a build. Additions and deletions refresh the watch set. Build failures use
Vite's error overlay.

```js
import { defineConfig } from "vite";
import linguini from "@antepodeum/linguini-vite";

export default defineConfig({
  plugins: [linguini()]
});
```

Options:

- `root`: project root. Defaults to Vite root.
- `configFile`: config path relative to root. Defaults to `linguini.toml`.
- `command`: Linguini executable. Defaults to `linguini`.
- `args`: build command arguments. Defaults to `["build"]`.
- `buildOnStart`: run codegen during Vite startup. Defaults to `true`.
- `debounceMs`: source-change debounce. Defaults to `40`.
- `generatedModulePatterns`: optional extra module substrings to invalidate. The
  configured `targets.ts.out` directory and Linguini virtual modules are detected
  automatically.

The published entry point is native Node ESM and supports Vite 5–8. The package
ships its source entry intentionally; it does not require a transpilation step.

Stateful dynamic locale loading uses top-level await to prepare the initial locale before
message calls. When an adapter selects `localeHelper`, `locale_loading = "dynamic"`, and
`build.target` is unset, the plugin selects `es2022`, including on Vite 5 and 6. Explicit
targets are preserved and must support top-level await. Eager locale loading and direct
base-locale `lgl` imports retain Vite’s default target.

For a client app whose URLs start with an exact locale after the Vite base,
use `linguini({ preloadLocale: "path" })`. With a base of `/shop/`, a visit to
`/shop/fr/products` starts fetching the entry components’ French translations
while the application script downloads. Lazy routes still load on demand.
This adds an inline script to the production HTML. It requires a root-relative
base and module preloading. Omit it if a cookie or another setting can override
the URL language.

If you import generated catalogs directly, list the namespaces that every
page needs. For example, a layout that always shows a header and footer can use

```js
linguini({
  preloadLocale: { from: "path", catalogs: ["header", "footer"] }
})
```

Use the file names under `catalogs/` without the `.js` extension. Only
catalogs reachable from the HTML entry through static imports get a hint.
The browser can fetch their shared helpers at the same time. Leave optional
panels and page-specific messages out of this list. Each additional catalog
adds URLs to the HTML for every supported language.

In a dynamic client build, group components that load together to fetch one translation
file per locale for that group. For example, a router that loads each page directory
as a unit can use

```js
linguini({
  localeGroup(source) {
    return /^src\/pages\/([^/]+)\//.exec(source)?.[1];
  }
})
```

The callback receives a project-relative path. Returning `undefined` preserves an
independent file. Keep separately loaded actions and shared components outside page
groups, since any member loads the entire group. This option applies to client app
builds with dynamic locales. SvelteKit manages its own page boundaries.

Use `@antepodeum/linguini-sveltekit/vite` for SvelteKit and `@antepodeum/linguini-svelte/vite` for
standalone Svelte. Runtime routing and persistence are configured through their npm adapters.
An optional `linkModule` selects a project helper for static-link transforms.

Framework adapters can select `pageMessages` and call `plugin.api.compilePages` once their
transformed graph is available. Page payloads share a plural classifier specialized to their
selected messages and dependencies, including payloads loaded by lazy actions. Rebuild generated
output after upgrading to enable this optimization; older prebuilt output remains usable.
The compiler re-shakes each supplied page independently, accepts selected
nested export paths, and bundles only the surviving messages and their transitive compiled
dependencies. The host adapter owns route discovery, request locale selection, and page
publication. Normal, hidden, inline, and disabled source maps follow the Vite build setting.

Adapters implementing deferred preparation can instead call `plugin.api.compilePageBundles`.
It returns initial `pages`, additional `deferred` closures keyed by lazy module and page, build-only
`deferredImports` targets per page (including transit-only modules), and the optional generated
`localeModule` import specifier. Equal closures share emitted assets; additional payloads exclude
messages guaranteed in the initial page or on every parent import path. Shared entries intersect
their parent availability; cycles cannot justify preparation from future imports. Transit-only
modules emit no locale files. Hosts must prepare boundaries in application import order, since
child record sets can rely on prepared ancestors. `compilePages` continues
to reject new deferred messages for hosts without this protocol.

Adapters supporting call-site selection can pass `{deferredVariants:true}` to `compilePageBundles`.
The optional `deferredVariants[target][page]` list then contains `{exports,payloads}` records for
otherwise incompatible export closures. An empty `payloads` record requires no preparation or
locale asset. These entries complement `deferred`; an opted-in adapter must handle both shapes.
`analyzeDeferredImports(context,code)` returns literal import sources, JavaScript string offsets, and finite
consumed export names for linking the exact selected record. An undefined `exports` value is
opaque and must not select a union of variants. For a direct `.then(chunk => chunk.namespace)`
projection, `projectedExports` reports the names consumed from that namespace. Use this field only
when the bundler places the target module behind a shared chunk export. The analysis follows fulfilled namespaces through
Promise `.catch()`, `.finally()`, and `.then()` calls that omit the fulfillment handler. A local
`const {title: label} = namespace` selects `title`. A same-scope alias such as
`const copy = namespace` also works when every read selects a known export.
If the bundler wraps imports in a preload helper, pass a third argument
`(source, exportName) => boolean` to `analyzeDeferredImports`. Verify the binding
against the emitted chunk's modules and exports before returning true. The returned
offsets still identify the original `import()` expression.
A computed key with literal alternatives,
such as `namespace[short ? "title" : "description"]`, selects both exports. Preparation must precede the original native
import, preserving module identity and initialization. When calling `ns.render()` on a lazy
namespace, reference sibling exports by their local names inside `render`. A narrowed build
rejects methods whose implementation can read the namespace through `this`.

Nested imports reuse the messages guaranteed on every path to the selected child exports.
For example, if one parent prepares a title and imports `showTitle`, and another prepares
a price and imports `showPrice`, both child exports can share a payload containing just
their common label.

Pass `{deferredRemainders:true}` to reuse messages from a parent or another
export of the same lazy module. Match the selected payload against the `full`
locale map in `deferredRemainders[page]`. Each entry lists the numeric keys in
`supplied` and one possible source in `parent`. If every key is ready for this
page, request, and locale, load `remaining`. Keys may come from several completed
payloads. Pending and failed loads do not count.

For nested imports, `remaining` can match another entry's `full`. Follow those
matches before fetching a file. For example, if one action loaded `a` and the
next needed both `a` and `b`, it loaded only `b`. A child using `a`, `b`, and
`c` now needs only `c`. A cold direct import still needs all three.

The optional `pageMessages.resolve(canonical)` asynchronously selects the client getter module
and export for a message. SSR retains direct compiled message bindings. Build-only integration
capabilities can provide an `analysisModule(id)` source model while their real implementation
awaits demand planning. Models must preserve application message demand; the Kit adapter models
only its own pending capability modules. The host must prepare each additional closure before
executing its application import and must reject boundaries it cannot lower exactly.

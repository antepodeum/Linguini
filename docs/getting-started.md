# Getting Started

> **Preview status.** Linguini is functional end-to-end — the language, analyzer,
> LSP, and ECMAScript codegen all work. The codebase is being actively cleaned up
> and the syntax is stabilizing. Expect rough edges, and feel free to open issues.

Projects created by this release use the frozen [v0.1 language contract](./language-v0.1.md).

---

## Install the CLI

For JavaScript projects, use the [npm launcher](../packages/cli/README.md) with a
published release. It selects a native package for your platform.

This checkout targets `@antepodeum/linguini@0.1.0-alpha.4`, which is not yet
available on npm. The crates.io build with the same version uses the older
TypeScript backend. To try this preview, run the following from the repository
root with Rust 1.87 or newer.

```bash
cargo install --locked --path crates/linguini-cli
linguini --version
```

Change to your application directory before running the next command.

## Scaffold a project

```bash
linguini init
```

This creates the default project structure:

```
linguini.toml
linguini/
  schema/
    main.lgs
  locale/
    main/
      en.lgl
```

## Configure

Edit `linguini.toml` to match your project:

```toml
[project]
name           = "my-app"
default_locale = "en"
locales        = ["en", "ru"]

[paths]
schema = "linguini/schema"
locale = "linguini/locale"

[targets.ts]
out         = "src/generated/linguini"
declaration = true
gitignore   = true

[targets.ts.bundler]
sources = ["src"]
```

Web routing, cookies, and request-language resolution are configured in application TypeScript
modules and hooks using the [web and SvelteKit runtime adapters](./web-sveltekit.md).
The SvelteKit Vite adapter prepares the project-specific Svelte imports and types. Native message
generation uses the translation sources and target settings above.

### Paths and namespaces

`paths.schema`, `paths.locale`, and `targets.ts.out` are relative to the project
directory. Use `/` as the separator. Linguini trims surrounding whitespace and
normalizes repeated `/`, leading `./`, and trailing `/`. Absolute paths, `\`,
parent traversal (`..`), and overlapping source/output roots are rejected.

`project.name` is project metadata. Cookie and storage names belong to application runtime
configuration. The project name is not a source namespace and
does not appear in generated message paths.

Each schema file owns the filesystem namespace formed from its path below
`paths.schema`, including its file stem. A locale implementation mirrors that
path below `paths.locale`; its file stem is the locale tag:

| Schema | English locale | Namespace | Generated prefix |
| --- | --- | --- | --- |
| `linguini/schema/main.lgs` | `linguini/locale/main/en.lgl` | `main` | `l.main` |
| `linguini/schema/shop/cart.lgs` | `linguini/locale/shop/cart/en.lgl` | `shop.cart` | `l.shop.cart` |

Case must match exactly between the schema path and locale directory. A locale
file stem must use a valid BCP 47 tag and the canonical spelling from
`project.locales` (`pt-BR`, not `pt-br`). Source groups add more segments after
the filesystem namespace.

When migrating a layout that treated all schema files as one shared namespace,
move each locale file beneath the path of its schema. For example,
`schema/shop/cart.lgs` pairs with `locale/shop/cart/en.lgl`, not
`locale/en.lgl` or `locale/shop/en.lgl`. Remove a redundant outer source group
if it would repeat the file namespace (`shop.lgs` plus `shop { ... }` produces
`l.shop.shop...`). Moving a schema file is a generated-API rename, so update
application access paths and move every matching locale directory together.

## Write a schema

Define your messages and the types they work with:

```lgs
// linguini/schema/main.lgs

type Money = Decimal @currency(code = "USD")
type ShortDate = Date @date(style = "short")

/// Greeting shown on the home page.
hello(name: String)

/// Checkout total with schema-owned formatting.
checkout_total(amount: Money, created: ShortDate)

/// Error shown when a field is empty.
field_required(field: String)
```

## Write a locale

Implement the schema for each locale:

```lgl
// linguini/locale/main/en.lgl

hello = Hello, {name}!
checkout_total = Total {amount} on {created}
field_required = {field} is required.
```

You only need aliases when the schema should carry specific options like
currency code or date width. Plain `Number`, `Decimal`, and `Date` parameters
are formatted automatically from the active locale, and a locale can override a
single interpolation when needed:

```lgl
checkout_total = Total {amount @number} on {created @date(style = "long")}
```

```lgl
// linguini/locale/main/ru.lgl

hello = Привет, {name}!
checkout_total = Итого {amount} на {created}
field_required = Поле «{field}» обязательно для заполнения.
```

## Check for errors

```bash
linguini check
```

The analyzer reports missing implementations and unresolved references. It also
checks branch coverage for enum/`Plural` dispatches and locale-call argument
types when it can resolve the participating declarations. Run this in CI.

## Apply quick fixes

```bash
linguini fix
```

Generates stubs for any messages that exist in the schema but are missing from
a locale file. Useful when adding a new message — run `fix` and fill in the strings.

## Build

```bash
linguini build
```

Writes generated code to the paths configured in `linguini.toml`.

## Use in your app

For SvelteKit, install `@antepodeum/linguini-sveltekit`, `@antepodeum/linguini-web`, and
`@antepodeum/linguini-vite`. Configure the npm hooks and root load, then import `l` from the
generated Svelte facade. The integration prepares message dependencies for components.
See the complete [SvelteKit setup](./web-sveltekit.md).

For [React](../packages/react/README.md), [Vue](../packages/vue/README.md),
[standalone Svelte SSR](../packages/svelte/README.md#server-rendering-with-a-page-catalog) or
[Solid](../packages/solid/README.md), bind the compiled catalog to a provider in
the application root. For localized routes, follow the
[Next.js](../packages/next/README.md), [TanStack Start](../packages/tanstack-start/README.md)
or [Nuxt](../packages/nuxt/README.md) guide. Each shows how to load a single
namespace for the current locale.

For instant language switching within a component, you can import a static
namespace. A lazy route loads the namespace along with its component. All
languages for that namespace are available synchronously.

```ts
import shop from "./generated/catalogs/shop.static.js";
import type { Locale } from "./generated/locale.js";

export function title(locale: Locale) {
  return shop[locale].title;
}
```

Use `catalogs/shop.js` with `createPageCatalog` to load only the active language.

For direct framework-agnostic use:

```ts
import { configureLinguini } from "./generated/linguini";

const l = configureLinguini({ language: () => getRequestLocale() });

l.main.hello("Artemy"); // → "Hello, Artemy!"
l.main.field_required({ field: "Email" }); // → "Email is required."
```

The generated object follows the schema's nested paths. A parameterless message
is a value (`l.main.title`), not a zero-argument function. A parameterized message
accepts either its original positional arguments or one named object. Named
properties use schema parameter names, may be reordered, and are all required;
generated types reject missing and unknown properties.

Both call forms use the same generated ESM function and message body. Schema
`///` documentation is emitted on both overloads, and `declaration = true`
generates matching `.d.ts` overloads from the same signature model. In
Svelte/Vite projects, static message paths can be transformed to the exact
generated module for each message.

Configure bundler mode under `[targets.ts.bundler]`. The base Vite plugin
uses the project's default locale. Use the Svelte or SvelteKit adapter for
locale switching. Computed message paths fail the build by default. To allow
a finite set of keys, list their canonical paths explicitly.

```toml fragment=bundler-policy
[targets.ts]

[targets.ts.bundler]
sources = ["src"]

[targets.ts.bundler.dynamic]
mode = "bundle"
allow = ["main.title", "main.hello"]
```

Stateful Vite clients load the selected locale by default. Switching languages
waits for the new locale chunks. SSR keeps synchronous, static imports. Set
`locale_loading = "eager"` under `[targets.ts.bundler]` to bundle all languages.

The generated runtime index keeps only the base locale available immediately.
Before direct synchronous access to another locale, await
`prepareLinguini(locale)`; concurrent preparation for the same locale shares one
load. Svelte controls and SvelteKit request handling prepare the locale
automatically. Every non-base index edge is a real dynamic `import()`, so it does
not pull all locale modules into the initial graph.

## VS Code extension

Use a VSIX from the same build as the CLI for diagnostics, completions,
hover, go-to-definition, and code actions. Platform packages bundle a native
server and a WASM fallback. The universal package runs the WASM server.

To run the [extension from source](../editors/vscode/README.md), prepare the
WASM build tools listed there and run the following from the repository root.

```bash
cd editors/vscode
pnpm install --frozen-lockfile
pnpm run bundle
pnpm run open:dev
```

## Next steps

- [Language Reference](./reference.md) — full syntax for schemas, locales, forms, and functions
- [Why Linguini](./why.md) — how Linguini compares to ICU, Fluent, and Paraglide

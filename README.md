<p align="center">
  <img src="https://github.com/antepodeum/.github/blob/main/logos/Linguini.png?raw=true" alt="Linguini" width="760" />
</p>

<p align="center">
  <img alt="Status" src="https://img.shields.io/badge/status-preview-orange?style=flat">
  <img alt="License" src="https://img.shields.io/badge/license-Apache--2.0-blue?style=flat">
  <a href="https://marketplace.visualstudio.com/items?itemName=antepod.linguini-vscode"><img alt="VS Code Marketplace" src="https://img.shields.io/visual-studio-marketplace/v/antepod.linguini-vscode?label=VS%20Code&style=flat"></a>
  <a href="https://open-vsx.org/extension/antepod/linguini-vscode"><img alt="Open VSX" src="https://img.shields.io/open-vsx/v/antepod/linguini-vscode?label=Open%20VSX&style=flat"></a>
</p>

No more JSON archaeology, string-key roulette, and runtime localization surprises.

> Linguini is in a very early stage of development. APIs, generated output, and package boundaries can change quickly while the core model is still being hardened.

Linguini generates JavaScript ES modules with TypeScript declarations. Use them
directly or connect your framework's rendering and navigation through an adapter.

| UI | Server rendering and routing |
| --- | --- |
| [React](./packages/react/README.md) | [Next.js App Router](./packages/next/README.md) · [TanStack Start](./packages/tanstack-start/README.md) |
| [Vue](./packages/vue/README.md) | [Nuxt](./packages/nuxt/README.md) |
| [Svelte](./packages/svelte/README.md) | [SvelteKit](./docs/web-sveltekit.md) |
| [Solid](./packages/solid/README.md) | [Solid SSR](./packages/solid/README.md) |

**[Why Linguini](./docs/why.md)** · **[v0.1 Specification](./docs/language-v0.1.md)** · **[Language Reference](./docs/reference.md)** · **[Getting Started](./docs/getting-started.md)** · **[Web/SvelteKit](./docs/web-sveltekit.md)**

---

## Example

The schema is the public contract your app can call:

```lgs
// linguini/schema/checkout.lgs

enum Item { pasta, sauce }

/// Shown on the delivery confirmation card.
you_ordered(
  customer: String,
  item: Item,
  amount: Number,
  total: Number,
  delivery: Date,
)

cart_summary(amount: Number, item: Item, total: Number)
```

The locale implements that contract with real language logic:

```lgl
// linguini/locale/checkout/ru.lgl

enum Gender { masculine, feminine, neuter, other }

impl Item {
  pasta {
    Gender = feminine

    form acc(Plural) {
      one => пасту
      few => пасты
      _   => паст
    }
  }

  sauce {
    Gender = masculine

    form acc(Plural) {
      one => соус
      few => соуса
      _   => соусов
    }
  }
}

form Rubles(Plural) {
  one => рубль
  few => рубля
  _   => рублей
}

form Pronoun(Plural, Gender) {
  one {
    masculine => Его
    feminine  => Её
    _         => Их
  }
  _ => Их
}

you_ordered = {customer}, вы заказали: {amount} {item.acc(amount)} на сумму {total} {Rubles(total)}. {Pronoun(amount, item.Gender)} доставка будет {delivery}.

cart_summary = В корзине {amount} {item.acc(amount)} на сумму {total} {Rubles(total)}
```

The app gets a generated native API:

```ts
import { configureLinguini } from "./generated/linguini";

const l = configureLinguini({ language: () => getRequestLocale() });

l.checkout.you_ordered("Artemy", "pasta", 3, 1290, "2026-05-17");
// → "Artemy, вы заказали: 3 пасты на сумму 1290 рублей. Их доставка будет 17.05.2026."

l.checkout.cart_summary(3, "pasta", 1290);
// → "В корзине 3 пасты на сумму 1290 рублей"

l.checkout.cart_summary({ total: 1290, item: "pasta", amount: 3 });
// → the same result; named properties may be reordered
```

The generated `l` object mirrors the nested schema paths. Parameterless messages
are values (`l.checkout.title`); messages with parameters are callable leaves
with positional and named-object overloads. Named calls require every schema
parameter and reject unknown properties. With the Svelte/Vite bundler target,
static paths are transformed to imports of the exact per-message modules they
use. Vite owns tree-shaking, chunk creation, preload, and loading of those ESM
edges; Linguini supplies the exact static and dynamic module graph.

Typed arguments. Plural forms, grammatical gender, and case agreement. Analyzer diagnostics for
schema/locale mismatches, invalid references, missing branches in resolved enum/`Plural`
dispatches, and type mismatches in locale calls whose argument types can be resolved. Generated
modules that can be used from app code.

---

## Features

| Area      | Status                                                                                                             |
| --------- | ------------------------------------------------------------------------------------------------------------------ |
| Language  | `.lgs` schemas and `.lgl` locale implementations                                                                   |
| Grammar   | CLDR plural categories, forms, enum metadata, nested selectors, local helpers                                      |
| Analyzer  | missing implementations, invalid references, resolved branch coverage and locale-call types                        |
| Formatter | `.lgs` / `.lgl` formatting and `--check` mode                                                                      |
| LSP       | diagnostics, completion, hover, definition, references, symbols, semantic tokens, formatting, rename, code actions |
| Codegen   | ESM JavaScript with TypeScript declarations, thin Svelte bindings, and separate framework integration packages |
| Editor    | VS Code extension                                                                                                  |

---

## Project layout

```
linguini.toml
linguini/
  schema/
    checkout.lgs
  locale/
    checkout/
      en.lgl
      ru.lgl
```

```toml
[project]
name           = "shop"
default_locale = "en"
locales        = ["en", "ru"]

[paths]
schema = "linguini/schema"
locale = "linguini/locale"

[targets.ts]
out         = "src/generated/linguini"
declaration = true
```

Namespaces come from paths relative to the configured source roots:

| Schema file | Locale file for `ru` | Filesystem namespace |
| --- | --- | --- |
| `schema/checkout.lgs` | `locale/checkout/ru.lgl` | `checkout` |
| `schema/shop/checkout.lgs` | `locale/shop/checkout/ru.lgl` | `shop.checkout` |

The schema file stem is part of its namespace; the locale file stem is the locale
tag and is not. Nested source groups extend the same canonical path, so
`receipt { title }` in `schema/shop/checkout.lgs` is generated as
`l.shop.checkout.receipt.title`.

`project.name` identifies the project and seeds web-persistence defaults. It does
not prefix schema symbols or the generated `l` API. Moving or renaming a schema
file therefore changes its public namespace and requires moving the matching
locale directory. See the [namespace contract](./docs/reference.md#namespaces-and-qualified-paths).

---

## CLI

For JavaScript projects, use the [npm launcher](./packages/cli/README.md) with a
published release. It selects a native package for your platform.

This checkout targets `@antepodeum/linguini@0.1.0-alpha.4`, which is not yet
available on npm. The crates.io build with the same version uses the older
TypeScript backend. To try this preview, run the following from the repository
root with Rust 1.87 or newer.

```bash
cargo install --locked --path crates/linguini-cli
linguini --version
```

Desktop VS Code packages bundle a matching native language server and a WASM worker fallback.
The universal VSIX uses that same worker on desktop and in the browser.
Generated tooling uses the `linguini` command by default.

Building translations does not require a CLDR download.

```
linguini init      Create a project skeleton
linguini check     Report diagnostics across schema and locale files
linguini fix       Apply quick fixes — missing files, message stubs
linguini build     Build and write codegen outputs
linguini generate  Render sample output for all locales and enum variants
linguini format    Format .lgs and .lgl files
linguini highlight Emit parser-backed JSON highlight tokens for a .lgs or .lgl file
linguini lsp       Start the language server over stdio
```

---

## Development

```bash
cargo test --workspace
```

Install the shared configuration package with `pnpm --dir packages/project install --frozen-lockfile`
before using the root runner. Build the local TypeScript runtime packages before installing
site dependencies (published packages already contain their compiled output):

```bash
node packages/scripts/prepare-runtime-packages.mjs --all
node packages/scripts/install-project-dependencies.mjs site
pnpm --dir site exec playwright install chromium  # site browser tests
pnpm --dir packages/nuxt exec playwright install chromium  # packed adapter tests
```

The repository installer refreshes local package files from the frozen dependency graph.
It restores the previous installation if refreshing fails.

The root runner provides repository-wide local verification:

```bash
pnpm dev:site --host 127.0.0.1   # site with workspace-local Linguini packages
pnpm test:quick   # project config, Rust formatting, codegen, Vite, tsc, and CLI checks
pnpm test:full    # Rust, Vite, tsc, CLI, VS Code, and real-site gates
pnpm test:site    # generate, test, check, build, and inspect the site graph
```

Open `http://127.0.0.1:5173/` after Vite reports that it is ready. Locale source edits rebuild
the generated modules automatically. Use `pnpm test:site` for the complete production check.

VS Code extension:

```bash
cd editors/vscode
pnpm install --frozen-lockfile
pnpm run compile
pnpm run open:dev
```

---

## License

Apache 2.0 — see [LICENSE](./LICENSE).

Built by [Antepod](https://github.com/antepodeum).

# Linguini site

Set `LINGUINI_COMMAND` to a matching CLI executable, or run
`cargo build --locked -p linguini-cli` from the repository root after changing the
compiler. The site uses the prebuilt workspace CLI by default.

Start the site from the repository root with the local Vite plugin.

```bash
pnpm dev:site --host 127.0.0.1
```

Open `http://127.0.0.1:5173/`. Changes under `site/linguini/` rebuild generated modules and
flow through Vite HMR. Stop the server with `Ctrl-C`.

Run the complete local site gate from the repository root:

```bash
pnpm test:site
```

That command regenerates Linguini output, runs runtime tests and Svelte checks, builds the
production site, and validates its bundle graph.

## Translation benchmark

Run `pnpm benchmark` in `site` with the workspace CLI available. The [runner](scripts/benchmark.mjs)
builds twelve independent production entries with the same Vite version, ES2022 target and
minification. The site reads the results from `.svelte-kit/linguini/benchmark.json` at build time.

Each entry renders 1, 8 or 24 English cart messages with a dynamic name. The source catalogue has
two languages and two pages of 24 messages each. The four cases are direct JavaScript, the
Linguini Vite plugin, i18next with only the required English keys, and i18next with all resources.
The scoped case isolates the cost of the general runtime. Both i18next cases accept unescaped
plain text and use in-memory resources.

The runner requires a single self-contained module, executes it against the same expected strings
and checks for markers from the other page, inactive locale and unused cart keys. Sizes include
the entry and its dependencies. Gzip and Brotli use Node's default settings.

Timing measures 250 calls to the exported render function on Node. The reported value is the
median of seven batches after two warmups. Each call changes the name. The measurement excludes
module loading, initialization, DOM updates, network and hydration. It varies by machine and load.
This fixed-locale comparison does not measure language switching or rank entire frameworks.

[Intlayer's benchmark](https://intlayer.org/doc/benchmark) measures application and framework
costs with a different harness. Results from the two suites are not interchangeable.

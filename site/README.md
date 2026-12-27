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

## Framework benchmarks

The [benchmark guide](benchmark/README.md) explains how to reproduce the library
comparisons for Svelte, React, Vue, Solid, Next.js and TanStack Start. It also
covers the SvelteKit and Nuxt measurements against the same app without a
translation library.

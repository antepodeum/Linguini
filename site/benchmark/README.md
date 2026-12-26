# Svelte translation benchmark

The comparison runs Linguini alongside the Vite + Svelte applications from
[Benchmark Bloom](https://github.com/intlayer-org/benchmark-i18n/tree/3e4a14302e6d8e2ee625326b9c4b989d11bea07a).
It follows [Intlayer’s Svelte benchmark](https://intlayer.org/doc/benchmark/svelte)
and its [metric definitions](https://github.com/aymericzip/intlayer/blob/f5e2b7ee1ef7bfd46713eb592ae900942386915e/apps/website/src/components/I18nBenchmark/benchmarkMetrics.ts).
All measurements come from one local comparison. Different machines and browser
versions can give different results.

## Reproduce the comparison

Use Bash, Git, Node 24, npm, pnpm and a host with Chromium’s system dependencies.
Build the [workspace compiler](../README.md) and install the workspace package
dependencies first. From the repository root, run

```sh
pnpm --dir packages/svelte build
pnpm --dir site benchmark
```

[The runner](run.sh) fetches the pinned revision, uses Bun 1.4.5 with Bloom’s frozen
lockfile and installs headless Chromium in a temporary directory. It prints one
JSON record per application. To keep the raw results, set `BLOOM_OUTPUT` to an
absolute path for a new directory. Running the site build alone uses the recorded
[measurements](svelte.json).

## Workload

[Preparation](prepare.mjs) adapts Bloom’s Paraglide Svelte application for Linguini,
preserving its markup, router and lazy components. Both modes compile 267 messages
in ten languages. The adapter compares every compiled message with the source.
Static mode loads translations eagerly. Dynamic mode groups components by their
loading boundary and requests only the active language.
Bloom imports Home on every route, so its text counts toward other pages on
visits to the nine remaining routes.

[The probes](measure.sh) cover the base application, seven static implementations
and four dynamic implementations. Each visits ten routes in English and French.
Timing probes use 15 iterations and a fresh base run before each library.
This is a client-rendered Vite application. SvelteKit server rendering and
page-specific translation chunks are outside this comparison.

## Reading the chart

Each bar shows the reported value with its observed minimum and maximum underneath.
A trophy marks the lowest displayed value among libraries measured in that mode.
Ties share the marker. Each mode lists only libraries measured in that mode.
The base app has no translation library and appears last for reference.
A dash means no measurement.

[The report](report.mjs) uses Bloom’s summaries. Each measurement in the data file
is a triple of value, minimum and maximum in the following column order.

| Metric | Measurement |
| --- | --- |
| Library | Gzipped JavaScript for a minimal component using the library |
| Component | Mean gzipped JavaScript per isolated component across 33 components |
| Page | Mean gzipped JavaScript requested on a route |
| Unused locales | Matches for the inactive language divided by all matched English and French phrases |
| Other pages | Matches for other routes divided by all matched route-specific phrases |
| Page load | Navigation start to the browser load event |
| Hydration | Client startup to mount in this Svelte fixture |
| Locale switch | Changing the locale selector to the document's lang attribute updating |

Sizes use 1,024 bytes per KB. Bloom reports one library size per framework,
using the [first successful library probe](https://github.com/intlayer-org/benchmark-i18n/blob/3e4a14302e6d8e2ee625326b9c4b989d11bea07a/report/scripts/summarize.ts#L1398-L1401)
for both loading modes. Component and page sizes are measured separately in each mode.

Timings use milliseconds. The two percentages count
distinct text matches. On the Linguini static homepage, Bloom found 18 English and
19 French phrases in the same JavaScript on both visits. The inactive fractions
were 19/37 and 18/37, averaging 50%. Dynamic loading had zero inactive matches.
The [matching algorithm](https://github.com/intlayer-org/benchmark-i18n/blob/3e4a14302e6d8e2ee625326b9c4b989d11bea07a/test-utils/src/pages-test.ts#L242-L272)
does not measure wasted bytes or check every language in the catalog.

Bloom watches the document language, which can change before the visible text.
The Linguini adapter waits for the selected messages before publishing the language.

Eleven of the twelve apps had at least one timing probe with a coefficient of variation above 15%.
Treat timing differences cautiously. In both modes the Intlayer fixture matched
79% of the expected English About text, below Bloom’s 90% threshold. Its values
remain visible with an asterisk. Both Linguini variants passed all 20 content checks.

[Library marks and attribution](../static/icons/benchmark/NOTICE.txt)

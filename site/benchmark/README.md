# Translation benchmarks

These comparisons use the [Benchmark Bloom applications](https://github.com/intlayer-org/benchmark-i18n/tree/3e4a14302e6d8e2ee625326b9c4b989d11bea07a)
and [Intlayer’s metric definitions](https://github.com/aymericzip/intlayer/blob/f5e2b7ee1ef7bfd46713eb592ae900942386915e/apps/website/src/components/I18nBenchmark/benchmarkMetrics.ts).
Compare libraries within the same framework and loading strategy. The applications
use different routers, renderers and component trees. Hardware and browser versions
also affect timing.

## Reproduce a comparison

Use Bash, Git, Node 24, npm, pnpm and a host with Chromium’s system dependencies.
Build the [workspace compiler](../README.md) first. Then run from the repository root

```sh
node packages/scripts/prepare-runtime-packages.mjs --all
pnpm --dir site benchmark react
```

| Argument | Application | Loading strategies |
| --- | --- | --- |
| `svelte` (default) | Vite + Svelte | Static, dynamic |
| `react` | Vite + React | Static, dynamic |
| `vue` | Vite + Vue | Static, dynamic, scoped static, scoped dynamic |
| `solid` | Vite + Solid | Static, dynamic, scoped static, scoped dynamic |
| `nextjs` | Next.js | Static, dynamic, scoped static, scoped dynamic |
| `tanstack` | TanStack Start with React | Static, dynamic, scoped static, scoped dynamic |

[The runner](run.sh) fetches the pinned revision into a temporary directory, uses
Bun 1.4.5 with Bloom’s frozen lockfile and installs headless Chromium. It prints
the report as JSON. Set `BLOOM_OUTPUT` to an absolute path for a new directory to
keep the report, individual measurements and paired baseline runs. Building the
site reads the [saved reports](../src/lib/benchmarks/data/) without running the benchmarks.

### Page loading in React and Svelte

Run `pnpm --dir site benchmark react-page` to measure the same React application
with a catalog per page and language. The [route provider](fixtures/react-page.tsx)
prepares the initial catalog before rendering. Subsequent visits reuse prepared
messages.

Run `pnpm --dir site benchmark svelte-page` for the Svelte equivalent. The
[router](fixtures/svelte-page.ts) uses [`createRouteLinguini`](../../packages/svelte/README.md#client-side-routing)
to prepare each page’s messages before publishing the route. Home stays
eagerly imported, but its translations load only on a visit to Home.
The layout stays mounted during navigation. Each page keeps its own
translations until Svelte replaces it.

The pinned React and Svelte suites have no scoped competitors. These runs
report only Linguini and the base application. Compare each with the dynamic
row from `pnpm --dir site benchmark react` or `pnpm --dir site benchmark svelte`.
Page size measures downloaded JavaScript. The component probe includes the
router wrapper and all emitted chunks, including those for other routes.

## SvelteKit and Nuxt

These two comparisons measure the cost of adding Linguini to a server-rendered
application. Each pairs the adapter with the same framework running the base
app without a translation library. Bloom has no peer suites for these hosts
at the pinned revision, so neither view awards rankings.

After preparing the runtime packages, run these commands from the repository root.

```sh
node packages/scripts/install-project-dependencies.mjs site
pnpm --dir site benchmark sveltekit
pnpm --dir site benchmark nuxt
```

The [SvelteKit](ssr/kit.mjs) and [Nuxt](ssr/nuxt.mjs) workloads use Bloom’s
Svelte and Vue pages and their original timing markers. Each route dynamically
loads its own translations for the active locale. A [separate check](ssr/check.ts)
compares the server’s page text with the hydrated DOM and switches languages
in both directions. The base app keeps the same English copy under both URL
prefixes. Its switch measures navigation alone, and its two text-match
percentages are left blank.

The first three columns show the gzipped HTML document, the number of JavaScript
files and their combined gzipped size. Each is averaged over 20 visits across
ten routes in English and French. File counts include framework and application
code. The base app’s timing samples come from its paired run immediately before
the adapter. The [report](ssr/report.mjs) uses the same timing and variation
rules as the other comparisons.

## Workload

[The Svelte fixture](prepare.mjs) and [the other fixtures](prepare-host.mjs)
adapt Bloom’s Paraglide applications. They keep the markup, routes and lazy
component boundaries and check the compiled translations against the catalog
text.

**Static** imports every language for each included namespace. The Vite
applications bundle those languages in the browser. Svelte selects messages
through the Vite plugin. React reads the route with `createLocaleContext`.
Vue, Solid and React import the generated namespaces directly.

Next.js and TanStack Start keep both kinds of imports on the server.
In **Dynamic** mode, `createPageCatalog` loads only the selected locale for
the current layout and page. With Next.js prerendering this happens during
the build. TanStack Start loads the namespaces when the route is requested.
Next.js renders display-only components on the server. Page components with
hooks receive the strings they use as props. The layout uses a React provider
for shared strings. The original lazy imports and timing hooks stay in place.
TanStack Start passes the rendered strings through route loader data.
The initial document carries those strings, and later navigations request
new route data.

The isolated component probe counts the component and the English text it
receives through props or context, including any nested banner or theme
control. With **Per page** selected, components share a namespace for their
route. Layout messages remain separate.

The [server check](ssr/check-documents.mjs) compares message keys with the
original components, checks that static and dynamic strings match, and
scans the client scripts for embedded translations. It checks the rendered
documents in all four modes across ten languages after measurement.

In **Dynamic** mode, the Vite apps for React, Vue and
Solid prepare the layout before rendering. Lazy components load their own
namespaces through a mounted React hook, Vue setup or a Solid resource.
All three prepare the visible namespaces alongside the layout on a language switch.
With **Per page** selected, components on a route share a catalog.

The dynamic React, Vue and Solid apps opt into the
[Vite path hint](../../packages/vite/README.md) for the header, footer and
theme toggle. The HTML lists their catalog URLs and static dependencies.
The browser starts fetching the selected locale’s files while downloading
the app. The JavaScript chunks stay the same. Compare
`htmlGzipSize` and `totalGzipSize` in the page captures to include the hint.

The Svelte application imports Home eagerly in both modes. Static builds
include its text on other routes. Dynamic builds use Svelte’s async compiler
and `deferLocaleUntilMount` to load Home’s messages only when Home renders.
The layout and the visible page load their messages independently.

**Component** counts all chunks emitted when building an isolated component,
including lazy imports. **Page** counts the JavaScript the browser actually
requests. A shared loader that references every route can increase the first
measurement even when the browser fetches only one route.

[The probes](measure.sh) visit ten routes in English and French. The
[Vite delivery check](check-locales.mjs) matches downloaded scripts to their
source modules across all ten languages. It can distinguish identical text
in separate catalogs, including Bloom’s English and Korean fixtures.
Dynamic builds must deliver only the requested language. Static Vite builds
must include all ten. The chart uses Bloom’s two-language phrase counts.

Each timing probe runs 15 iterations per language, with a fresh base run before each
library. The [component probe](component-probe.mjs) uses Rolldown’s comment
ranges to preserve strings such as React Router’s `"/*"` path. Bloom’s original
comment removal truncated that string and dropped four component builds.
The same correction applies to every library and the base application.

### Content checks

The [fixture corrections](align-content.mjs) run in the temporary Bloom checkout
before measurement. Svelte and Vue use Bloom’s reference About text and their
existing Intlayer dictionaries. Automatic extraction of the `Hero` performance
label could replace Svelte’s homepage dictionary or read a Vue binding before
initialization.

The Next.js and TanStack Start fixtures share the missing career listings,
product labels and settings text with their corresponding translated examples.
The affected Intlayer adapters use the route locale during rendering. The
original reference files, language checks and scoring thresholds stay unchanged.

## Reading the chart

Select a framework and a loading strategy. **Per page** selects Bloom’s scoped
comparison when the framework has one. Svelte and React have two unscoped
comparisons each. The site includes the Svelte report in the server response
and fetches other reports on first selection.

The dates span the first and last browser measurements in the comparison (UTC).
Libraries can be measured on different days. Each timing probe has its own
paired base run, so the standalone base bar can differ from that control.

Each bar shows the reported value and the observed range when it varies.
A trophy marks the lowest displayed value among applications that passed
the content checks. Ties share the marker. At least two valid readings are
needed to compare a metric. A warning triangle flags a content mismatch.
Apps that failed validation appear after the verified entries and cannot win.
The base app has no translation library and appears last for reference.
A dash means no measurement. The static Lingo.dev apps for Next.js and
TanStack Start require credentials and have no measurements in this run.

[The report](report.mjs) uses Bloom’s summaries. Each measurement in the data file
is a triple of value, minimum and maximum in the following column order.

| Metric | Measurement |
| --- | --- |
| Library | Gzipped JavaScript for a minimal component using the library |
| Component | Mean gzipped JavaScript per isolated component, summing all emitted chunks |
| Page | Mean gzipped JavaScript requested on a route |
| Unused locales | Matches for the inactive language divided by all matched English and French phrases |
| Other pages | Matches for other routes divided by all matched route-specific phrases |
| Page load | Navigation start to the browser load event |
| Hydration | Time between the application’s startup and mount markers |
| Locale switch | Changing the locale selector to the document's lang attribute updating |

Sizes use 1,024 bytes per KiB. Each strategy is summarized separately so the
[library probe](https://github.com/intlayer-org/benchmark-i18n/blob/3e4a14302e6d8e2ee625326b9c4b989d11bea07a/report/scripts/summarize.ts#L1398-L1401)
can only use that strategy’s result. A missing dynamic application stays absent
even if Bloom supplies a static fallback. A failed application has no readings.
Bloom also omits individual metrics when a probe cannot reliably identify a
library’s content.

Timings use the mean of the English and French medians, in milliseconds.
The two percentages count
distinct text matches. On the static Linguini Svelte homepage, Bloom found 18 English and
19 French phrases in the same JavaScript on both visits. The inactive fractions
were 19/37 and 18/37, averaging 50%. Dynamic loading had zero inactive matches.
The [matching algorithm](https://github.com/intlayer-org/benchmark-i18n/blob/3e4a14302e6d8e2ee625326b9c4b989d11bea07a/test-utils/src/pages-test.ts#L242-L272)
does not measure wasted bytes or check every language in the catalog.

For **Other pages**, Bloom counts normalized lines of at least 20 characters.
On the French Contact page, the static Svelte builds of Linguini and Intlayer
both include 17 Home phrases.
Linguini’s “Idée de benchmark” falls below the threshold. Intlayer’s
“Nouvelle idée de benchmark” counts, so the shares are 17/18 (94.4%) and
17/19 (89.5%). The number of matching phrases on the active page also
differs on the French Careers, Settings and Team pages.

**Page load** measures the browser’s load event. A dynamic import can start
after that event, so a localized page can record a shorter load time than the
base app even when the translated heading appears later.

**Hydration** ends at the application's mount marker. A component can mount
while its translations are still loading. **Locale switch** ends when
`<html lang>` changes, which can also happen before the translated text appears.
The Linguini Svelte example waits for the selected messages before updating
the document language.

A pulse icon marks a timing probe with a coefficient of variation above 15%
in either language.
The timing intervals show the observed minimum and maximum across languages.
Small differences between runs can change the order.

[Library marks and attribution](../static/icons/benchmark/NOTICE.txt)

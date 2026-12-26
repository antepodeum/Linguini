# Generated-code representation and allocation audit

The reviewed baseline is `ee5a575` (2026-10-28). The snapshot inventory contains 901 files,
including 197 JavaScript files with 125 distinct byte contents. A targeted scan of 71 message,
formatter, declaration-companion, and complete-project JavaScript fixture candidates was traced
back to the current generators. Retired web/Svelte implementations and historical TypeScript
comparison fixtures are not evidence of current production costs.

## Plural names versus numeric results

A prototype replaced the Russian classifier's category results with codes `0` through `5`,
while retaining acceptance of the six category names as inputs. It was compared with the
checked classifier on Node 24.13.1. Each timing used seven batches of 500,000 calls after
warmup, cycling through integers 0–199. The dispatch consumer selected one/few/fallback
results; it did not measure an entire application.

| Measurement | Category names | Numeric prototype |
| --- | ---: | ---: |
| Classifier median | 0.140 µs | 0.138 µs |
| Classifier plus dispatch median | 0.146 µs | 0.142 µs |
| Heap retained by two million results in an ordinary array | 15,986,328 bytes | 16,002,064 bytes |
| Minified module, Vite 7.3.3 | 1,098 bytes | 1,180 bytes |
| Minified module, gzip | 580 bytes | 598 bytes |
| Minified module, Brotli | 547 bytes | 547 bytes |

These local measurements do not establish a meaningful memory saving from replacing string
literals with numeric returns. The small timing difference is insufficient to justify a general
speed claim. They also do not rule out a better implementation of numeric dispatch. Minified
size includes the classifier's public category-name input handling, not its consumers.

The useful next boundary is a compiled selector outcome, rather than a global representation
change. For example, `Delivered` distinguishes `one` from its fallback, but the shared classifier
still evaluates and distinguishes `few`, `many`, and `other`. A selector plan can merge categories
that reach the same branch, remove irrelevant category rules/operands, and assign compact internal
outcome codes. Equivalent plans should share an implementation when that saves total page bytes.

Public `Plural(value)` results and accepted category-name inputs must keep their documented
meaning. Raw numeric counts and internal category codes cannot share an unqualified numeric
argument: code `3` and count `3` are different concepts. Lowered inline selectors, callable forms,
custom imported plural functions, named functions, and string interpolation all need explicit
representation/provenance handling. Simply changing the return literals would break them.

A follow-up against `3051bdb` compared complete tree-shaken Russian consumers on Vite 7.3.3
and Node 24.13.1. The prototype compiled branch-specific classifiers and shared a proven scalar
integer suffix; it introduced no operand objects. Both consumers executed their expected outputs.

| Consumer | Existing minified / gzip / Brotli bytes | Prototype minified / gzip / Brotli bytes |
| --- | ---: | ---: |
| `Delivered` only | 1,296 / 665 / 603 | 1,286 / 645 / 576 |
| `Delivered` plus callable fruit forms | 3,312 / 1,019 / 910 | 3,489 / 1,046 / 934 |

The mixed consumer still grew by 177 minified bytes and 24 Brotli bytes. Seven timing batches
of 500,000 calls showed only small differences; they do not establish a useful speed gain.
The implementation was discarded. GEN-A15 remains open: specialization must account for
coexisting selector shapes and whole-consumer costs, including normalization sharing, before
it replaces the current classifier. A smaller isolated classifier is insufficient evidence.

## Readable argument-key bindings

Argument-key tables reuse the form binding encoder instead of wrapping an already encoded
function name. For example, `__lgl___lgl_name_account$personalized_keys` becomes
`__lgl_keys_account$personalized`. Dotted components remain readable; a separate escaped-name
marker prevents collisions with dollar signs, Unicode, reserved prefixes, and hex-looking names.
The change adds no operations or allocations to generated code. Current declaration and map
snapshots remain unchanged, and the historical TypeScript comparison oracles are untouched.

Complete executed consumers compared with `4451a49`, using Vite 7.3.3 on Node 24.13.1, retain
these exact minified / gzip / Brotli sizes:

| Consumer | Before and after bytes |
| --- | ---: |
| Russian delivery, counted, and price messages with their dependencies | 5,860 / 2,317 / 2,082 |
| Qualified account greeting | 528 / 374 / 309 |
| English and French greetings | 584 / 381 / 334 |

The Russian and bilingual bundles are byte-identical. The account bundle differs only in a
minifier-selected local name and has identical sizes. This supports the naming change without
a runtime speed or general application-size claim. Existing call observation tests also execute
source message and parameter names resembling the compiler prefix.

## Exact locale checks

The generated guard compares one or two configured spellings directly. Larger sets
reuse the read-only locale tuple. A single text direction becomes a literal.
Mixed directions still resolve aliases before falling back to the base locale.

Each row measures a separate minified ES2022 consumer of the site's nine-locale
module, in Brotli bytes. The control used the earlier normalization-based guard.

| Exports | Vite 7.3.3 before / after | Vite 8.0.13 before / after |
| --- | ---: | ---: |
| `isLocale` | 677 / 102 | 685 / 99 |
| `getTextDirection` | 721 / 58 | 706 / 58 |
| All locale exports | 792 / 770 | 792 / 779 |

Both bundles agreed on the declared locales, their uppercase spellings, all keys in
the control resolution table, unknown names, and non-string values. The full site
also uses normalization for routing, so the isolated savings do not add up on a page.

## Known-locale browser routing

The site already selects a locale in the server hook. Moving its shared hooks and
controls to `createWebRouting` removed the resolver loop, source validation and
canonical redirects from the client. The routing chunk fell from 5,913 to 4,928 bytes
(2,341 to 2,038 gzip, 2,096 to 1,813 Brotli). The production graph checks every client
JavaScript file for request-only operations.

On the separate `/variants` fixture, Chromium requested 18 initial JavaScript files
both before and after the change. Summed per-file sizes fell from 101,466 to 100,080
bytes (39,583 to 39,153 gzip, 35,681 to 35,272 Brotli). The live and prerendered runs
agreed. This includes framework code. It measures the complete client transfer for
that fixture, independent of the site's routing chunk measurement.

## Optional web link operations

Link safety now has one shared TypeScript owner, selected through explicit helpers. Routing
metadata, request contexts, and locale controls omit its four methods; the DOM link adapter
imports the same combined helper. Ordinary href/URL localization shares already parsed path
mutation without reading the environment twice. No runtime or native policy generation is added.

Complete executed Vite 7.3.3 consumers compared with `99f25d4`, on Node 24.13.1, give:

| Consumer | Before minified / gzip / Brotli bytes | After minified / gzip / Brotli bytes |
| --- | ---: | ---: |
| Path locale resolution and href localization | 11,190 / 3,576 / 3,178 | 9,661 / 3,232 / 2,879 |
| Browser locale controls with persistence and navigation | 13,659 / 4,186 / 3,701 | 11,846 / 3,808 / 3,365 |

Executed production Vite 8 graphs verify that routing, controls, and metadata-only SSR hooks
omit `links.js`, while explicit combined link localization retains that owner without browser
traversal. Runtime tests preserve the single environment/URL snapshot, exclusion order and
mutation isolation, short-circuited attributes, error identity, and request direction snapshots.
These are scoped byte and structural results, without a general application-size or speed claim.
Broader platform specialization and exact composed-page delivery remain open.

## Native integer plural inputs

Shared planning now proves when zero fractional/compact operands satisfy every common guard
and the remaining rules need only a decimal integer suffix. For suffixes of at most 15 digits,
safe native integer numbers use `Math.abs(value) % modulus` before the shared category decisions.
They allocate no source string or regex match array. Other inputs retain the original parser,
including category passthrough, caller coercion, visible fractions, and bounded huge inputs.
No CLDR rules or patterns are interpreted at runtime.

The following local comparison uses the `a8fa133` baseline and its regenerated output, Vite
7.3.3, and Node 24.13.1. All 200 integer outputs match for each complete consumer. Timings are
medians of seven interleaved 500,000-call batches after 100,000 warmup calls, cycling 0–199.

| Consumer | Before minified / gzip / Brotli bytes | After minified / gzip / Brotli bytes | Before / after integer-call µs |
| --- | ---: | ---: | ---: |
| Classifier | 1,034 / 560 / 515 | 1,168 / 597 / 545 | 0.117 / 0.008 |
| `Delivered` | 1,324 / 673 / 620 | 1,458 / 714 / 642 | 0.119 / 0.012 |
| Complete `delivery` message | 4,793 / 1,505 / 1,306 | 4,927 / 1,536 / 1,328 | 0.409 / 0.071 |

The page consumer trades 22 Brotli bytes for removing parsing from normal integer calls. String
input timing was 0.429 / 0.417 µs; mixed number/string/bigint input was 0.499 / 0.373 µs. These
measurements justify this bounded fast path, without establishing a general application speed
or memory claim. Executed coercion/resource-limit tests and strict JSDoc checks cover the shared
fallback path. Branch-specific category specialization and repeated normalization remain open.

## Constant plural classifiers

A Japanese `label(count: Number) = {Plural(count)}` consumer generated at `85b4c39` still
converted every finite native number to text and matched a decimal regex before returning
`other`. When the shared decision plan has no remaining guards or category predicates, the
numeric result is known. Every finite ECMAScript Number fits the 8,192-digit expansion limit.
The emitted classifier returns that result directly and omits the now unreachable native-number
regex. Canonical string/bigint parsing, bounds, category passthrough, caller coercion, and errors
remain. An unconditional non-`other` rule also uses its actual compiled result.

The complete message consumer, including argument normalization and an exported classifier,
changes from 1,669 / 817 / 736 to 1,607 / 805 / 714 minified / gzip / Brotli bytes with Vite 7.3.3
and Node 24.13.1. Seven alternating 200,000-call batches after warmup produced:

| Complete message input | Before / after µs |
| --- | ---: |
| Integer | 0.1123 / 0.0091 |
| Fraction/exponent | 0.1797 / 0.0099 |
| String | 0.0925 / 0.1017 |
| Mixed number/string/bigint | 0.1315 / 0.0652 |

The local numeric gain and 22-byte Brotli reduction justify this specialization; string timing
shows no comparable gain. Executed tests cover Japanese, Chinese, Korean, Thai, a constant `one`
model, signed/subnormal/maximal finite numbers, compact exponents, coercion hints/error identity,
category passthrough, and both sides of the 8,192-digit boundary. Spies observe no String
conversion or regex match for finite numbers. This does not establish general application speed,
allocation measurements, selector-specific category demand, or repeated-normalization completion.

## Native integer number and currency inputs

Safe integer numbers and bigint inputs already serialize to canonical integer digits. Their
shared decimal parser now returns those digits directly, retaining the negative-zero sign and
8,192-digit bound. It skips the decimal/exponent match array, expansion, and trimming regexes.
Fractional numbers, unsafe numbers, strings, and custom objects keep the validating parser.
Executed tests disable regex execution for native integer parsing and fixed-precision currency
formatting, check both signed bounds, and preserve caller coercion and thrown error identity.

A complete English number/currency consumer compared with `d69b81c` grows from 3,556 / 1,272 /
1,152 to 3,732 / 1,325 / 1,196 minified / gzip / Brotli bytes on Vite 7.3.3 and Node 24.13.1.
The extra 44 Brotli bytes remove repeated parsing on native integer calls without duplicating
the formatter implementation. Seven alternating 200,000-call batches after warmup produced:

| Complete message input | Number before / after µs | Currency before / after µs |
| --- | ---: | ---: |
| Safe integer | 0.2933 / 0.1402 | 0.2479 / 0.0973 |
| Bigint | 0.3124 / 0.1529 | 0.2682 / 0.1059 |
| Fractional number | 0.3731 / 0.3769 | 0.3852 / 0.3886 |
| Decimal string | 0.3047 / 0.3042 | 0.2772 / 0.2738 |
| Mixed representations | 0.3333 / 0.2577 | 0.3250 / 0.2540 |

These local results support the integer path; they do not establish faster fractional/string
handling or an application-wide speed gain. Before/after execution matches for negative zero,
native integer limits, fractional/exponent inputs, non-finite values, and 8,192-digit bigints;
both versions reject oversized or malformed input. Optional fraction display can still trim
its formatted result, and broader repeated normalization remains open under OPT-A7.

## Unchanged fraction rounding

Unit rounding now returns its canonical input when its fraction already fits the selected
precision. The formatter supplies required visible padding, and unchanged digits bypass optional
trimming. No second decimal record, slice, padding, or trimming regex is needed on that number
path. Truncated/rounded results and non-unit increments retain their exact arithmetic. Fixed
currency output still applies its required padding. Fraction display has one focused canonical
template shared by all number/currency requests.

An English two-message consumer compared with the formatter output at `0f041d5` grows from
3,732 / 1,325 / 1,196 to 3,768 / 1,334 / 1,212 minified / gzip / Brotli bytes. On Vite 7.3.3
and Node 24.13.1, seven alternating 200,000-call batches after warmup give:

| Number message input | Before / after µs |
| --- | ---: |
| Safe integer | 0.1438 / 0.0659 |
| Bigint | 0.1605 / 0.0780 |
| Fractional number | 0.3741 / 0.3544 |
| Decimal string | 0.3142 / 0.2508 |
| Mixed representations | 0.2617 / 0.2017 |

The extra 16 Brotli bytes accompany a roughly halved local integer-call time and about 23%
lower mixed-input time. Currency timing shows no comparable gain: integer calls take
0.0945 / 0.0940 µs, and fractional calls 0.3897 / 0.3998 µs. These are local consumer
measurements, without an application-wide speed or memory claim. A 9,038-result differential
corpus preserves complete message output. The independent rational oracle still compares every
result at its requested precision; separate execution checks record identity, input immutability,
visible minima, ties/carries, increments, and native integer formatting with regexes disabled.

## Routing-only web persistence demand

`createWebLocaleI18n` previously attached cookie serialization and server writes to every
metadata/routing object, even when the application used only path resolution. Serialization now
lives in one shared helper, used by browser controls and server persistence. Server sinks are owned
by the existing `persistLocaleCookie` export; the metadata object retains normalized policy.

A complete consumer exporting path resolution and link localization on Vite 7.3.3 at `51a7daa` shrinks from
12,260 to 11,196 minified bytes, 3,882 to 3,585 gzip bytes, and 3,436 to 3,186 Brotli bytes.
Both versions execute the same path/fallback/link results. A separate Vite 8 graph gate proves
zero rendered bytes from persistence, browser/server transports, and unselected resolver modules,
with one chunk and no imports. Cookie writes preserve append-only headers and cookie-sink
precedence; installed strict TypeScript consumers exercise the explicit helpers and finite locales.
The complete browser-control consumer also drops server cookie sinks while retaining browser
cookie serialization: 14,165 to 13,665 minified bytes, 4,298 to 4,189 gzip bytes, and 3,813 to
3,706 Brotli bytes on the same Vite version. Executed Vite 8 controls retain preparation,
publication, storage/cookie writes, navigation, and override cleanup in order, without server
cookie code in their graph.
Generic SvelteKit hooks/browser controls can still retain their optional transports; broader
platform pruning and exact composed-page delivery remain open under WEB-A13 and MOD-A4.

## Shared date name tables

The `f5052c8` skeleton fixture repeated the same abbreviated month array for `GyMMMd` and
`yMMMd`. Sharing the complete equal vector across the locale runtime removes that duplicate
array initialization. Distinct widths and Russian grammatical contexts retain their own values;
supplied `Date` month and weekday getter counts are unchanged.

A Vite 7.3.3 bundle exporting both date formatters shrinks from 1,598 to 1,502 minified bytes,
694 to 684 gzip bytes, and 651 to 634 Brotli bytes. Both versions execute the expected CE/BCE
dates. This is a two-formatter fixture measurement. Separate real bundles prove that retaining
the table does not retain the unused era formatter and that time-only output contains no month
tables. No runtime table registry, option dispatcher, or CLDR pattern parser is introduced.

## Generated locale text references

Shared build-time `StringResultFacts` identifies locale text variables before artifact projection.
Initializers, imported globals, form branches, functions, and messages can use those strings
directly; caller parameters and unproven member references retain coercion. Executed ordinary
and physical modules record the required raw conversions, string coercion hints, and thrown
errors. No runtime fact table or lookup is emitted.

A Vite 7.3.3 consumer exporting the baseline Russian `counted` message shrinks from 5,445 to
5,437 minified bytes, 1,829 to 1,826 gzip bytes, and 1,636 to 1,633 Brotli bytes. Both bundles
execute the same expected text. This one-consumer measurement supports removing its redundant
conversion; it does not establish a general speed improvement or close GEN-A11.

## Compiled date digit substitution

The former date helper constructed and checked a symbol array from a fixed CLDR alphabet on
every numeric field, then allocated a capturing replacement callback. Shared Rust planning now
validates the ten Unicode scalars. The emitter uses direct BMP string indexing, consecutive
supplementary code-point arithmetic, or direct branches for other mappings. Each date passes
the same compiled callback to replacement.
A shared proof coalesces substitution into one pass when literals and all possible textual
symbols are free of ASCII digits. Literal digits and quarter names such as `Q1` retain numeric-
field substitution, with executed BMP and supplementary-symbol cases. ASCII-only date demand
emits no digit helper.

A native-generated Arabic consumer retaining short date, long date, and date-time messages
shrinks on Vite 7.3.3 from 3,911 to 3,557 minified bytes, 1,345 to 1,298 gzip bytes, and 1,166 to
1,127 Brotli bytes. Both versions execute identical pinned output. Instrumented execution of the
three messages records zero symbol arrays and one callback identity, replacing eleven arrays
and eleven callback identities. Three whole-result substitutions replace eleven field substitutions.
Supplementary digits, Date/string/timestamp inputs, and supplied
Date getter counts also execute explicitly. This does not establish a general timing improvement.

## Supplementary numeric digits

Native `ff-Adlm` generation exposed numeric replacement indexing supplementary digit strings
by UTF-16 unit. The generated number for `123` contained an isolated surrogate. A shared
scalar-range proof now selects direct code-point arithmetic, and number/date templates reuse
one lookup implementation. Mixed-width/nonconsecutive mappings use generated branches rather
than runtime alphabet parsing or per-call arrays. Executed number/currency cases cover all ten
digits as number, bigint, and string inputs, plus native cold/warm builds and strict JSDoc
consumers. Existing BMP snapshots remain byte-identical. This is a correctness repair, without
a timing claim.

## Form attribute demand

Whole-form dependency selection kept `emoji`, `gen`, and their functions in native output even
when no selected message used them. Shared planning now projects requested form paths. Standalone
messages use that projection directly; projects apply it automatically after message selection.
Pure unused maps and literals disappear before emission. Row objects and ordinary indexed
property access remain; eager initializers and callable rows retain their behavior.

For source `ea82945`, controlled complete-consumer builds compare the same native inputs with
only the shared project projection pass disabled/enabled. Vite 7.3.3 application minification on Node 24.13.1 gives:

| Selected messages | Minified before / after | gzip before / after | Brotli before / after |
| --- | ---: | ---: | ---: |
| English gender attribute only | 1,451 / 546 | 817 / 384 | 726 / 318 |
| English gender and nominative form | 1,539 / 1,439 | 845 / 807 | 759 / 720 |
| Russian delivery, counted, and price | 5,858 / 5,598 | 2,309 / 2,226 | 2,075 / 1,999 |

Every consumer executes matching results before/after and has one chunk without imports.
The native regression fails with the pass disabled. Enabled builds also execute cold/warm
manifests, strict message-record selection, and English/French payloads with a missing French
message resolved at build time. Separate ordinary/physical/standalone execution covers own
attributes, prototype keys, missing and Symbol keys, coercion hints, thrown error identity,
named/positional calls, eager String conversions, and exact callable-row `Object.assign` observations. Current form snapshots omit unused fields;
historical comparison oracles are unchanged.

This initial projection establishes byte savings for the selected project shapes, without a
speed or allocation claim. The physical per-page follow-up below addresses independent
attributes shared across the project. Callable/eager forms remain conservative.


## Form attributes with identical consumers

The compiler groups pure attributes by their transitive message consumers in each resolved
locale. In the native form fixture, English reads `label` and `color` together. French also
reads `label` in its gender message. The English pair now uses one table and two variant rows,
down from two tables and four rows. The French gender page still excludes both color strings.

| Complete pair payload | Minified bytes before → after | Brotli bytes before → after |
| --- | ---: | ---: |
| English, Vite 5.4.21, 6.4.6 and 7.3.3 | 653 → 634 | 358 → 352 |
| English, Vite 8.0.13 | 634 → 615 | 343 → 335 |
| French, Vite 5.4.21, 6.4.6 and 7.3.3 | 653 → 653 | 358 → 358 |
| French, Vite 8.0.13 | 634 → 634 | 343 → 343 |

These are counts of emitted object literals and bytes in complete page assets. They do
not measure retained heap or call latency. The earlier mixed gender/nominative example
below has separate consumers for each attribute.

## Sharing rows across messages on one page

The optional `form_tables` manifest entry identifies the messages that use each pure
table. Vite resolves those roots against the page locale and fallback, then combines
the selected fields before minification. Existing namespace imports use ESM aliases.
Source map lookups for moved translations point back to the original form fields.

The same native project was built with and without that entry, keeping plural specialization
and hidden source maps enabled in both runs. Each cell gives minified / Brotli bytes.

| Page and locale | Vite 7.3.3 before | After | Vite 8.0.13 before | After |
| --- | ---: | ---: | ---: | ---: |
| Gender, English | 568 / 329 | 568 / 329 | 550 / 312 | 550 / 312 |
| Gender and nominative, English | 1,471 / 711 | 1,452 / 703 | 1,435 / 681 | 1,416 / 671 |
| Gender and nominative, French | 1,538 / 742 | 1,500 / 721 | 1,502 / 717 | 1,464 / 698 |
| Self-reference and pair, French | 906 / 424 | 849 / 399 | 884 / 416 | 827 / 393 |

The French self-reference and pair page drops from four tables with eight rows to one
table with two rows. All sixteen page/locale assets execute on Vite 5–8. The pages
that use one attribute retain no extra strings or plural helpers.

## Independent attributes in composed pages

Physical form modules now emit independent attribute tables as separate named exports, imported
through the existing structured ESM namespace binding. Ordinary and standalone form layouts stay
unchanged. Attribute tables retain indexed variant rows and their own property, preserving lookup,
prototype, coercion, and missing-key behavior. Function bodies use the existing form template;
there is no extra runtime dispatcher or CLDR interpreter.

The same native cold/warm fixture compiles gender-only, nominative-only, self-attribute, callable,
eager, and mixed pages for English/French. Each page/locale has exactly one import-free asset with
only its message records. The gender page omits plural parsing and nominative strings despite
other pages using them; the nominative page omits gender strings. Sparse messages resolve inside
the effective locale payload. Actual Vite 7/8 execution, strict checked physical JavaScript, and
an application TypeScript consumer without `allowJs` preserve finite enum and plural arguments.
Opaque forms retain eager conversions and callable initialization observations. Self references
use local attribute bindings; dependencies on another form use its namespace.

Controlled fresh native builds compare the same inputs with physical attribute splitting
disabled/enabled, retaining shared project pruning in both. Node 24.13.1, Vite 7.3.3 and Vite
8.0.13 application minification give these complete-consumer minified / gzip / Brotli bytes:

| Consumer | Vite 7 before | Vite 7 after | Vite 8 before | Vite 8 after |
| --- | ---: | ---: | ---: | ---: |
| Gender page in a project also using nominative forms | 1,351 / 777 / 688 | 546 / 384 / 318 | 1,318 / 754 / 669 | 527 / 367 / 306 |
| Mixed gender/nominative page | 1,439 / 807 / 720 | 1,458 / 813 / 723 | 1,402 / 782 / 697 | 1,421 / 790 / 703 |
| Russian delivery | 2,487 / 1,148 / 1,002 | 2,515 / 1,161 / 1,010 | 2,450 / 1,129 / 978 | 2,478 / 1,141 / 989 |
| Russian counted | 3,266 / 1,511 / 1,361 | 3,220 / 1,491 / 1,342 | 3,191 / 1,460 / 1,311 | 3,145 / 1,439 / 1,294 |
| Russian delivery/count/price | 5,598 / 2,226 / 1,999 | 5,626 / 2,238 / 2,010 | 5,449 / 2,128 / 1,909 | 5,477 / 2,140 / 1,926 |
| Russian price | 2,850 / 1,421 / 1,291 | 2,850 / 1,421 / 1,291 | 2,751 / 1,357 / 1,227 | 2,751 / 1,357 / 1,227 |

All consumers execute matching results and have one chunk without imports. The native page
regression fails when splitting is disabled. A transposed outer object was discarded: Vite 7
removed its unused field, but Vite 8 retained the unrelated plural code and added eight Brotli
bytes to the gender consumer. Named exports remove that dependency on both backends.

Splitting adds 3/6 Brotli bytes to the mixed English page and increases its table/variant-row
object literals from three to six; it does not duplicate form functions. These are module
initialization structures, with no new lookup helper or per-render allocation. The subsequent
page optimization above removes those extra literals for independently selectable tables.
Eager and callable rows preserve their observable initialization behavior.
Property-read side-effect assumptions remain at backend defaults; the
[Rollup option documentation](https://rollupjs.org/configuration-options/#treeshake-propertyreadsideeffects)
explains why disabling them can remove getters and invalid-access errors.

## Findings and owners

| ID | Status | Verified evidence | Required remediation |
| --- | --- | --- | --- |
| GEN-A15 | Partial | GEN-A94 adds shared selector-category demand and ordered predicate reduction, used by standalone message closures. Consumers union their demand into one classifier; full public category values and observable errors retain their rules. Complete single/mixed/public consumers execute on Vite 7/8, with costs recorded below. GEN-A95 now selects one native-compiled union per locale-runtime owner in composed-page and lazy payloads, preserving formatter exports and sparse fallback. | Resolve equivalent category-outcome merging and repeated normalization/provenance. Continue assessing the complete configuration/helper matrix and whole-page costs. Public category strings and raw count semantics must remain intact. |
| GEN-A16 | Fixed | `shared.jinja::normalizeMessageArgs` requests `.filter(...).map(String).sort()` over own keys even when a valid named argument has no unknown keys. This shape occurs in eight scanned fixture copies. | Unknown keys are collected lazily; conversion and sorting occur only on errors. Successful named calls retain only the own-key snapshot and result array. Executed arities 0–128 count collection operations, and observation tests preserve separate classification/conversion phases, sorted errors, symbols/non-enumerable keys, getter/Proxy order, missing-key positional fallback, and frozen inputs. A local seven-batch Node comparison covered arities 1, 2, 8, 32, and 128; it does not establish a general speed improvement. No persistent sets/tables are added. |
| GEN-A17 | Fixed | `codegen-js-formatters-ru.js` tested `fraction ? ... : integer` after a fixed two-digit currency round. Integer-only plans also retained fraction/formatted scaffolding. Owner: `formatters/number.jinja`. | Mandatory fractions now concatenate directly; non-scientific integer-only plans omit fraction/formatted bindings and localize/group the integer directly. Identical sign prefixes are selected during generation. Executed USD/JPY/KWD, optional/significant fractions, negative zero, localized digits, equal prefixes, and the existing grouping/padding/rounding corpus cover the change. |
| GEN-A18 | Fixed | `date_helpers.jinja` validates an ISO date-time's calendar fields by constructing a `Date` it then discards, before constructing the final date-time. Instrumented generated code constructs two dates for `2024-01-02T13:04:05Z`, one for a date-only value, and one before rejecting February 30. | Gregorian field validation now uses arithmetic before constructing the returned date. Executed tests cover all 10,000 four-digit years against native calendar rollover, three host time zones, year zero, leap centuries, offsets, midnight rollover, malformed/time-invalid inputs, and observable supplied Date methods. Valid text values construct one Date; invalid calendar fields construct none; supplied Date objects retain identity and construct none. |
| GEN-A19 | Fixed for proven carry plans | An executed scientific number-plan probe renders `9.9` as `1.0E01` with zero allowed fraction digits. Owner: `formatters/number.jinja`. | Shared `NumberRoundingPlan` compiles literal carry results. GEN-A82 corrects its quantum proof to require divisibility of the carried mantissa itself; dividing the pre-shift ten boundary was insufficient. The emitter uses a literal one and compiled zero suffix, preserving selected precision without runtime digit slicing/concatenation or shift calculation. Executed fixed/optional/minimum/significant/increment plans cover precisions 0–6, signed carries, positive/negative exponents, zero, and number/bigint/string inputs. The build-time proof is checked against exact powers for 38 scales × 256 increments and at 255 fraction digits. GEN-A82 also replaces unproven normalization with original-mantissa rerounding and adds fixed/engineering width plans. |
| GEN-A20 | Fixed | Russian plural output tested the complete `many` predicate and then returned `other`, although its earlier fraction guard and one/few branches leave only many. | Shared plural planning proves exhaustive integer-modulo coverage across a complete finite period, with a conservative 4,096-residue build budget. The emitter replaces the final test with a return and recomputes operand/modulus demand after removing it. A mixed-modulus execution probe drops an unused modulo-30 operation while preserving 1,001 counts across number, bigint, string, negative, and fractional representations, category-name passthrough, and invalid-input rejection. Mixed/noninteger/unbounded operands and excessive periods retain their original test. The existing 24-locale/operator and huge/exponent-input corpus passes. |

The allocation changes pass all 746 workspace Rust tests on stable 1.99.1, strict workspace
Clippy, minimum-version verification on Rust 1.87, all 23 checked JS/JSDoc/TypeScript consumer
gates, and the eight site gates including real-browser SSR/hydration and payload requests.

Repeated plural normalization across calls and exact composed-page delivery remain the earlier
GEN-A11 and GEN-A10 findings. Repeated date getters cannot be blindly cached: the current date
coercer returns a supplied `Date` object, so overridden getters can be observable. Raw input
coercion and validation also remain necessary; they are not runtime parsing of CLDR patterns.

## Repeated explicit plural calls

The forwarding fixture passes the same `Plural(count)` to two functions, two forms,
and an inline binding. The generated message classifies `"000001"` once per call.
Objects whose coercion returns successive values still produce five separate results.
The first conversion remains after any earlier argument evaluation or property access.

The comparison uses identical physical consumers with and without the local category
binding. Seven alternating 50,000-call batches after warmup measured the median time
for the complete message with `"234.00"`. Times are local to this run.

| Consumer | Brotli bytes before → after | Microseconds per call before → after |
| --- | ---: | ---: |
| English, Vite 7.3.3 | 695 → 718 | 2.311 → 0.612 |
| English, Vite 8.0.13 | 675 → 695 | 2.567 → 0.642 |
| Russian, Vite 7.3.3 | 748 → 770 | 1.194 → 0.336 |
| Russian, Vite 8.0.13 | 732 → 750 | 1.331 → 0.340 |

The extra bytes preserve coercion of caller objects and functions. Single uses emit
no guard or temporary.

The separate `repeated` page in the Vite plural-demand fixture calls
`{One(value)}|{Few(value)}|{One(value)}`. The two private functions take a single
unnamed plural selector. Moving classification to the caller reduces three decimal
parses to one for `"000001"` and preserves all three object conversions. The Russian
page grows from 705 to 727 Brotli bytes on Vite 5–7 and from 688 to 714 on Vite 8.

The Russian `delivery` fixture shares a category across `Delivered`, `SizeAdj` and
`fruit.nom`. The first property lookup precedes conversion. A changing object still
converts three times, or twice if the size branch skips its selector. String inputs
such as `"000021"` now parse once. Callees still check for a preclassified value.

For the delivery-only consumer, twelve alternating 70,000-call batches per input
gave the following medians after discarding the first three batches. Times are
microseconds per call on the local machine. Ordinary number timings were close.

| Consumer | Brotli bytes | `"000021"` | `21n` | `21` | `2.1` |
| --- | ---: | ---: | ---: | ---: | ---: |
| Vite 7.3.3 | 975 → 996 | 0.419 → 0.220 | 0.629 → 0.330 | 0.082 → 0.075 | 0.155 → 0.158 |
| Vite 8.0.13 | 947 → 971 | 0.437 → 0.216 | 0.562 → 0.262 | 0.091 → 0.074 | 0.124 → 0.125 |

## Compiled Gregorian week wording

The canonical `yw` request resolves CLDR's count-specific patterns during generation. Its numeric
week domain is 1–53, so fractional/compact operands and out-of-domain rules disappear. Equal
wording merges, and only live patterns survive. Nine pinned locale tags require different live
wording; the others reduce to one pattern. Calendar arithmetic runs directly in the selected
formatter and shares its year rollover work, without an additional calendar helper call.

Literal-only alternatives also share the numeric fields. A Maltese formatter has one conversion
of the week and year around a direct wording choice. Factoring preserves field order and literal
digits, and retains first-use modulo evaluation. The raw-pattern oracle covers 413 years and
17 locale tags; supplied-Date getter counts and caller error identity remain covered. All twelve
locale outputs used by strict consumers, including the nine nonconstant tags, pass checked JS
and application TypeScript without `allowJs` on TypeScript 5.8.3, 5.9.3, and 6.0.3.

Complete executed consumers, Node 24.13.1, minified / gzip / Brotli bytes:

| Selected locale | Vite 7.3.3 | Vite 8.0.13 |
| --- | ---: | ---: |
| `en-GB` | 1,600 / 870 / 765 | 1,529 / 818 / 711 |
| `fo` | 1,632 / 906 / 802 | 1,561 / 852 / 751 |
| `ff-Adlm` | 1,651 / 939 / 809 | 1,585 / 890 / 768 |
| `mt` | 1,617 / 888 / 782 | 1,551 / 842 / 735 |

Every consumer contains one self-contained chunk. Compared with the initial internal calendar-
helper prototype, inlining saves 10–25 Brotli bytes in the first three profiles. Factoring Maltese
wording then saves 58 minified bytes and 3/2 Brotli bytes on Vite 7/8; the three constant-pattern
profiles retain their sizes. These are output-size measurements, with no timing claim. General
message-selector outcome specialization, other calendars/zones, and exact composed-
page delivery remain under remediation.

The first-weekday (`fw`) correction changes build-time constants only. Ten locale outputs pass
strict JS/application TS on TypeScript 5.8.3, 5.9.3, and 6.0.3. Eight complete Vite 7/8 consumers
execute as one self-contained chunk each. `en-GB-u-fw-mon` retains `en-GB`'s identical formatter
bytes and the 1,600/870/765 and 1,529/818/711 consumer sizes above; other weekdays use the same
compiled arithmetic with their selected constants. This adds no runtime locale parser or
preference dispatch, and makes no timing claim.

Region (`rg`), subdivision (`sd`), and ISO week preferences likewise resolve before emission
(GEN-A60). The two added validity lookups belong to the pinned Rust compiler data; generated
JavaScript does not carry them. Executed `yw` and `MMMMW` tests compare formatter bytes for
equivalent region, subdivision, ISO, and weekday preferences. All existing application goldens
retain their bytes. Corrected conventions change selected arithmetic constants and reachable
week outcomes without adding runtime preference parsing or dispatch. This is a correctness
and structure check, with no new bundle-size or timing claim.

The obsolete-subdivision follow-up (GEN-A61) adds the complete pinned validity source to the
offline maintainer tool. Regular lookup arms and other existing compiler records remain
identical. Executed regular/obsolete preference pairs emit identical `yw`/`MMMMW` formatter
bytes; raw-pattern checks also cover zero/six wording and constant Sanskrit without cardinal
rules. The registry stays in compiler data, and XML parsing runs only during offline generation.
Generated JavaScript gains no helper, preference parser, or validity table. No new timing or bundle-size claim
is made for this data-coverage correction.

A source enum or alias named `Record` previously broke the helper's utility-type annotation.
Its anonymous index-signature replacement preserves public names and runtime statements.
Actual before/after generated enum consumers execute in one self-contained chunk each and
retain byte-identical bundled code: 522/372/304 minified/gzip/Brotli bytes on Vite 7.3.3 and
503/356/289 on Vite 8.0.13. Both permanent enum/alias fixtures pass strict checked JS and
application TS without `allowJs` on TypeScript 5.8.3, 5.9.3, and 6.0.3. This is a typing
correction with no runtime work or timing claim.

Numeric helper typedefs also use reserved compiler names, preserving source enums named
`GeneratedNumeric`/`GeneratedDecimal` in standalone output. The actual generated before/after
module is identical after removing JSDoc; executed complete consumers retain byte-identical
bundles at 1,957/1,028/929 minified/gzip/Brotli bytes on Vite 7.3.3 and 1,896/995/904 on
Vite 8.0.13. Both consumers contain one self-contained chunk. Source parameter and enum types
pass the permanent checked-JS/application-TS contracts on TypeScript 5.8.3, 5.9.3, and 6.0.3.
No formatter statements, runtime parsing, or runtime type dispatch are added.

A locale variable named `undefined` previously corrupted standalone numeric sentinels. Sharing
private value bindings fixes that behavior without a wrapper, runtime lookup table, or extra
formatter branch. Complete before/after consumers execute finite inputs; the before version
throws on NaN and the after version matches ordinary/physical output. Each remains one
self-contained chunk. Measured minified/gzip/Brotli bytes:

| Bundler | Before | After |
| --- | ---: | ---: |
| Vite 7.3.3 | 1,927 / 1,016 / 918 | 1,925 / 1,016 / 916 |
| Vite 8.0.13 | 1,866 / 984 / 885 | 1,864 / 983 / 890 |

This is a correctness fix, not a uniform compression improvement: Vite 8's Brotli output grows
by five bytes. There is no timing claim. Permanent lexical-scope and positive/negative typed
consumers retain source keys and public signatures on TypeScript 5.8.3, 5.9.3, and 6.0.3.

Public export/helper collisions are resolved with local binding names and static ESM aliases.
The new native namespace and SDK public-value consumers execute on Vite 7.3.3 and 8.0.13 in
one self-contained chunk each, with no imports or dynamic imports left in the bundle. Measured
minified/gzip/Brotli bytes on Node 24.13.1:

| Consumer | Vite 7.3.3 | Vite 8.0.13 |
| --- | ---: | ---: |
| Six native namespaces | 3,017 / 1,335 / 1,212 | 2,932 / 1,327 / 1,207 |
| Five SDK public values | 2,167 / 1,082 / 974 | 2,098 / 1,052 / 956 |

The previous generated modules fail to import because of duplicate bindings, so these are
post-fix consumer sizes, not a before/after compression improvement or timing claim. Existing
non-colliding runtime, declaration, and source-map snapshots remain byte-identical. The fix adds
no runtime registry, wrapper function, or CLDR interpretation.

Canonical month-week (`MMMMW`) formatting reuses the finite wording planner. Its arithmetic
reads the month, day, and weekday once each, without year/leap work or a calendar helper call.
The minimum-days convention restricts the plural domain before emission: one-day first weeks
cannot reach zero, and first weeks requiring at least three days cannot reach six. Equal
wording and month tables share the existing specialization and literal-choice models.

Twelve complete generated locale outputs pass strict checked JS and application TS without
`allowJs` on TypeScript 5.8.3, 5.9.3, and 6.0.3. Executed consumers each contain one
self-contained chunk. Node 24.13.1 minified/gzip/Brotli bytes:

| Locale | Vite 7.3.3 | Vite 8.0.13 |
| --- | ---: | ---: |
| `en-GB` | 1,488 / 844 / 726 | 1,429 / 798 / 684 |
| `fa` | 1,617 / 970 / 814 | 1,558 / 922 / 773 |
| `mt` | 1,540 / 871 / 765 | 1,481 / 826 / 721 |
| `zh` | 1,490 / 857 / 746 | 1,431 / 811 / 689 |

This extends a previously rejected request; these are post-change consumer sizes, not a
before/after improvement or timing claim. Existing formatter/declaration/map goldens retain
their bytes. New curated month-week fixtures join the strict date-consumer gate.

A week-date family with equal compiled count variants no longer requires cardinal-rule data.
The planner proves equality during generation and emits one unconditional pattern. Existing
formatter/declaration/map goldens are byte-identical; the new Sanskrit fixture contains both
families, localized digits, and the selected abbreviated month vector without a classifier.

Four generated locale outputs (`sa`, `ccp`, `aa`, `la`) pass strict checked JS/application TS
on TypeScript 5.8.3, 5.9.3, and 6.0.3. Complete consumers using both year/week and month/week
messages execute as one self-contained chunk each. Node 24.13.1 minified/gzip/Brotli bytes:

| Locale | Vite 7.3.3 | Vite 8.0.13 |
| --- | ---: | ---: |
| `sa` | 2,073 / 1,108 / 933 | 1,999 / 1,066 / 889 |
| `ccp` | 2,302 / 1,127 / 949 | 2,228 / 1,088 / 908 |

These requests previously failed to build. The figures are post-fix consumer sizes, with no
before/after size or timing claim. Differing wording and missing fallback records still fail;
there is no assumed runtime category or new runtime fallback.

Public classifiers with intrinsic/helper names use static export aliases. After the expected
function-name/export substitution, the generated executable statements match the ordinary-name
classifier exactly. Both variants execute through a consumer exporting the same `classify`
API, in one self-contained chunk each:

| Bundler | Ordinary name: minified / gzip / Brotli | Protected custom name |
| --- | ---: | ---: |
| Vite 7.3.3 | 901 / 530 / 478 | 901 / 530 / 478 |
| Vite 8.0.13 | 884 / 520 / 468 | 884 / 520 / 468 |

Vite 7 chooses different minified local names while retaining identical sizes. Vite 8 produces
byte-identical bundles. Numeric/category results and invalid-value errors execute on Node
24.13.1. These are equality measurements against an equivalent valid classifier name, not a
before/after improvement for the previously broken name, and make no timing claim.

Programmatic IR type keywords now receive safe type identifiers without changing value names
or runtime expressions. Permanent enum/alias projects cover 21 names, qualified short aliases,
compiler-prefix separation, and positive/negative type contracts. Checked JS and application TS
without `allowJs` pass on TypeScript 5.8.3, 5.9.3, and 6.0.3.

Controlled before/after SDK projects for an enum named `string` and an alias named `undefined`
execute through complete consumers as one self-contained chunk each. Both cases retain
byte-identical bundles: 489/350/291 minified/gzip/Brotli bytes on Vite 7.3.3 and 470/334/274 on
Vite 8.0.13, measured on Node 24.13.1. The before versions render correctly but fail TypeScript
checks; the correction is to the type contract. There is no runtime registry, wrapper, or
classification added, and no timing claim.

## Native Date annotations beside source types

An unqualified SDK source enum named `Date` captures the generated date input alias, rejecting
native instances in TypeScript although a forwarded explicit date formatter executes them.
Qualified `globalThis.Date` input/result annotations share one host-type template. The source
`Date` enum and programmatic `globalThis` type keep their own exports and finite values.

The permanent fixture checks ordinary, physical, and standalone execution and strict positive/
negative consumers on TS 5.8.3, 5.9.3, and 6.0.3. Eleven changed existing JavaScript goldens have
identical executable syntax after comments are removed; existing source-map goldens and frozen
comparison runtimes are unchanged.

A complete SDK consumer calls its named function's short-date formatter through the generated
locale message. Both versions execute Date instances and ISO text in one self-contained chunk.
App builds on Node 24.13.1 retain byte-identical before/after bundles:

| Bundler | Before minified / gzip / Brotli | After minified / gzip / Brotli |
| --- | ---: | ---: |
| Vite 7.3.3 | 1,461 / 798 / 698 | 1,461 / 798 / 698 |
| Vite 8.0.13 | 1,398 / 750 / 652 | 1,398 / 750 / 652 |

The correction adds no runtime expression or operation and makes no timing claim.

## Shared digit replacement callbacks

Number and currency formatters created a replacement callback per invocation; scientific
formatting created separate callbacks for its mantissa and exponent. A build-time binding pool
now interns digit alphabets. Numeric requests and dates reuse the same compiled lookup function;
different alphabets retain independent functions, and ASCII-only output emits none.

A controlled native project contains number, USD currency, and date messages. Each complete
consumer executes in one self-contained chunk with no static or dynamic imports. Five rounds
of all three messages expose 11 distinct replacement functions before the change and one after
it, on both Vite versions. Text, negative zero, and UTC year rollover remain identical. These
are observed function identities, not heap-size or timing measurements.

Another 32 before/after consumers use physical message entries for number-only or date-only
selection. Unminified Vite 7/8 builds exclude the unrelated date or decimal parser, execute
identical text in one self-contained chunk, and retain the callback reuse after tree shaking.

Node 24.13.1 minified/gzip/Brotli bytes:

| Locale | Bundler | Before | After |
| --- | --- | ---: | ---: |
| `ar-EG` | Vite 7.3.3 | 3,780 / 1,652 / 1,486 | 3,692 / 1,637 / 1,478 |
| `fa` | Vite 7.3.3 | 3,886 / 1,718 / 1,519 | 3,798 / 1,708 / 1,509 |
| `ff-Adlm` | Vite 7.3.3 | 4,008 / 1,717 / 1,519 | 3,916 / 1,703 / 1,513 |
| `ccp` | Vite 7.3.3 | 4,099 / 1,777 / 1,567 | 4,009 / 1,758 / 1,561 |
| `ar-EG` | Vite 8.0.13 | 3,649 / 1,553 / 1,403 | 3,561 / 1,556 / 1,397 |
| `fa` | Vite 8.0.13 | 3,751 / 1,655 / 1,460 | 3,663 / 1,649 / 1,456 |
| `ff-Adlm` | Vite 8.0.13 | 3,877 / 1,653 / 1,464 | 3,785 / 1,645 / 1,455 |
| `ccp` | Vite 8.0.13 | 3,964 / 1,672 / 1,478 | 3,874 / 1,665 / 1,478 |

All minified consumers shrink by 88–92 bytes. Compression is not uniformly smaller: Arabic
gzip on Vite 8 grows by three bytes, and Chakma Brotli is unchanged there. The change removes
per-call callback creation without introducing a runtime lookup registry or CLDR parser.

## Runtime link mutation queues

The DOM observer counted text nodes and duplicate records toward its overflow threshold even
when neither added a traversal root. That promoted a batch to a document scan. The queue now
reports whether it accepted a root, and only that work advances the overflow counter.

A fixture with 600 anchors measures follow-up work after its initial scan. Adding 300 text
nodes changes scheduled tasks from one to zero and visited elements from 601 to zero. A batch
of 300 attribute records for one changed link still schedules one task, but visits one element
instead of 601. Both animation and timer modes execute these checks through complete minified
consumers. Package tests also retain the overflow fallback across one/multiple batches, the
256-element frame budget, download/ignore handling, explicit refresh, and cleanup.

The consumers compile the maintained web package, create its routing metadata, and initialize
runtime link localization. Each executes in one chunk without static or dynamic imports.
Node 24.13.1 minified/gzip/Brotli bytes:

| Bundler | Before | After |
| --- | ---: | ---: |
| Vite 7.3.3 | 9,853 / 3,797 / 3,417 | 9,851 / 3,801 / 3,415 |
| Vite 8.0.13 | 9,646 / 3,682 / 3,323 | 9,644 / 3,684 / 3,332 |

Minified output shrinks by two bytes. Gzip grows by four/two bytes respectively; Brotli falls
by two bytes on Vite 7 and grows by nine on Vite 8. These are operation counts and complete
consumer sizes, without a timing or heap-size claim. The observer still examines mutation
records to find affected roots; the bounded frame budget applies to element traversal.

The subsequent lifecycle fix also makes `refresh()` and repeated `destroy()` inert after
disposal. A throwing document getter exposes two invalid accesses and exceptions before the
fix, and zero accesses/exceptions after it; the observer disconnects once. Both animation and
timer consumers cancel pending traversal. Relative to the queue optimization above, the
guards add 17 minified bytes and four/three Brotli bytes on Vite 7/8:

| Bundler | Before cleanup fix | After cleanup fix |
| --- | ---: | ---: |
| Vite 7.3.3 | 9,851 / 3,801 / 3,415 | 9,868 / 3,806 / 3,419 |
| Vite 8.0.13 | 9,644 / 3,684 / 3,332 | 9,661 / 3,688 / 3,335 |

These complete consumers retain the queue operation counts above and one self-contained chunk.
The figures establish observable cleanup behavior and code size, without a heap-size claim.

## Decimal-separator visibility

GEN-A70 retains the semantic difference between `0` and `0.` in the shared pattern/number
plan. The ECMAScript template folds this metadata into selected concatenation. For an ASCII
integer plan without padding, the return expression appends the separator directly; padding
and digit-localization plans retain the intermediate string when they reuse it. No runtime
flag, pattern parser, or extra helper is emitted.

Complete Vite 7/8 consumers import one integer formatter from the regenerated ten-export
fixture. Each retains only its selected export, executes the five integer corpus inputs plus
NaN/infinity, and emits one self-contained chunk without imports. Node 24.13.1
minified/gzip/Brotli bytes:

| Bundler | Ordinary integer | Always-visible separator |
| --- | ---: | ---: |
| Vite 7.3.3 | 1,257 / 686 / 625 | 1,261 / 690 / 630 |
| Vite 8.0.13 | 1,232 / 670 / 612 | 1,236 / 673 / 615 |

The corrected output requires `+"."`, adding four minified bytes on either bundler. Gzip grows
by four/three bytes and Brotli by five/three. This is a corrected-output comparison, rather
than a claim that incorrect output was equivalent or that heap use or execution time improved.
The initial template retained an unnecessary intermediate binding; folding it into this return
reduced the Vite 7 cost from fourteen extra minified bytes to four.

All 3,438 existing pinned pattern parts use `false`. Eight native number/currency/date
consumers across `ar-EG`, `fa`, `ff-Adlm`, and `ccp` retain byte-identical Vite 7/8 programs,
including identical gzip/Brotli sizes, text, shared digit callbacks, and one chunk per entry.
Existing application goldens retain their code, declaration, and map bytes. Profile v8 extends
compiler metadata; direct Rust struct literals require the new boolean field, as described in
the migration notes. These results do not complete the remaining numeric-pattern model gaps.

## Currency affix provenance

GEN-A71 keeps literal currency marks separate from substitution slots in compiler metadata.
The common number planner expands only slots, producing final prefix/suffix strings before
ECMAScript rendering. Generated formatters gain no runtime affix arrays, slot dispatch,
pattern parser, or substitution helper. Native previews use the same resolved strings.

A shared ten-case contract exercises parsing, planning, native previews, and generated
positive/negative calls. Twenty results match ICU 78.3 with fraction precision fixed to zero,
isolating affix behavior from currency precision defaults. Cases include literal marks,
literal/slot order, repeated slots, suffixes, explicit negative affixes, and doubled apostrophes.

All 6,876 profile-v9 affixes flatten to the exact previous compiler artifact. Pinned literal
fragments contain no currency marks, so existing substitutions retain their text. Eight complete
native Vite 7/8 number/currency/date consumers remain byte-for-byte identical, including
minified/gzip/Brotli sizes, output, callback sharing, and one self-contained chunk per entry.
All existing application code/declaration/map goldens also retain their bytes.

This is a prerelease Rust source change: prefix/suffix fields now require typed affixes.
The API checker passes its 223 lints per affected crate, but its documented type-change
limitation does not establish source compatibility. A compiler witness rejects legacy string
assignments and accepts their typed replacements. All 71 local full-profile gates pass.
Wider currency display markers remain explicitly unsupported; this correction
does not claim complete currency-pattern support or improved execution time or heap use.

## Currency letter-boundary alternatives

GEN-A72 selects full pinned `alphaNextToNumber` patterns in the shared Rust currency planner.
Native previews and target rendering use the same style, symbol, boundary, separator, precision,
and rounding choices. Unicode 16.0 classification stays in the compiler. The ECMAScript numeric
template is unchanged: it receives the selected constants, without runtime classification,
option objects, alternative-pattern tables, or CLDR parsing.

A shared 32-pattern corpus retains the selected raw patterns and executes 64 positive/negative
results against both native previews and generated formatters. Independent ICU 78.3 formatting
uses those explicit pinned patterns and resolved symbols/precision. This verifies the numeric
rendering without treating the host's legacy currency-spacing selection as the oracle for
CLDR's full alternatives. The corpus includes alternatives that move the symbol, change grouping,
or replace an explicit accounting negative pattern with implicit negation.

Complete native consumers render ordinary numbers, USD, CHF, and dates in eight locales. Each
Vite 7/8 entry emits one chunk with no static or dynamic imports. All 16 preserve ordinary
number/date results and digit-callback sharing/counts. Minified/gzip/Brotli bytes:

| Locale | Vite 7 before → after | Vite 8 before → after |
| --- | --- | --- |
| en | 3920/1586/1439 → 3924/1593/1444 | 3761/1528/1377 → 3769/1534/1382 |
| agq | 3932/1628/1470 → 3940/1610/1452 | 3779/1544/1401 → 3795/1550/1398 |
| ccp | 4383/1792/1589 → 4363/1798/1607 | 4224/1696/1502 → 4212/1734/1533 |
| bn | 4205/1789/1574 → 4209/1793/1577 | 4046/1692/1488 → 4054/1696/1492 |
| fa | 4171/1746/1547 → 4175/1751/1554 | 4012/1685/1492 → 4020/1690/1496 |
| ar-EG | 4064/1669/1506 → 4064/1669/1506 | 3911/1582/1425 → 3911/1582/1425 |
| de-CH | 3891/1546/1402 → 3891/1546/1402 | 3738/1486/1340 → 3738/1486/1340 |
| km | 4062/1701/1500 → 4064/1705/1504 | 3903/1617/1422 → 3907/1621/1426 |

The four unaffected ar-EG/de-CH programs retain exact bytes. Other consumers have corrected
currency output; their size changes include required spacing and pattern placement/grouping.
These are complete-consumer costs, without timing or heap-use claims. All previous metadata
retains exact bytes after removing the new alternative fields. The Rust SDK's two added fields
are a documented source break; the common planner's new currency entry point is additive.
All 71 local full-profile gates, Rust 1.87 native/WASM, strict JS 5.8/5.9, and offline
reproducibility checks pass. All 45 rebuilt production locale payloads retain exact paths and bytes.

## Optional integer zeros

GEN-A73 compiles zero integer omission from the shared numeric plan. For selected fixed-fraction
patterns such as `#.0`, the formatter changes the rounded integer `"0"` to an empty string before
formatting the body. Carry already happened, so `0.96` still becomes `1.0`. Prefix/suffix text,
signed zero, grouping, padding, and digit substitution retain their owners. Optional-fraction,
significant, and scientific plans keep their existing integer rules. Generated code receives no
runtime option or pattern parser.

The shared 15-pattern corpus has 180 ICU 78.3 results using the formatter's existing half-up
rounding contract. Native fraction previews execute 156 results and explicitly reject the other
24 percent/padding cases. Generated code executes all results with string/number inputs, plus
bigint equivalence, a thousand-digit bigint, coercion count/error identity, signed zero, and
nonfinite fallback. The curated program also passes strict JS on TS 5.8/5.9/6.

All 5,265 current pinned pattern parts require an integer digit. Sixteen complete native Vite 7/8
number/USD/CHF/date consumers retain byte-identical programs, compressed sizes, results, and
callback sharing. A selected consumer imports just one generated style:

| Style | Vite 7 minified/gzip/Brotli | Vite 8 minified/gzip/Brotli |
| --- | --- | --- |
| Required integer (`0.0`) | 1293/700/634 | 1268/687/624 |
| Optional integer (`#.0`) | 1312/709/639 | 1287/695/634 |

The optional style adds a 19-byte minified comparison in both builds. Each consumer emits one
chunk, one `render` export, and no static/dynamic imports; other styles, affixes, and Unicode digit
tables are pruned. Both execute the selected behavior and observe input coercion once. These
measurements establish payload costs and pruning, without an execution-time or heap-use claim.
Rust 1.87 native/WASM, workspace Clippy, and 223 patch-level common-codegen API checks pass.

## Compiler lookup stack use

GEN-A74 addresses the Windows debug CLI stack overflows in [push run 46063349104](https://github.com/antepodeum/Linguini/actions/runs/46063349104).
A local native `build` reproduces the overflow with a 1 MiB main-stack limit. Unoptimized
lookup match arms constructed each large formatting record by value. Profile v11 assigns each
record a scoped static owner; private lookups return references and public APIs copy just the
selected record after locale fallback. Calendar rows retain their shared static symbol groups.

The same Linux debug binary's disassembled functions have these explicit stack reservations:

| Private lookup | Before, bytes | After, bytes |
| --- | ---: | ---: |
| Number | 1,072,600 | 40 |
| Currency | 1,221,064 | 40 |
| Date | 1,713,656 | 40 |
| Calendar | 1,468,888 | 72 |

These measurements describe the lookup functions, without asserting a total process-memory
bound or a cross-platform assembly layout. Complete native `build` and `generate` calls,
including forwarded Date aliases and two skeletons, pass with both 1 MiB and 256 KiB main stacks.
A Rust regression exercises the lookup families on a 256 KiB thread. The debug CLI grows from
289,089,688 to 289,858,528 bytes as records acquire static storage; this is a compiler artifact,
not an application-payload measurement.

Removing only the new ownership wrappers and private reference return types reproduces the
previous compiler table byte for byte: 766 number, 766 currency, 765 date, and 3,060 calendar
records retain their data. Public lookup signatures and returned values remain unchanged.
All locked workspace tests pass on Node 20. Strict Clippy, Rust 1.87 native/WASM, offline
reproducibility, and all 223 patch-level CLDR API checks pass. Sixteen complete native Vite 7/8
number/USD/CHF/date consumers retain identical programs, compressed sizes, outputs, and callback
sharing. Hosted Windows confirmation remains a separate integration receipt.


## Numeric padding widths

GEN-A76 replaces full-result string concatenation and character-array construction used only
for padding width. Rust counts resolved affixes and scientific symbols. Templates measure the
numeric body before digit substitution: each mapped digit still occupies one Unicode scalar.
Supplementary separators contribute compiled UTF-16 corrections; grouping counts use the
selected primary/secondary widths inside the existing grouping branch. Optional decimals add
their correction only when displayed. No extra traversal of the numeric output is required.
Patterns whose affixes already exhaust both signed widths omit padding entirely.

The new executed corpus covers 2,496 comparisons across fixed/optional/significant fractions,
integer-only/forced-decimal output, scientific signs, equal/unequal/delayed grouping, all four
padding positions, zero/short/wide limits, signed zero, rounding carry, and thousand-digit input.
ASCII, Arabic, Adlam, Chakma, mixed BMP/supplementary digits, and supplementary affixes and
multi-character separators retain Unicode scalar widths. Expected padding uses the unpadded
result's independently counted scalars. Existing literal-output padding tests remain intact.
Execution disables string iteration and verifies zero additional character-code reads.

Complete tree-shaken consumers of the generated template output, compared with `09394e6` on
Node 24.13.1, preserve output and emit one `render` export/chunk without imports. Vite 7.3.3
and 8.0.13 produce these minified/gzip/Brotli sizes:

| Vite | Selected plan | Before bytes | After bytes |
| --- | --- | --- | --- |
| 7 | ASCII digits/separators | 1514/802/734 | 1519/803/737 |
| 7 | Arabic digits, supplementary affixes | 1632/895/820 | 1639/896/823 |
| 7 | Adlam digits, BMP separators | 1599/847/784 | 1606/849/782 |
| 7 | Chakma digits, supplementary separators | 1624/872/810 | 1671/890/829 |
| 7 | ASCII digits, supplementary separators | 1550/833/768 | 1595/856/788 |
| 7 | Equal scalar-width affixes | 1526/817/754 | 1517/814/748 |
| 8 | ASCII digits/separators | 1467/781/712 | 1465/774/707 |
| 8 | Arabic digits, supplementary affixes | 1585/873/794 | 1592/871/795 |
| 8 | Adlam digits, BMP separators | 1552/827/754 | 1552/820/751 |
| 8 | Chakma digits, supplementary separators | 1577/851/782 | 1613/864/799 |
| 8 | ASCII digits, supplementary separators | 1503/813/741 | 1544/833/761 |
| 8 | Equal scalar-width affixes | 1479/797/731 | 1470/792/724 |

All twelve consumers create zero string iterators for padding instead of one. This establishes
removal of that traversal and character array, without an execution-time or retained-heap claim.
Supplementary separators need selected arithmetic and increase some payloads; the largest
observed change is 47 minified and 20 Brotli bytes. None of the current pinned numeric patterns
requests padding, so this arithmetic is absent from their generated implementations. Existing
application code, declarations, and maps remain unchanged; curated padding fixtures exercise
the selected implementations.

## Compiler source-map traversal

GEN-A77 removes growing-prefix rescans from module framing and original-position resolution.
New statements contribute their newline count once. Requested source offsets are sorted and
resolved through disjoint byte intervals, retaining the original generated-map order and UTF-16
column semantics. This includes multiple mappings within a single long source line.

The encoder uses O(M log M) sorting and O(M) temporary storage for M mappings. Text traversal
is proportional to emitted statement text and the used source prefixes. This exchanges compiler
scratch storage for removal of repeated text work; it makes no execution-time or retained-heap
claim. Complete-project JavaScript, declarations, and source maps retain their existing golden
bytes. Focused Unicode/map/provenance tests and strict crate Clippy pass. Application runtime
code and payload costs are unchanged.

## Native fractional plural inputs

GEN-A79 adds a conservative shared-plan proof that every category requires `v = 0`.
For classifiers already using the native integer-suffix path, finite fractional numbers now
return `other` before string conversion or regex parsing. Safe integer operations are unchanged.
Permissive, negated, and modular guards retain their ordinary evaluation; string visible digits,
compact exponents, BigInts, object coercion, and invalid-input errors preserve their contracts.
Executed Russian/Ukrainian cases disable String conversion and regex matching on proven paths,
including subnormals and the native fractional precision boundary.

A complete Vite 7.3.3 consumer compared with `cf65806`, built and executed on Node 24.13.1,
retains one `render` export in one import-free chunk and identical representative results.
Minified/gzip/Brotli bytes change from 925/537/485 to 963/545/492. The added selected branch
trades 38 minified and 7 Brotli bytes for avoiding fractional-input text work. This establishes
operation removal, without an execution-time or retained-heap claim.

## Declaration provenance lookup

GEN-A80 completes a separate source-map rendering follow-up: shared type declarations and
message namespace types no longer recount the complete preceding output or search all schema
origins for each member. A borrowed-name index preserves declaration-kind separation and the
last matching origin. Each scope tracks its current line and maps newly appended fragments.
Nested group documentation/opening lines and descendant/sibling offsets preserve their owners.

For S distinct origins, the ordered index takes O(S) compiler scratch storage and O(S log S)
construction; individual lookups take O(log S). Text counting no longer revisits growing prefixes
within a scope. Nested type rendering still traverses the rendered child text at its ancestors;
this is not a claim that every compiler traversal is eliminated. Generated code, declarations,
and source-map bytes retain their existing snapshots. No runtime bytes or operations change,
and no compiler timing or retained-heap measurement is claimed.

## Scientific normalization records

GEN-A81 replaces nested scientific normalization results with a flat mantissa/exponent record.
Each zero/nonzero branch constructs one record rather than a decimal plus a result wrapper.
The caller retains its original sign source and uses the normalized mantissa for both rounding
and unchanged-record fraction reuse. Frozen canonical input checks retain immutability; the
existing precision/carry, localized digits/symbols, padding, and expansion-bound corpora pass.
All 50 formatter tests and the registered strict checked-JavaScript runtime fixture pass.

Complete consumers compared with `496b424`, built and executed on Node 24.13.1, each retain
one `render` export/chunk, no imports, and identical results for zero, negative zero, carries,
positive/negative and extreme exponents, numbers, strings, and BigInts. Sizes are minified/gzip/
Brotli bytes:

| Vite | Selected digits | Before | After |
| --- | --- | --- | --- |
| 7.3.3 | Latin | 1856/903/835 | 1843/889/824 |
| 7.3.3 | Persian | 1975/996/922 | 1962/982/907 |
| 7.3.3 | Adlam | 1961/963/901 | 1948/948/882 |
| 7.3.3 | Mixed BMP/supplementary | 2126/1015/942 | 2113/1001/929 |
| 8.0.13 | Latin | 1831/883/815 | 1810/869/801 |
| 8.0.13 | Persian | 1950/978/902 | 1929/961/884 |
| 8.0.13 | Adlam | 1936/944/875 | 1915/929/862 |
| 8.0.13 | Mixed BMP/supplementary | 2101/994/912 | 2080/980/905 |

This removes one object construction in the normalization source. It is not a measured
retained-heap or execution-time claim. Non-scientific implementations emit no new code.
GEN-A82 below supplies scientific integer-width metadata and fixed/engineering lowering.

## Scientific width and precision specialization

GEN-A82 retains scientific-only integer widths in compiler metadata and resolves fixed widths,
engineering exponent steps, and fraction/significant/unlimited precision in shared Rust plans.
Normalizers are emitted once per selected layout. The checked fixture shares its engineering
normalizer across finite, unlimited, and quantum requests and emits no default one-digit
normalizer. Unlimited precision emits no rounding call or record alias, and minimum exponent
width one emits no padding call. Unproven quantum carries alone select the numeric shift helper;
its arguments describe actual input shifting rather than CLDR pattern interpretation.

The carry proof now checks whether the carried mantissa is a multiple of the quantum.
When that proof fails, exponent adjustment rerounds the original mantissa. The independent
oracle uses ICU 78.3 `DecimalFormat`, exact `StringPiece` inputs, and half-up rounding. Its 800
results across 32 patterns execute in both generated functions and native numeric previews.
Existing application code/declaration/map goldens retain their bytes. The additional metadata
belongs to the offline compiler input and is absent from application JavaScript.

Complete consumers built and executed on Node 24.13.1 each emit one `render` export/chunk,
no imports, and the selected oracle results. Sizes are minified/gzip/Brotli bytes:

| Vite | Selected pattern | Bytes |
| --- | --- | --- |
| 7.3.3 | `000.00E0` | 1846/887/822 |
| 7.3.3 | `##0.00E0` | 2357/1047/987 |
| 7.3.3 | `###E0` | 1524/787/719 |
| 7.3.3 | `##0.7E0` | 2092/971/904 |
| 8.0.13 | `000.00E0` | 1813/868/800 |
| 8.0.13 | `##0.00E0` | 2308/1030/956 |
| 8.0.13 | `###E0` | 1499/766/700 |
| 8.0.13 | `##0.7E0` | 2057/954/879 |

These are absolute costs for corrected selected implementations. No execution-time or
retained-heap improvement is claimed. GEN-A83 brings native previews onto these shared plans,
including scaling, significant precision, and padding; it adds no application runtime code.

## Normalized significant precision

GEN-A84 collects the input shapes of every caller of each significant rounding/padding helper.
Scientific normalization already establishes the first significant position. A helper used only
by these mantissas therefore omits concatenating and searching the digits again. Its compiled
integer-width bound also removes unreachable integer-rounding branches. Input-derived fraction
limits remain checked when any ordinary caller needs the same dynamic rounding helper.

When the only significant rounding precision has a one-digit normalized mantissa, the canonical
fraction-rounding template emits its literal precision directly, without a dynamic helper.
Padded result records, fresh zero records, and frozen input behavior are preserved. Ordinary
unit-rounding helpers continue reusing unchanged canonical records. The proof is conservative
for mixed callers and independent of their order; no runtime shape flag or CLDR data is added.

The 800 independent ICU expectations execute both with all requests sharing helpers and with
each request emitted alone. Additional mixed-precision checks retain ordinary tiny-fraction
rounding, zero/significant padding, immutable inputs, and the 8,192-digit expansion error.
Operation spies observe no first-digit search during normalized rounding/padding. This does
not remove input parsing or the first significant search needed to normalize tiny input values.

Complete consumers compared with `9f9d204` on Node 24.13.1 retain one `render` export/chunk,
no imports, and identical results. Sizes are minified/gzip/Brotli bytes:

| Vite | Selected pattern | Before | After |
| --- | --- | --- | --- |
| 7.3.3 | `##0.00E0` | 2357/1047/987 | 2111/978/916 |
| 8.0.13 | `##0.00E0` | 2308/1030/956 | 2068/958/886 |

Fixed `000.00E0`, unlimited `###E0`, quantum `##0.7E0`, the ordinary significant and scientific
consumers of `decimal-separator.js`, and the Latin scientific consumer of `scientific.js` retain
their previous bundle bytes on both Vite versions. A new explicit three-significant-digit
scientific consumer costs 1979/924/863 and 1938/904/838 bytes respectively; it has no prior
checked-fixture counterpart, so these are absolute sizes. No execution-time or retained-heap
improvement is claimed. Multiple significant precisions retain their shared dynamic helper
rather than duplicating a literal rounding body for every precision.

## Required significant fraction digits

GEN-A85 removes trim/scan/pad work when a scientific request has equal significant minimum and
maximum precision. One-digit mantissas retain the padded rounding fraction; engineering results
keep only the fraction digits left by their rounded integer width. This accounts for carries
within an exponent group: `10.00` at three significant digits must become `10.0`. Zero uses its
compiled zero suffix. Helpers are selected only for callers still needing significant padding.
When precision exceeds the maximum mantissa integer width, the fraction is proven nonempty
and concatenates directly. Ordinary and optional significant requests retain their existing path.

The same 800 ICU results pass with shared and isolated helper sets, including wide integer-only
rounding and engineering carries. Mixed caller ordering, minimums below maximum precision,
and normalized-padding operation checks remain covered. Executed complete consumers compare
with `f717a83` on Node 24.13.1; each has one `render` export/chunk and no imports. Sizes are
minified/gzip/Brotli bytes:

| Vite | Consumer | Before | After |
| --- | --- | --- | --- |
| 7.3.3 | Engineering three significant digits | 2111/978/916 | 2025/944/880 |
| 8.0.13 | Engineering three significant digits | 2068/958/886 | 1990/926/859 |
| 7.3.3 | Fixed three significant digits | 1979/924/863 | 1861/880/815 |
| 8.0.13 | Fixed three significant digits | 1938/904/838 | 1828/865/796 |

The other six consumers from GEN-A84 retain their previous bytes on both Vite versions.
These changes remove the selected source operations and helper; no execution-time or
retained-heap improvement is claimed.

## Leading numeric separators

GEN-A86 recognizes ordinary leading decimal/group separators in the offline compiler. Existing
numeric metadata and templates express their behavior; application code gains no pattern parser
or option dispatcher. Six patterns add 48 exact ICU 78.3 expectations to the parser/generated/
native corpus. Leading grouping is also exercised by the
[ICU compatibility tests](https://github.com/unicode-org/icu/blob/main/icu4c/source/test/testdata/numberformattestspecification.txt).
Quoted punctuation and malformed-group rejection retain their separate checks.

An executed complete consumer of the existing optional-integer formatter remains byte-identical
to `749bfd8` on Vite 7.3.3 and 8.0.13: 1338/718/652 and 1313/706/643 minified/gzip/Brotli bytes.
The newly accepted `.0` consumer costs 1338/719/649 and 1313/706/643 bytes respectively. These
are absolute new-consumer costs, not a before/after speed or size improvement. Each emits one
`render` export/chunk without imports; unused added fixture exports are removed. Pinned CLDR
artifact bytes remain unchanged. GEN-A87 below covers fraction-only scientific mantissas.

## Fraction-only scientific layouts

GEN-A87 compiles the zero-integer mantissa position into its own normalizer. Its first significant
digit is immediately after the separator, so existing literal fraction rounding handles both
unit and quantum precision. No significant helper or integer-binding/zero-test scaffolding is
selected for canonical fraction-only requests. Carry proofs resolve `.10`-style results in Rust;
unproven quanta reround the original mantissa at the adjusted exponent. Bare `.E0` retains
unlimited precision and a visible separator. No runtime CLDR syntax or options are introduced.

Eleven new patterns extend the independent exact-decimal ICU corpus to 43 patterns and 1,075
results. These execute with combined helpers, isolated helpers, and native previews. Zero-width
carry proofs are checked across 38 fraction scales and 256 increments; zero fraction precision
conservatively retains rerounding. Localized/supplementary digits and literal exponent symbols,
signed zero, frozen inputs, and strict checked JavaScript remain covered.

Eight existing complete consumers retain byte-identical bundles against `413c911` on Vite
7.3.3 and 8.0.13. Newly supported consumers have these absolute minified/gzip/Brotli costs on
Node 24.13.1; each executes its oracle samples and has one `render` export/chunk without imports:

| Vite | Pattern | Bytes |
| --- | --- | --- |
| 7.3.3 | `.00E0` | 1765/853/788 |
| 8.0.13 | `.00E0` | 1732/833/764 |
| 7.3.3 | `.##E0` | 1833/871/806 |
| 8.0.13 | `.##E0` | 1800/852/787 |

These are new supported semantics, not a measured speed or retained-heap improvement. Pinned
compiler artifacts retain their bytes; existing public source formatter options are unchanged.

## Currency-code affixes

GEN-A88 resolves `¤¤` independently of `¤` through shared typed affix planning. Code validation,
uppercase conversion, symbol/code substitution, and letter-boundary selection happen in Rust.
Generated functions contain selected prefix/suffix literals, without currency-slot tags,
replacement loops, code normalization, or new runtime options. Missing code context fails
before emission. Existing application code/declaration/map goldens retain their bytes.

The shared 17-pattern corpus has 34 exact ICU 78.3 expectations, including quoted marks,
mixed symbol/code positions, suffixes, and explicit negative affixes. Its oracle disables
legacy currency-spacing insertion at integer precision, isolating affix resolution from
independent spacing/precision policy. The oracle also reproduces all 1,075 prior scientific
expectations with its unchanged default mode. Native/generated execution and the strict-JS
fixture preserve input representations and coercion/error observations.

New complete consumers execute on Node 24.13.1 and emit one `render` export/chunk without
imports or unselected affix literals. These are absolute minified/gzip/Brotli costs:

| Vite | Consumer | Bytes |
| --- | --- | --- |
| 7.3.3 | ISO-code prefix | 1181/650/611 |
| 8.0.13 | ISO-code prefix | 1160/635/601 |
| 7.3.3 | Mixed symbol/code prefix | 1185/652/586 |
| 8.0.13 | Mixed symbol/code prefix | 1164/637/578 |

No execution-time or retained-heap improvement is claimed. Other currency display widths and
the broader exact page/helper requirements remain open.

## Native wide rounding increments

GEN-A89 removes the native preview's `u16` increment bound. A private numeric-rounding module
retains the small-integer arithmetic path and adds exact decimal remainder/subtraction/addition
for larger increments, using the shared compiled half-way threshold. Significant precision
selects unit rounding before inspecting the inactive fraction quantum. Small half-way decisions
also use the integer remainder and first discarded digit, removing their temporary remainder/
threshold strings. No new dependency or application runtime implementation is introduced.

Nineteen plans have 506 exact rational expectations, verified independently by
`tests/support/number-quantum-oracle.py`. Native and generated formatters execute the same corpus,
including odd/even ties, 16/32/64-bit boundaries, 255-digit increments, and an 8,000-digit input.
The existing native numeric/scientific/padding/affix/input-limit corpora remain covered. Invalid
plans still fail explicitly; 65,536 now has an actual formatted-result assertion. Generated
production JavaScript and application payloads are unchanged, so no transfer-size, application
speed, or measured retained-heap improvement is attributed to this native-only correction.

## One ISO input parse

GEN-A90 consolidates date-only/date-time recognition and timezone extraction into one anchored
ISO match. The date-only branch constructs its returned Date directly instead of calling a
single-use wrapper. Calendar validation, timezone-free UTC interpretation, numeric TimeClip,
and supplied-Date identity and observations remain unchanged. These are application input
operations, not CLDR pattern parsing.

Executed spies require one regex execution per string and zero for non-string inputs. The
10,000-year calendar oracle, three host zones, malformed inputs, construction counts, supplied
Date methods, and thrown error identity remain covered. All 214 ECMAScript unit tests pass;
strict checked JavaScript covers date, week, and current runtime fixtures.

Five complete before/after consumers execute strings, numbers, and Date objects, reject invalid
calendar/clock/offset inputs, and each emit one self-contained chunk with no dynamic imports.
Node 24.13.1, minified / gzip / Brotli bytes; baseline `8349f67`:

| Consumer | Vite 7.3.3 before → after | Vite 8.0.13 before → after |
| --- | --- | --- |
| Flexible time period | 1170 / 632 / 565 → 1009 / 594 / 530 | 1117 / 592 / 523 → 979 / 576 / 510 |
| Localized date/clock digits | 1165 / 637 / 564 → 1004 / 599 / 531 | 1122 / 600 / 530 → 984 / 586 / 516 |
| Year and era | 960 / 538 / 478 → 799 / 500 / 443 | 921 / 499 / 442 → 783 / 484 / 432 |
| Week year | 1349 / 720 / 663 → 1188 / 688 / 628 | 1304 / 687 / 631 → 1166 / 675 / 612 |
| Constant week wording | 1176 / 675 / 628 → 1015 / 636 / 583 | 1128 / 648 / 592 → 990 / 625 / 544 |

No elapsed-time or retained-heap improvement is claimed. No source syntax, formatter API,
calendar/zone coverage, or page-delivery criterion changes in this receipt.

## Source-selectable percent plans

GEN-A91 exposes the already compiled pinned percent patterns through
`@number(style = "percent")`. Common planning selects the pattern before target rendering;
native preview and generated code use the same scale/precision/grouping/affix decisions. The
existing canonical numeric template and helpers emit the implementation. Explicit decimal
requests normalize to the default request, preventing duplicate formatter functions when both
spellings occur. Unused styles do not introduce dispatch or locale data into the runtime.

An ICU 78.3 oracle with pinned patterns/grouping and half-up rounding verifies 234 outcomes
across thirteen locales. Native/generated source comparisons execute 1,872 cases through aliases,
explicit annotations, nested calls, inline inputs/defaults, callable forms, and decimal controls.
String/number/bigint representations, signed zero, exact large values, coercion count/error
identity, resource limits, invalid inputs, and the existing nonfinite fallback remain covered.
The checked fixture shares one parser, scale-by-100 helper, and integer-rounding helper across
its selected outputs. Ordinary, physical, and standalone module execution verifies canonical
request reuse, named/positional calls, and omission of an unused Date alias's runtime.

Complete executed Vite consumers each emit one self-contained chunk and run their independent
locale expectations. Rendered-export metadata and script sentinels verify that unselected
exports and digit systems are absent. Absolute minified / gzip / Brotli bytes on Node 24.13.1:

| Selected locale | Vite 7.3.3 | Vite 8.0.13 |
| --- | --- | --- |
| English | 1529 / 776 / 713 | 1502 / 756 / 694 |
| Turkish | 1527 / 774 / 712 | 1500 / 755 / 690 |
| Persian | 1626 / 861 / 786 | 1597 / 841 / 758 |
| Ewe | 1529 / 776 / 713 | 1502 / 756 / 694 |
| Adlam Fula | 1624 / 832 / 770 | 1595 / 812 / 747 |

These are costs of a newly selectable style, not before/after savings. Existing application
code/declaration/map goldens retain their bytes; no timing, retained-heap, broader numeric-style,
or exact page-delivery completion is claimed.

## Source-selectable standard scientific patterns

GEN-A92 retains the pinned standard scientific pattern in each of 766 number records and
exposes it through `@number(style = "scientific")`. The common selector feeds the existing
canonical number template and demand-selected helpers. No application-side style dispatcher,
pattern parser, or host formatter is added. The usual `#E0` form retains unlimited mantissa
precision; bracketed patterns and the exponent-free Lao/Sinhala patterns retain their own form.
Removing the new fields from the compiler artifact reproduces v12 byte for byte. Source inputs,
identities, and coverage counts are unchanged.

The generic maintainer oracle now serves both number styles. ICU 78.3 truncates supplementary
digits in multi-digit exponents, so it formats numeric fields with ASCII digits and then uses
its integer/fraction/exponent field positions to substitute complete localized digit strings.
Affixes, separators, signs, and digits embedded in literal symbols remain outside that operation.
This corrects eight scientific expectations containing broken surrogate output while retaining
all 234 percent expectations exactly. Seventeen scientific locales contribute 340 independent
arithmetic/layout outcomes; shared source harnesses execute 4,592 native/generated comparisons
across both styles and decimal controls. Exact large/fractional inputs, signed zero, positive/
negative exponents, bounds, coercion observations, and error identity remain covered.

The checked scientific fixture shares one parser and one normalizer, retaining integer rounding
only for the two exponent-free locale patterns. Mixed ordinary/physical/standalone execution
shares decimal defaults and the selected percent/scientific helpers, excluding an unused Date
alias's runtime. Existing code/declaration/map goldens, including the percent fixture, retain
their bytes. Complete formatter consumers run the independent results, each emitting one
import-free chunk; rendered exports and digit-system sentinels verify pruning.

Absolute minified / gzip / Brotli bytes on Node 24.13.1:

| Selected locale | Vite 7.3.3 | Vite 8.0.13 |
| --- | --- | --- |
| English | 1464 / 752 / 688 | 1441 / 734 / 672 |
| Hindi, bracketed | 1470 / 761 / 696 | 1447 / 745 / 680 |
| Persian | 1580 / 843 / 766 | 1557 / 832 / 748 |
| Adlam Fula | 1569 / 811 / 746 | 1546 / 798 / 734 |
| Chakma | 1565 / 798 / 734 | 1542 / 786 / 719 |
| Lao, exponent-free | 1175 / 644 / 598 | 1154 / 629 / 569 |

These are new-style costs, not measured before/after reductions or general application sizes.
No timing, retained-heap, engineering/precision-option, calendar/zone, or exact page-delivery
completion is claimed.

## Source-selectable ISO currency display

GEN-A93 exposes `display = "code"` on currency annotations. Common planning selects uppercase
ISO text before choosing the complete pinned letter-boundary pattern, retaining its spacing,
negative/accounting affixes, separators, grouping, and supplemental fraction precision. The
canonical numeric template receives the resolved plan; application code contains no display
selector, currency lookup table, CLDR parser, or host formatter. Explicit symbol display shares
the omitted default request.

The existing generic ICU oracle adds optional currency/display arguments, applying standard
currency precision and the selected code symbol. Legacy spacing is disabled to isolate the
already selected pinned pattern. All 234 percent and 340 scientific expectations replay exactly.
Eighty-eight currency plans across eleven locales contribute 704 exact outcomes. Native previews
execute those results directly; six source code-display paths plus two symbol controls add
1,408 native/generated comparisons. JPY/KWD precision, unknown-code fallback, separator overrides,
minimum grouping thresholds, bidi/supplementary digits, exact large values, carries, signed zero,
coercion count/error identity, and validation remain covered.

Ordinary, physical, and standalone module execution verifies named/positional calls and one
shared default-symbol request. The checked fixture shares one parser and the selected zero-,
two-, and three-fraction rounding helpers. Existing code/declaration/map goldens retain their
bytes. Complete executed formatter consumers each emit one import-free chunk; export metadata,
currency-code sentinels, and digit-system checks verify that unselected data is absent.

Absolute minified / gzip / Brotli bytes on Node 24.13.1:

| Selected formatter | Vite 7.3.3 | Vite 8.0.13 |
| --- | --- | --- |
| English USD standard | 1455 / 780 / 719 | 1416 / 759 / 689 |
| English USD accounting | 1480 / 789 / 728 | 1441 / 765 / 700 |
| Egyptian Arabic USD | 1545 / 859 / 785 | 1504 / 841 / 765 |
| Swiss French JPY | 1291 / 708 / 650 | 1268 / 689 / 629 |
| Hindi KWD | 1469 / 788 / 724 | 1430 / 767 / 705 |
| Adlam Fula unknown ZZZ | 1542 / 832 / 765 | 1503 / 812 / 743 |

These are costs of the new display option, not measured before/after savings. No timing,
retained-heap, other currency display/cash-option, or exact page-delivery completion is claimed.

This audit supplements the [fixture review](./generated-code-review.md). It does not close the
remaining optimization, payload-delivery, or calendar/time-zone/skeleton requirements.

## Standalone selector-category demand

GEN-A94 compiles one classifier for the union of all category distinctions in a standalone
message closure. It preserves public category values, errors, input coercion, category-name
passthrough, and earlier overlapping rule precedence. Predicate selection happens in Rust;
no CLDR syntax, category-demand table, or selector-policy interpreter enters generated code.

The planner checks all 32 category subsets across 24 pinned locales and four synthetic rule
families. Generated reduced/full classifiers execute across the same 24 locales, while twelve
ordinary/physical/standalone project comparisons cover single, mixed, explicit-other, and
public-category consumers in Russian, English, and Japanese. The tests retain fractional,
compact, huge integer/string, expansion-limit, coercion, and invalid-input observations.

Complete Russian standalone message consumers execute as one import-free chunk on Node
24.13.1, Vite 7.3.3, and Vite 8.0.13. The baseline substitutes the unchanged full classifier into
the same freshly compiled closure. Other generated statements remain identical.

| Consumer | Vite | Before minified / gzip / Brotli bytes | After minified / gzip / Brotli bytes |
| --- | --- | ---: | ---: |
| One versus fallback | 7 | 1,448 / 801 / 716 | 1,408 / 774 / 686 |
| One versus fallback | 8 | 1,413 / 780 / 692 | 1,374 / 752 / 663 |
| Shared one/few consumers | 7 | 1,504 / 822 / 732 | 1,505 / 821 / 731 |
| Shared one/few consumers | 8 | 1,469 / 800 / 710 | 1,470 / 799 / 707 |
| One plus public category | 7 | 1,457 / 807 / 719 | 1,457 / 807 / 719 |
| One plus public category | 8 | 1,422 / 786 / 698 | 1,422 / 786 / 698 |

Mixed consumers retain one classifier rather than duplicating selector-specific parsers. Their
remaining predicates already match the previous exhaustive-tail optimization; replacing its
unobserved final category grows minified output by one byte while compressed output shrinks
slightly. Public-category consumers are byte-identical. No timing, retained-heap, repeated
normalization, physical-runtime, or composed-page completion is claimed. GEN-A15 stays partial.

## Page payload plural-category demand

GEN-A95 supplies Vite with native-compiled message-category demand and only the reachable unions
of those demands. Variant files live in owned generated build output. Page compilation chooses
one classifier per actual locale-runtime owner, retaining formatter exports from their original
module. Full-category results and distinct explicit-other branches retain complete classifiers.
Category-name inputs remain valid even when that category has no numeric rule in the locale.
Neither compiler metadata nor inactive variants enter application payloads.

A native project exercises ordinary physical references against page and lazy payloads on Vite
7.3.3 and 8.0.13, Node 24.13.1, Russian, sparse regional Russian, and French. Five initial pages
and one lazy closure each produce one self-contained file per locale. All four source-map modes
retain executable results and readable sources. The minified baseline uses the same freshly
compiled project with only the optional plural metadata omitted, exercising older prebuilt
manifest compatibility through the public plugin API. Both paths preserve category passthrough,
coercion hints/counts, thrown error identity, formatter results, and exact message sets.

| Russian page/payload | Vite | Full minified / gzip / Brotli bytes | Scoped minified / gzip / Brotli bytes |
| --- | --- | ---: | ---: |
| One-category message plus number formatter | 7 | 2,971 / 1,371 / 1,249 | 2,931 / 1,346 / 1,222 |
| One-category message plus number formatter | 8 | 2,890 / 1,325 / 1,201 | 2,851 / 1,298 / 1,177 |
| Mixed one/few functions and named/direct forms | 7 | 1,901 / 975 / 856 | 1,902 / 974 / 853 |
| Mixed one/few functions and named/direct forms | 8 | 1,852 / 950 / 837 | 1,853 / 949 / 836 |
| One message plus public category | 7 | 1,547 / 846 / 745 | 1,547 / 846 / 745 |
| One message plus public category | 8 | 1,506 / 828 / 731 | 1,506 / 828 / 731 |
| Distinct explicit-other fallback | 7 | 1,540 / 861 / 763 | 1,540 / 861 / 763 |
| Distinct explicit-other fallback | 8 | 1,503 / 839 / 740 | 1,503 / 839 / 740 |
| Static message | 7 | 51 / 71 / 55 | 51 / 71 / 55 |
| Static message | 8 | 44 / 64 / 48 | 44 / 64 / 48 |
| Lazy few-category message | 7 | 1,480 / 832 / 730 | 1,461 / 819 / 716 |
| Lazy few-category message | 8 | 1,443 / 810 / 710 | 1,424 / 796 / 697 |

The rebuilt site passes its production graph gate across nine locales and all nine SSR/browser
tests. Selected-locale preloads, no-JavaScript rendering, concurrent request isolation, and lazy
request/cache behavior remain intact. No additional classifier request is introduced. These
checks establish this category-selection boundary, without a speed/heap claim or completion of
equivalent-outcome merging, repeated normalization, opaque callable-form properties, unselected
adapter capabilities, or the complete composed-page configuration matrix.

## Callable-row intrinsic attribute names

GEN-A96 fixes cold module failure for callable rows with attributes named `name`, `length`,
`caller`, `arguments`, or `__proto__`. The compiler selects static own data descriptors for
affected rows and emits one direct property-definition call. Initializers still evaluate in
source order; the row stays callable and keeps its function prototype. A type-only generic
assertion retains callable/field inference without a runtime wrapper or field-policy table.
Rows without these names retain the existing emission path.

The shared source fixture executes native check/build/preview and ordinary/physical/standalone
ESM, including named calls, eager initializer counts, thrown error identity, and own-property
flags. Independent-name cases prove every collision selects the corrected path; an ordinary
label control retains assignment emission. The curated checked-JavaScript program and positive/
negative TypeScript calls join the existing runtime CI gate. All pre-existing goldens retain
their bytes.

Complete fixture consumers execute as one import-free chunk on Node 24.13.1:

| Vite | Minified / gzip / Brotli bytes |
| --- | ---: |
| 7.3.3 | 1,887 / 902 / 801 |
| 8.0.13 | 1,848 / 878 / 779 |

The previous program throws before rendering, so these are absolute corrected-consumer costs,
not a speed or size-improvement claim. Broader callable-attribute pruning remains open.

## Date skeleton year-width adjustment

GEN-A97 resolves year-width variants such as `yyMd` and `yyyyMd` from an otherwise identical
pinned skeleton during compilation. Exact records retain precedence. The adjustment changes
only unquoted year runs, retaining the pattern's field kinds, literal bytes, order, and other
locale width overrides. Templates consume the resulting field plan through existing padding
and digit helpers; no new runtime matcher, pattern catalog, or formatter option is introduced.

The pinned-record matrix checks all 508 Gregorian locale records. A maintainer ICU 78.3 oracle
seeds its independent pattern generator with each pinned skeleton/pattern pair, isolating width
adjustment from its bundled locale data. Proleptic Gregorian UTC formatting supplies 2,646
expectations across 294 plans, fourteen locales, widths two/four/six, BCE/era years, week-year
boundaries, and supplementary digits. Generated functions execute those expectations using
numeric timestamps and supplied Dates in three host zones, preserving one year getter read
and caller error identity. Native previews execute the same corpus; six source paths add
2,268 native/generated comparisons. Six projects retain ordinary/physical/standalone behavior.

Native check/build/preview, an unmatched-field failure that preserves previous output, and the
existing strict date JS/TS gate pass. A complete three-format English consumer uses an aliased
default, a forwarded formatter result, and a callable form. Both Vite versions emit one
import-free chunk, execute the corpus, and preserve three year reads for three formatter calls:

| Vite | Minified / gzip / Brotli bytes |
| --- | ---: |
| 7.3.3 | 1,745 / 927 / 807 |
| 8.0.13 | 1,689 / 912 / 804 |

The previous generator rejected these skeletons, so these are absolute supported-consumer
costs. Existing code/declaration/map goldens retain their bytes. No speed/heap improvement or completion of
general distance matching, missing-field synthesis, calendars, zones, or the full page matrix
is claimed.

## Default date request reuse

GEN-A98 canonicalizes date-only `style = "medium"` to the default request before helper
selection. An alias, direct inputs, a forwarded function result, an inline input, and a
callable form share one date formatter. Date-plus-time, time-only, and skeleton controls
retain separate functions. Multi-argument requests retain all arguments for validation.

The pattern matrix covers all 508 Gregorian records. Four locales execute ordinary,
physical, and standalone output, including named calls, BCE/CE timestamps, caller getter
counts, and thrown error identity. Native source previews match generated output, and the
curated consumer passes the existing strict JavaScript/TypeScript gate.

The complete nine-format-use English consumer emits one import-free chunk:

| Vite | Before minified / gzip / Brotli | After minified / gzip / Brotli |
| --- | ---: | ---: |
| 7.3.3 | 2,177 / 974 / 860 | 2,043 / 964 / 862 |
| 8.0.13 | 2,115 / 961 / 851 | 1,987 / 957 / 842 |

Both retain identical outputs and eight year-getter reads for eight date-bearing calls.
The Vite 7 Brotli result increases by two bytes despite removing a duplicate implementation;
no across-the-board compressed-size or execution-speed improvement is claimed.

## Equal literal plural outcomes

GEN-A99 removes source-span differences from decoded literal outcome comparison during common
plural-demand planning. Functions, nested selectors, and forms whose numeric categories all
produce the same literal retain validation and coercion without numeric category predicates.
Expression identities remain conservative. The original IR and its source provenance remain
unchanged; public category results, distinct `other` arms, and missing fallbacks retain the full
classifier when their distinctions remain observable.

Four locale projects execute ordinary/physical/standalone consumers across numeric/category
inputs, fractional/compact/huge strings, invalid limits, named arguments, selector coercion
counts, and thrown error identities. The selected compiler variants have empty category demand.
The fixture's three calls retain three input coercions and one nested-selector coercion.
The curated output passes strict JavaScript and TypeScript checking.

One import-free chunk contains the complete three-call Russian consumer:

| Vite | Before minified / gzip / Brotli | After minified / gzip / Brotli |
| --- | ---: | ---: |
| 7.3.3 | 1,563 / 861 / 769 | 1,192 / 703 / 617 |
| 8.0.13 | 1,528 / 842 / 753 | 1,161 / 685 / 603 |

Native page integration also executes the equal-outcome page across three locales, sparse
fallback, four source-map modes, minification, legacy manifests, and the existing lazy boundary.
Each scenario emits 21 self-contained locale payloads. For the single-call Russian page:

| Vite | Legacy full classifier minified / gzip / Brotli | Selected classifier minified / gzip / Brotli |
| --- | ---: | ---: |
| 7.3.3 | 1,457 / 816 / 717 | 1,086 / 655 / 570 |
| 8.0.13 | 1,420 / 795 / 694 | 1,053 / 636 / 547 |

This establishes literal-outcome demand reduction, without an execution-speed/heap claim or
completion of repeated normalization, general expression equivalence, or all page configurations.

## Reuse normalized scaling fractions

GEN-A100 removes a second trailing-zero trim from positive decimal scaling. The formatter
calls scaling directly after input parsing; its fractional suffix is therefore empty or still
ends in the parser's last nonzero digit. Integer normalization and expansion checks remain.
Exact rational comparisons cover both supported positive shifts, signed zero, exponent input,
large fractions, frozen parsed records, and boundary rejection. An operation spy verifies zero
fraction trims during scaling. The existing independent ICU styles and checked JS/TS pass.

Each complete formatter consumer emits one import-free chunk and retains input coercion and
caller error identity:

| Consumer | Vite | Before minified / gzip / Brotli | After minified / gzip / Brotli |
| --- | --- | ---: | ---: |
| English percent | 7.3.3 | 1,504 / 769 / 705 | 1,486 / 766 / 702 |
| English percent | 8.0.13 | 1,477 / 749 / 684 | 1,459 / 747 / 680 |
| English/Russian/Arabic percent | 7.3.3 | 2,061 / 915 / 840 | 2,043 / 912 / 837 |
| English/Russian/Arabic percent | 8.0.13 | 2,024 / 863 / 793 | 2,006 / 861 / 788 |

The shared helper eliminates one regex/replace operation per scaling call. These results do
not establish elapsed-time or heap improvements, or eliminate repeated plural normalization.

## Same-field date skeleton widths

GEN-A101 extends build-time matching from year widths to unambiguous numeric/text widths
with the same fields. Exact records retain precedence. Matching-width locale overrides,
default clock widths, quoted literals, field kinds, and grammatical contexts survive adjustment;
numeric and textual pattern fields never convert into one another. Conflicting equal-distance
patterns fail. The unified scanner replaces the separate year-width implementation.

The independent ICU oracle is seeded with pinned skeleton/pattern pairs exported through
`tests/support/date-skeleton-inputs.rs`; `tests/support/date-skeleton-widths.py` reproduces the
256-plan, sixteen-locale corpus. Its 2,304 expectations cover numeric padding, wide/narrow month
names, weekday/quarter widths, default clock widths, BCE/era years, and supplementary digits.
Generated code executes in three host zones. Native previews execute the corpus, while six
source paths add 2,592 native/generated comparisons using one shared date-corpus harness.
Six projects exercise defaults, aliases, functions, and callable forms in ordinary/physical/
standalone output. Getter counts and caller error identity remain observable.

Checked JavaScript/TypeScript, the native unmatched-field preserved-output regression, and
scoped Clippy pass. Existing code/declaration/map goldens retain their bytes. The complete
three-format English consumer emits one import-free chunk, preserving two year reads for its
two date-bearing calls:

| Vite | Minified / gzip / Brotli bytes |
| --- | ---: |
| 7.3.3 | 1,703 / 919 / 800 |
| 8.0.13 | 1,653 / 902 / 789 |

The previous compiler rejected these requests, so these are absolute supported-consumer costs.
There is no runtime matcher or raw pattern catalog, and no speed/heap claim. Cross-field
substitution, missing-field synthesis, calendars, zones, and the broader page matrix remain open.

## Separate date/time skeleton composition

GEN-A104 resolves separately matched date and time fields, then composes the selected pinned
patterns during generation. Exact/complete matches retain precedence, including locale width
overrides; a conflicting complete match is not bypassed by splitting. Composition selects full
for wide month plus weekday, long for wide month, medium for abbreviated month, and short for
other widths, including narrow months. Inserted patterns retain quoting and literal markers.

`tests/support/date-skeleton-composition.py` seeds ICU 78.3 with pinned date/time and all four
joining patterns. The sixteen-locale corpus checks 176 composed patterns. It also supplies
1,125 output expectations for 125 plans, executed with numeric and supplied-Date input in three
host zones. The other 51 cases verify patterns: ICU deliberately suppresses optional midnight,
and its generic UTC label differs from the existing pinned standard-name fallback. These are
explicit compatibility limits, not altered expected output. Existing raw-rule day-period and
localized-zone tests retain their coverage. The oracle makes a pinned `hm` pattern's `B` explicit
when necessary so ICU does not replace that exact locale override with implicit `a`.

Native previews consume the compatible output corpus; six source paths add 2,484 generated/native
comparisons. Six projects exercise schema defaults/aliases, functions, callable forms, positional/
named arguments, caller error identity, and three year reads in ordinary/physical/standalone output.
Checked JS/TS covers the curated generated fixture. An unsupported field still preserves prior
owned output; the old failure input is now a supported composed request.

The complete English consumer calls three combined formatters and emits one import-free chunk:

| Vite | Minified / gzip / Brotli bytes |
| --- | ---: |
| 7.3.3 | 2,105 / 1,007 / 884 |
| 8.0.13 | 2,051 / 1,021 / 885 |

These requests previously failed, so the figures are absolute costs. Application code receives
no skeleton matcher, CLDR pattern catalog, or composition interpreter. No elapsed-time or heap
improvement is claimed. Appending other fields, cross-field substitutions, calendars, selectable
zones, and the broader exact-page delivery matrix remain open.


## Fractional-second skeleton matching

GEN-A105 lets seconds-plus-fraction requests match a pinned seconds pattern. The shared planner
inserts the locale decimal separator and requested `S` width while preserving seconds widths,
quoting, exact/complete overrides, and ambiguity rejection. Separators containing apostrophes or
ASCII field letters are escaped as literals. A missing seconds field does not activate this rule.
Existing selected-pattern templates perform truncation/padding at millisecond precision; there
is no runtime CLDR pattern parser, new generic formatter, or extra date-field scan.

`tests/support/date-skeleton-fractions.py` reproduces 128 plans and 1,920 independent ICU 78.3
outcomes across sixteen locales. The oracle is seeded with the pinned seconds/date/composition
patterns and decimal symbol. Inputs cover zero/nonzero milliseconds, widths one through six,
negative timestamps, BCE/CE, localized and supplementary digits, and combined date/time requests.
Generated functions execute numeric and supplied-Date inputs in three host zones, reading
milliseconds once per call and preserving the caller's thrown error identity.

Native previews execute the complete corpus; six source paths add 4,320 generated/native
comparisons. Six locale projects exercise defaults, aliases, functions, forms, positional/named
calls, ordinary/physical/standalone modules, one year read and three fraction reads per message.
Checked JS/TS covers the curated fixture. Existing snapshots retain their bytes.

The complete three-formatter English consumer emits one import-free chunk:

| Vite | Minified / gzip / Brotli bytes |
| --- | ---: |
| 7.3.3 | 1,786 / 880 / 773 |
| 8.0.13 | 1,742 / 852 / 745 |

The earlier compiler rejected these skeletons, so these are absolute consumer costs. Existing
formatting bodies retain their behavior; no elapsed-time or heap improvement is claimed. General
field appending/substitution, calendars, selectable zones, and exact-page delivery remain open.


## Static fractional zero suffixes

GEN-A106 replaces `padEnd` for fraction widths 4–12 with a short compiled zero literal.
The three-digit `padNumber` result has at least three characters, so appending `width - 3`
zeros and slicing to the requested width preserves the previous result even for a supplied
Date getter returning an out-of-range number, string, or object. The slice is retained for
those observable values. Larger widths keep dynamic padding to avoid expanding literal data.

A control fails before the change because the old formatter invokes `padEnd`. It then passes
for every millisecond value 0–999 across widths 1–16, plus negative/long/fractional/non-finite
and nonnumeric getter results, one getter/string conversion, and thrown error identity.
Operation spies observe zero padding-method calls at widths 4–12 and one for larger widths.
The 128-plan pinned ICU corpus and six ordinary/physical/standalone projects retain their
outputs, with one millisecond read per formatter. Strict generated JS/TS passes.

The same complete English three-formatter consumer still emits one import-free chunk:

| Vite | Before minified / gzip / Brotli | After minified / gzip / Brotli |
| --- | ---: | ---: |
| 7.3.3 | 1,786 / 880 / 773 | 1,772 / 879 / 774 |
| 8.0.13 | 1,742 / 852 / 745 | 1,728 / 850 / 749 |

Two runtime `padEnd` method calls become static suffix concatenation. Raw/gzip output shrinks;
Brotli grows by one/four bytes. This does not establish elapsed-time or retained-heap gains.


## Compiled formatters on composed SSR pages

GEN-A107 extends `tests/fixtures/sveltekit-csr` through the existing production browser gate.
A hydrated page composes a layout and child component with values, functions, direct/named forms,
finite nested references, percent/scientific styles, currency code display, schema-aliased
fractional date/time skeletons, and a base-only formatted message. The selected payload has exactly
thirteen messages: ten functions and three values. Fallback text retains request-locale formatting,
matching both prerender/live SSR and the DOM after hydration completes.

| Selected locale | Raw / gzip / Brotli localization bytes | Initial localization requests |
| --- | ---: | ---: |
| English | 5,597 / 2,194 / 1,976 | 1 |
| French | 5,704 / 2,252 / 2,042 | 1 |

The production Vite 8 payload folds fallback dependencies into that file without importing another
locale payload. Inactive messages, client-control-page text, host `Intl` formatting, and CLDR
pattern lookup are absent. The separate two-message hydrated page still delivers only its two
strings without formatter helpers. CSR-disabled pages continue to render the expanded message
matrix without requesting scripts or localization assets. The CSR-enabled formatter page also
renders both locales without a localization request when scripting is disabled; framework module
preloads are outside these localization-byte counts.

The gate verifies eight prerendered pages and eight concurrent live responses, concurrent request isolation, both locale
payloads, both locales' browser text before/after hydration, and scripting-disabled views against
prerendered and live hosts. Native metadata is identical across cold/warm builds, and the official
Svelte autofixer reports no component issues. CI already invokes this browser gate. These absolute
costs do not establish a before/after speed or heap improvement, or complete the broader framework,
policy, HMR, and platform matrix.


## Supplemental day-period inheritance

GEN-A108 corrects the lookup of supplemental rules for non-default scripts. Applying main-data
parent overrides made `zh-Hant`/`zh-TW` lose the Chinese rule set, despite having Traditional
Chinese day-period labels. `DayPeriods` now selects structural language inheritance separately
from main-locale data, matching the [ICU supplemental-rule lookup](https://github.com/unicode-org/icu/blob/main/icu4c/source/i18n/dayperiodrules.cpp).
Latin Serbian also retains its Serbian rules. Localized calendar symbols retain their own context.

The CLDR suite checks the script/regional aliases, while the shared plan checks the early-night
interval and optional midnight point. Executed generated Traditional Chinese formatters cover
midnight, minute precision, and each night/morning/noon/afternoon/evening boundary. The prior API
probe returned no rules and selected AM/PM instead. The existing composition corpus now also
executes flexible-period samples outside ICU's optional-midnight difference, including inherited
Traditional Chinese rules. All 43 CLDR tests and scoped Clippy pass.

Pinned compiler tables and their hashes retain their bytes. Correct output can require more
period branches than the previous incorrect AM/PM fallback; no size, timing, or heap reduction
is claimed. The resolver runs during compilation; generated code retains only selected scalar
conditions and labels. Rust SDK exhaustive matches must accept the added `DayPeriods` component.

The same-field width corpus also preserves the pinned Traditional Chinese `hm → Bh:mm`
override when asking ICU to adjust widths. An implicit-hour request otherwise silently
replaces `B` with AM/PM. Only `zh-TW/hhmm` changes among the 256 plans: all nine timestamps
remain checked, including optional midnight. The oracle records its explicit skeleton and
retains differing raw ICU output alongside the selected CLDR midnight policy. The shared
maintainer helper can also select a calendar or a complete pinned pattern for later corpora.


## Compiled Buddhist and ROC calendars

GEN-A109 selects a static `calendar` request before date-pattern and symbol compilation.
Gregorian remains the default, including its `gregorian` alias. Buddhist year arithmetic uses
`Gregorian year + 543`, preserving zero and signed years; ROC subtracts 1911 and selects the
positive year within its era. Week-year `Y` retains Gregorian week-year semantics. The shared
`CalendarYearPlan` and request planner feed both native previews and ECMAScript templates.
A single Buddhist era folds into surrounding literals and needs no year getter. ROC eras use
a direct comparison; no runtime calendar selector, catalog, pattern interpreter, or `Intl`
formatter is emitted. Existing Gregorian curated output retains its bytes.

The independent maintainer ICU helper selects the requested proleptic solar calendar and seeds
pinned styles, skeletons, composition widths, and decimal symbols. The 17-locale corpus covers
408 plans and 6,120 expected results, including both ROC eras, signed/zero Buddhist years,
localized and supplementary digits, fractions, and the ECMAScript Date range. Forty-eight
samples retain differing raw ICU output as `icu_expected` alongside the explicitly selected
optional CLDR midnight label. Generated execution checks three host zones, supplied-Date
getter counts, invalid dates, and thrown getter identity. Native previews plus six source paths
supply 9,180 comparisons; six projects execute ordinary, physical, and standalone output.

A complete English three-formatter consumer emits one import-free chunk:

| Vite | Minified / gzip / Brotli bytes |
| --- | ---: |
| 7.3.3 | 1,761 / 913 / 805 |
| 8.0.13 | 1,721 / 884 / 785 |

These are absolute costs for newly supported requests, without a previous supported baseline.
They do not establish elapsed-time or retained-heap improvements.

The permanent production SvelteKit gate also includes both calendar requests, including an
offset input crossing the ROC era boundary. A separate executed mixed `yyyy Y G` regression
checks ICU reference outcomes while retaining one UTC year read. Eight prerendered pages and eight concurrent live
responses render the expected locale text; hydrated pages retain it after a real client action.
The formatter page has exactly fifteen messages (twelve functions and three values), delivered
in one selected-locale file. Its English payload is 5,983 / 2,295 / 2,075 bytes, and French is
6,086 / 2,345 / 2,133 bytes (raw / gzip / Brotli). The separate two-message control retains no
formatter helpers; scripting-disabled pages request no localization assets. No inactive locale
or catalog is loaded. The official Svelte autofixer reports no component issues.

Native `check`/`build`/`generate` integration also rejects an invalid calendar without mutating
previous output. Shared planner/IR suites, existing date previews, generated JS/TS checks, and
scoped Clippy pass. Further calendars, count-dependent non-Gregorian weeks, and zones remain open.


## Plural fraction presence without expansion

GEN-A110 removes a representation that `n` did not need: an expanded fraction string, including
leading zeros for negative exponents, used only by a nonzero-digit regex. A compiled predicate
now checks the existing digit suffix, and short-circuits when the decimal position reaches the
end. Other operands still receive their exact visible/trimmed fraction when needed. If such a
fraction value or trimmed string already exists in the current stage or an earlier guard, the
predicate compares it directly instead of scanning it again.
Lazy category/operand order, CLDR rule conditions, and validation limits remain intact.

A failing pre-change control requires Arabic `n` output to omit fraction construction. The
regression then executes 27 pinned rule sets and eight synthetic `n`/`f`/`t`/`w` combinations
against the separate Rust evaluator. It covers integer/fraction boundaries, visible trailing
zeros, compact shifts, signed input, localized rule combinations, native subnormal/scientific
numbers, category passthrough, coercion count, thrown identity, and length limits. Giant Arabic
integer cases have explicit reference categories beyond the Rust evaluator's u64 bound.
The public Arabic runtime is a curated strict-JavaScript fixture.

Both complete exported classifiers remain single import-free chunks and retain reference results
and error classes through production minification:

| Vite | Before minified / gzip / Brotli | After minified / gzip / Brotli |
| --- | ---: | ---: |
| 7.3.3 | 925 / 540 / 488 | 901 / 533 / 480 |
| 8.0.13 | 908 / 530 / 475 | 884 / 525 / 468 |

Operation spies for `1e-7` and both signs of `Number.MIN_VALUE` observe three expanded-prefix
padding calls before and zero after. This measures the removed operation and complete classifier
bytes; no elapsed-time or retained-heap improvement is claimed.

All 242 ECMAScript emitter tests, scoped Clippy, and the strict generated JavaScript gate pass.


## Framework-owned SvelteKit cookie lifecycle

GEN-A113 supersedes GEN-A111/A112's manual `switchHandler` and persistence-callback API.
Those intermediate changes removed generic HTTP implementation from hook graphs, but imposed
transport wiring on applications and bypassed Kit's pending cookie state. Shared web policy
and a transport-independent switch resolver now compose with the Kit adapter's own
`event.cookies.get/set` and `redirect`. Applications use `createHandle(web)` with optional
`switchRoute` configuration and boolean `persistCookie` opt-out.

Inspection of the installed Kit 2.60.1 runtime confirms that pending cookie changes override
the request header, and Kit appends them during response finalization. The adapter writes
before `resolve`, so route loads observe the selected locale cookie. An authoritative cookie
getter preserves upstream deletions instead of falling back to stale headers. Redirects pass
through Kit's handling of normal and data requests. Canonical localization receives the actual
request origin; a real non-localhost server request reproduced the missing-origin bug.

The production server fixture exercises upstream writes/deletes, unrelated cookies, one locale
cookie per response, HTTP/HTTPS security, configured attributes, canonical/switch/data redirects,
safe return targets, exclusions, opt-out, and concurrent request isolation. Twenty-three scoped
runtime/hook/graph tests, packed strict TypeScript, every documented Kit variant, site typecheck,
production build, exact 27-payload graphs, and all twelve browser/live-SSR checks pass.
The metadata hook still excludes catalog, unselected resolver/SEO/link modules, and generic HTTP
cookie serialization/server sinks. Shared switch-route matching is intentionally retained by
optional runtime route configuration; the old GEN-A111 absence assertion is superseded, not
claimed as passing. Browser optional-capability work remains under WEB-A13. No timing or heap
improvement is claimed.


## Compiled Japanese calendar requests

GEN-A115 exposes the existing pinned Japanese data through the shared request plan. The year
rule distinguishes constant-offset calendars from Japanese era boundaries. Generation resolves
labels at the requested width and the `jpanyear` first-year spelling; non-numeric Japanese year
patterns normalize numeric widths before either backend renders them. This matches the
[ICU 78.3 pattern behavior](https://github.com/unicode-org/icu/blob/release-78.3/icu4c/source/i18n/smpdtfmt.cpp)
for the Han year marker, including matched skeletons rather than only named date styles.

A balanced tree of scalar date comparisons is compiled once per selected locale runtime. Calls
reuse one year/month/day snapshot, and name tables retain only requested widths. An offset
vector exists only when year output needs it. Time-only requests contain no era classifier,
offsets, names, or date-field reads. Generated code contains neither raw pattern/calendar
records nor an era-table interpreter; it does not call host `Intl`. Accepted SDK bindings cannot
shadow the new helper/constant, and the existing generated code/declaration/map goldens retain
their bytes. The new checked standalone fixture is a separate curated expectation.

The independent ICU 78.3 corpus checks 99 requests in eleven locales and 3,669 outcomes: the
day before/on/after every one of the 237 pinned era starts in English/Japanese, all widths of
named date styles, matched year skeletons, time-only requests, signed/zero/pre-first-era years,
and the Date range extremes. Generated number/Date inputs execute in three host zones;
getter counts, caller exceptions, and invalid dates remain checked. Native previews and six
source paths add 15,057 comparisons. Seven locale projects execute positional/named aliases,
local functions, callable forms, and ordinary/physical/standalone modules. Strict checked JS/TS,
all 87 common-plan, 59 IR, 244 emitter, and 127 CLI tests, and scoped strict Clippy pass.

The production fixture adds one Japanese message called on both sides of the Heisei/Reiwa
boundary, including an input offset crossing midnight. Eight prerenders, eight concurrent live
responses, English/French hydration, and no-JavaScript views retain one selected 16-message
formatter payload. The unrelated two-message page contains no date machinery and disabled-CSR
pages request no scripts. Measured complete formatter payloads are 15,208/6,667/5,180 bytes in
English and 15,311/6,716/5,269 in French (raw/gzip/Brotli). The new arbitrary-Date functionality
requires historical eras; these are feature costs, not claimed size savings. Further calendar,
zone, count-dependent week, representation-cost, and exact-delivery criteria remain open.

## Compiled cash currency usage

GEN-A117 adds static `usage = "cash"` through the existing shared currency plan. Compilation
chooses pinned `cashDigits`/`cashRounding`, including their inherited defaults, before rendering
the specialized number formatter. Standard usage remains the default. Requests whose selected
fraction precision and rounding match standard currency behavior share an implementation.
Generated code contains no usage switch, cash metadata, CLDR pattern parser, or host Intl call.
No JavaScript formatter template is duplicated for this feature.

The [pinned supplemental currency rules](https://www.unicode.org/reports/tr35/tr35-78/tr35-numbers.html#Supplemental_Currency_Data)
define both fraction bounds through digits/cashDigits. The independent ICU 78.3 oracle retains
its own currency rounding and applies those bounds. In particular, ICU's default DKK cash
precision emits one digit for its 0.5 increment; pinned cashDigits inherits two. The oracle uses
ICU `Precision::increment(...).withMinFraction(...)` and records every differing unconfigured
ICU result as `icu_expected`, rather than replacing evidence silently. There are 168 such
samples, all DKK cash; every other raw ICU result agrees.

The corpus covers 128 plans, eight locales, nine currencies, and 1,792 exact outcomes: standard
and cash, symbol/code display, accounting, negative zero, half-up ties, cash increments, zero
fraction currencies, supplementary/bidi digits, unknown codes, and large exact values. Generated
execution also verifies representable numbers, integer BigInts, single coercion, caller error
identity, invalid input, and non-finite values. Native/source checks add 2,380 comparisons;
ordinary/physical/standalone projects exercise aliases, calls, forms, and default sharing.
All 88 common-plan, 60 IR, 246 emitter, seven scoped CLI currency tests, and strict checked JS/TS
pass. Existing curated generated expectations retain their bytes.

The production Kit fixture checks prerender/live SSR, hydration, and no-JavaScript output.
It retains one selected 17-message/14-function formatter payload per locale; the unrelated
page's two-message payload omits DKK and all numeric/date machinery. Disabled-CSR pages request
no scripts. Formatter payload sizes are 15,723/6,758/5,267 bytes in English and
15,824/6,803/5,298 in French (raw/gzip/Brotli). These are feature costs, not size savings.
Other currency displays, numeric/calendar options, and broader exact-delivery/cost criteria
remain open.

## Equivalent currency request identities

GEN-A118 reproduces three identical USD formatters from accepted `USD`, `usd`, and `uSd`
requests with explicit standard usage/accounting defaults. The shared request collector now
canonicalizes ASCII code case before currency-usage folding, and removes a single false
accounting option. It preserves duplicate options for validation. True accounting, ISO-code
display, and materially different cash rules retain distinct identities.

The regression fails with three exported currency formatters before the change and passes with
one afterward. Its English runtime shrinks from 5,120 to 3,609 raw bytes. French execution also
passes, but no French before-size, compression, timing, or page-delivery saving is claimed.
All three module shapes execute positional/named calls, independently coerce all three inputs,
and retain invalid-input/caller error behavior with host Intl disabled. Common request
collection checks preserve every distinct option; the existing currency corpora check results.

## TypeScript watch configuration revisions

GEN-A119 addresses the macOS TypeScript failure in hosted run 46168014015. The original
recovery test also reproduces the failure locally: the solution parser can read the new
output directory while its incremental status skips application emission. Native output alone
moving to the new directory does not satisfy the test.

The compiler now polls project configs and generated declarations, while unrelated application
inputs retain their selected watch strategy. A content fingerprint includes extended configs;
changed content triggers one forced solution build through public TypeScript APIs. Completion
queries wait until owned compiler timers drain. Message-only changes retain incremental
behavior and do not rewrite application output. Hashing/polling belongs only to the build tool.

The unchanged full ordinary/solution recovery case passes, including native failures, namespace
addition/removal, and extended-config output relocation. A separate case suppresses filesystem
events and executes both relocated outputs. Referenced application/library watch keeps prior
runtime through TypeScript errors and recovers after correction. Five path/watcher tests verify
poll selection, unchanged caller options, resource disposal, and missed native events.
[Hosted run 46176048017](https://github.com/antepodeum/Linguini/actions/runs/46176048017)
on `c394b30` now confirms native compiler integration on macOS, Windows, and Linux (TS 5.8/6).
Its separate Rust/coverage failures stop at a stale namespace argument-helper snapshot; `1770291`
refreshes that expectation, and the original integration passes locally. The run is not green;
complete final-source gates remain required. No application byte or timing improvement is claimed.

## Direct ordinary-message argument records

GEN-A121 removes rest-array and named result-array construction from ordinary message functions,
including physical leaves. A shared helper validates named keys and returns the original record;
per-parameter reads remain in schema order before message evaluation, including unused inputs.
Nested arrow messages retain their array adapter and non-constructor behavior. The public
`normalizeMessageArgs` array API remains intact and shares the same validation implementation.
Its non-singleton path still returns the original input without reading its elements.

All 248 emitter and 129 CLI tests pass, along with strict checked JS/application TS and scoped
Clippy. The executed observation probe covers ordinary/physical/standalone functions, named and
positional inputs, null-prototype/frozen objects, reserved/private source names, getter/Proxy
order, thrown identity, unknown strings/symbols, eager unused reads, and zero function arity.
Valid direct calls execute with `Array.prototype.map` disabled. This verifies removal of those
construction operations; it is not a measurement of allocated heap bytes or a claim of zero
allocation. Required own-key snapshots remain.

The complete self-contained consumer programs compare revision `33c79a4` with the new fixtures.
Each has one chunk and no imports, executes both call forms, and checks valid calls without
result mapping. The audit uses the normal client minifier configuration rather than library
mode. Sizes are raw/gzip/Brotli bytes:

| Host | Consumer | Before | After |
| --- | --- | --- | --- |
| Vite 7.3.3 | Currency | 3020/1235/1126 | 3068/1251/1141 |
| Vite 7.3.3 | Callable forms | 1887/902/801 | 1911/909/808 |
| Vite 8.0.13 | Currency | 2917/1178/1068 | 2967/1191/1081 |
| Vite 8.0.13 | Callable forms | 1848/878/779 | 1874/884/785 |

Fresh worker VMs isolate timing from operation probes and prior JIT feedback. Each warms 50,000
calls and measures seven batches; the table reports median milliseconds. The Linux run pins the
process to one logical CPU. Currency batches have 12,000 calls; callable batches have 50,000.
Mixed batches alternate positional/named input. These are Node 24.13.1 local observations:

| Host / consumer | Positional before → after | Named before → after | Mixed before → after |
| --- | --- | --- | --- |
| Vite 7 / currency | 22.16 → 21.84 | 27.49 → 25.77 | 24.83 → 24.19 |
| Vite 7 / callable | 19.38 → 18.60 | 39.23 → 33.66 | 28.39 → 25.92 |
| Vite 8 / currency | 22.14 → 22.03 | 28.14 → 26.48 | 24.82 → 25.30 |
| Vite 8 / callable | 21.12 → 19.48 | 38.84 → 34.92 | 28.60 → 27.21 |

Unpinned/in-process measurements varied substantially. Even pinned sample ranges overlap;
no general platform speed guarantee is inferred. The measured named workloads and removed
array constructions support retaining the small byte increase. Reproduce with
`taskset -c 0 node tests/support/message-argument-costs.mjs 33c79a4` on an available Linux CPU;
other hosts can run the same command without `taskset`. The script requires both installed Vite
projects and baseline Git history, and writes only ignored build output under `target/`.

The real Kit fixture retains its exact 17-message/14-function formatter payload, prerender/live
SSR, English/French hydration, and no-script disabled-CSR behavior. Payload costs become
16,350/6,784/5,264 bytes in English and 16,451/6,828/5,367 in French (raw/gzip/Brotli), versus
15,723/6,758/5,267 and 15,824/6,803/5,298 before this change. The separate two-message page still
omits numeric/date machinery. No request-count improvement is claimed. Broader helper demand,
normalization reuse, representations, and exact delivery remain open.

## Promise callback namespace demand

GEN-A124 reproduces a lazy action using `import(...).then(module => module.render())` that
retained `one`, `two`, and `unused` message records. Static member-use analysis now selects only
`one`. The complete closure remains one import-free locale asset; both the payload and native
application callback execute. Destructured, computed-literal, multi-export, closure, ordinary
function, and property-name controls use the same build contract on Vite 7 and 8. Namespace
escapes, dynamic keys, eval, and `then` exports retain their source namespace, avoiding false
pruning from already narrowed analysis facades. Function-own `arguments` is diagnosed because
the Vite 8 application build lost needed exports in that form.

Only the dependency-analysis copy unwraps proven Vite preload imports. Nested loader effects
remain; unrelated functions, shadowed aliases, and unknown dependency/origin expressions are
preserved. With preload enabled and disabled, planned and reference application chunks are
byte-identical. This change adds no application wrapper or message request. It removes two
observed records in the reproduced action; no general timing or heap reduction is claimed.

Verification passes all 16 Vite core tests, the shared installed Vite 8 demand/consumer contract,
the production site build/graph, and twelve browser/live-SSR checks. Existing formatter-page
payload measurements remain 16,350/16,451 raw bytes for English/French; their compression
receipts remain unchanged. No broader page-delivery completion is implied.

## Bounded plural integer comparisons

GEN-A125 removes `BigInt(integer)` when every selected `n`/`i` relation has no modulus and
all endpoints are at most `Number.MAX_SAFE_INTEGER`. The shared planner reports the bound;
ECMAScript retains the original validated integer/fraction split and converts only the integer.
Values above the bound, including conversion overflow to infinity, remain above every endpoint.
Visible/nonzero fraction checks remain separate. Larger comparison endpoints, integer moduli,
and fraction operands retain their existing precision requirements.

Six pinned rule families execute with `BigInt` construction disabled, including 8,192-digit
strings/bigints, leading zeros, compact shifts, malformed/oversized inputs, and coercion/error
identity. Twelve synthetic rules compare both signs against the native CLDR evaluator within
its input domain; explicit wide-input controls cover the larger generated domain. Safe-limit
fractional boundaries, 64-bit endpoints, and non-decimal modulo fallbacks remain exact.

`taskset -c 0 node tests/support/message-argument-costs.mjs 7f22f2a` builds and executes the
complete callable and unchanged currency consumers on Node 24.13.1. Each retains one chunk and
no imports. Callable raw/gzip/Brotli sizes change as follows:

| Host | Before | After |
| --- | --- | --- |
| Vite 7.3.3 | 1,911 / 909 / 808 | 1,910 / 904 / 804 |
| Vite 8.0.13 | 1,874 / 884 / 785 | 1,873 / 879 / 780 |

Currency program sizes and bytes remain unchanged. Its timing control varied substantially
in this run, including a named-call median of 40.46 versus 59.23 ms for identical Vite 8 code.
These measurements do not establish latency changes. The verified result is removal of the
unnecessary integer construction, exact outputs, and the recorded complete-program sizes;
no retained-heap or general performance claim is made.

The minified complete Vite 7/8 callable programs execute both a positional small integer and
a named 8,192-digit bigint with identical results. Constructor probes record two `BigInt`
calls before and zero after. Fresh production build/graph and all twelve browser/live-SSR
checks pass. English formatter-page raw/gzip/Brotli sizes change from
16,350 / 6,784 / 5,264 to 16,349 / 6,783 / 5,272: Brotli grows eight bytes despite the raw
reduction. French formatter-page sizes remain 16,451 / 6,828 / 5,367. The optimization is
retained for the eliminated construction; compressed-size improvement is not universal.

Verification also passes all 90 common-planner and 252 emitter tests, the CLI unit/integration
suites, strict JS/TS, scoped Clippy, formatting, and artifact ownership checks. The namespace
integration's stale shared-argument expectations were refreshed in `1770291`; its original
assertions then pass without snapshot-update mode. Four plural runtime expectations change
only their integer conversion and proven comparison literals.

## Bounded plural fraction comparisons

GEN-A126 shares the same finite-bound proof across the integer part and the two fraction
integers. `n`/`i` share storage; `f` and `t` retain independent bounds. The target chooses each
representation from all surviving rules, so a bounded early comparison cannot narrow a later
modulo or wide endpoint. Numeric fractions use `Number("") === 0` without a redundant fallback.
Reusing an already computed fraction for `n`'s nonzero check compares against the selected
representation's zero.

Danish and Lithuanian execute without `BigInt` construction, including compact shifts, visible
zeros, subnormal native values, 8,192-digit input limits, and coercion/error identity. Synthetic
predicates verify mixed number/bigint operands, safe-limit neighbors and trailing zeros, wide
integer/fraction endpoints, modulo fallbacks, and upper-bound nonzero reuse. Latvian,
Macedonian, Serbian, and Icelandic retain their required modulo precision. Three curated
classifiers pass strict JS/TS; parsed source also executes ordinary, physical, and standalone
message closures. All 91 common-planner and 254 emitter tests, the native CLI namespace
integration, scoped Clippy, formatting, and artifact guards pass. Existing snapshots are
unchanged; the three classifiers are additional test expectations.

The previous compiler binary was preserved before rebuilding. Both binaries build identical
Danish/Lithuanian source projects containing `root = {Plural(value)}`; the audit verifies the
old fraction constructors in the before output and their absence afterward. Reproduce with:

`node tests/support/plural-fraction-costs.mjs BEFORE_BINARY AFTER_BINARY`.

Each complete Vite consumer contains one chunk and no static/dynamic imports. Positional and
named calls with small/8,192-digit fractions retain their results. Four observed constructor
calls become zero. On Node 24.13.1, raw/gzip/Brotli sizes are:

| Host / locale | Before | After |
| --- | --- | --- |
| Vite 7.3.3 / da | 1,356 / 793 / 700 | 1,350 / 782 / 692 |
| Vite 7.3.3 / lt | 1,465 / 833 / 740 | 1,459 / 825 / 733 |
| Vite 8.0.13 / da | 1,324 / 758 / 671 | 1,318 / 748 / 665 |
| Vite 8.0.13 / lt | 1,433 / 808 / 722 | 1,427 / 799 / 714 |

These are complete compiled programs from the actual before/after generators, without an
application wrapper added for the optimization. No timing or retained-heap reduction is claimed;
modulo-only fraction projections and broader page delivery retain their separate acceptance.

## Source-selectable engineering notation

GEN-A127 exposes the existing engineering arithmetic through static source annotations. The
shared planner derives exponent groups of three from pinned scientific data before generation.
There is no new runtime template, style switch, or pattern interpreter. Locale affixes, digit
strings, exponent symbols, and precision remain selected constants; Lao/Sinhala receive a minimal
exponent where their scientific patterns omit it. Existing percent/scientific fixtures remain
byte-identical, and decimal-only projects retain their existing helper demand.

`tests/support/number-engineering.py` reproduces 510 independent ICU 78.3 outcomes across
seventeen locales using the pinned scientific patterns and explicit engineering skeletons.
Generated execution matches those results; native previews additionally execute 3,060 engineering
source paths and 1,020 default-decimal controls. Mixed ordinary, physical, and standalone modules
verify selected helper sharing, named/positional calls, coercion, errors, and identifier collisions.
All 92 common-planner, 254 emitter, 60 IR, and 129 CLI unit tests plus CLI integrations pass,
alongside strict JS/TS, scoped strict Clippy, formatting, and artifact guards.

The SvelteKit SSR fixture deliberately adds one used engineering message to its formatter page.
It now contains exactly eighteen messages, including fifteen functions, in one selected-locale
file. The focused browser/SSR check passes: CSR-disabled pages execute all formatter forms
without client JavaScript, while the separately hydrated child still ships only its two messages.
Formatter-page raw/gzip/Brotli bytes change as follows on Node 24.13.1:

| Locale | Before engineering message | With engineering message |
| --- | --- | --- |
| English | 16,349 / 6,783 / 5,272 | 17,055 / 6,864 / 5,342 |
| French | 16,451 / 6,828 / 5,367 | 17,157 / 6,911 / 5,377 |

This is the cost of an additional requested operation and message, not an optimization
comparison. No latency, heap, or general size-reduction claim is made. Broader number styles,
precision options, and exact page/helper delivery remain separate requirements.

## Decimal-modulo plural fraction suffixes

GEN-A128 extends the shared decimal-suffix proof independently to `f` and `t`. A full-value
relation or non-power-of-ten modulus prevents that operand's projection. Fraction suffixes of
at most fifteen digits use exact number arithmetic; wider suffixes retain bounded `BigInt`.
The selected largest modulus is redundant and omitted. Visible fraction suffixes come directly
from the validated input digits, without expanding leading fractional zeros. Whole-fraction
nonzero checks and visible/significant digit counts remain separate from the projection.

Latvian, Macedonian, and Serbian retain native reference outcomes without fraction constructors
or expanded fraction strings. Twenty synthetic predicates cover mixed full/modulo requirements,
count/nonzero observations, compact shifts, 15/16/19-digit precision, and both signs. Constructor
probes on 8,192-digit inputs verify that wide projected operands receive at most their selected
suffix width. Icelandic's mixed whole-value demand remained an arbitrary-precision control at
this revision; GEN-A129 below addresses its zero-only test.
Four new curated classifiers pass strict JS/TS; 36 parsed ordinary/physical/standalone source
cases retain coercion, error, category, and demand semantics. All 93 common, 255 emitter, and
129 CLI unit tests plus integrations and scoped strict Clippy pass. Existing snapshots remain
unchanged.

The actual previous compiler was preserved before rebuilding. Reproduce complete consumer
comparisons with `node tests/support/plural-fraction-costs.mjs BEFORE_BINARY AFTER_BINARY lv mk sr`.
Every resulting consumer has one chunk and no imports, retains positional/named results for
small and maximum-length fractions, and removes four observed `BigInt` calls. On Node 24.13.1:

| Host / locale | Before raw / gzip / Brotli | After raw / gzip / Brotli |
| --- | --- | --- |
| Vite 7.3.3 / lv | 1,494 / 863 / 769 | 1,491 / 836 / 747 |
| Vite 7.3.3 / mk | 1,387 / 813 / 723 | 1,352 / 777 / 690 |
| Vite 7.3.3 / sr | 1,455 / 861 / 763 | 1,416 / 813 / 720 |
| Vite 8.0.13 / lv | 1,462 / 836 / 749 | 1,459 / 811 / 723 |
| Vite 8.0.13 / mk | 1,357 / 785 / 698 | 1,322 / 751 / 665 |
| Vite 8.0.13 / sr | 1,425 / 834 / 738 | 1,386 / 787 / 699 |

These are executed before/after generated programs, without an optimization-specific wrapper.
No timing or retained-heap improvement is claimed. Whole-value-plus-modulo projection and
broader exact page/helper delivery remain separate requirements.

## Mixed zero tests and decimal fraction suffixes

GEN-A129 separates whole-fraction zero tests before projecting decimal moduli. A fraction
integer (`f` or `t`) is zero exactly when its significant fraction length (`w`) is zero. The
shared decision planner uses that identity only when all other demands on the same operand
are decimal moduli. Other whole-value comparisons, non-decimal moduli, and zero-only
classifiers remain unchanged. This preserves the full zero distinction when the suffix is
zero but the whole fraction is nonzero.

Icelandic now uses an exact two-digit trimmed fraction suffix without `BigInt`. Common tests
cover all six relation operators and conservative controls; generated execution adds fourteen
mixed predicates with native reference outcomes across both signs. The existing category-demand
matrix includes Icelandic, and 36 composed source cases verify ordinary, physical, and standalone
modules. Maximum-length inputs, coercion/error observations, strict JS/TS, all 94 common and
255 emitter tests, and scoped strict Clippy pass. Previous classifier snapshots stay unchanged;
the new curated Icelandic expectation is additional.

Preserved-before/current CLI programs reproduce through
`node tests/support/plural-fraction-costs.mjs BEFORE_BINARY AFTER_BINARY is`. Both Vite consumers
contain one chunk and no imports; positional/named calls retain their small/maximum-length
results and remove four observed constructors. On Node 24.13.1:

| Host | Before raw / gzip / Brotli | After raw / gzip / Brotli |
| --- | --- | --- |
| Vite 7.3.3 | 1,390 / 820 / 727 | 1,393 / 812 / 717 |
| Vite 8.0.13 | 1,360 / 791 / 704 | 1,363 / 782 / 695 |

Raw output grows three bytes because the full zero fact remains distinct from the suffix.
Compressed output shrinks, and unnecessary arbitrary-precision construction is removed.
No timing or retained-heap improvement is claimed; broader mixed-value and delivery work
remains separate.

## Source-selectable narrow currency symbols

GEN-A130 selects `display = "narrowSymbol"` during compilation. The pinned CLDR artifact keeps
only differences from standard symbols and shares identical override tables across locales.
The locale-aware native lookup falls back to the standard symbol; the common currency planner
then resolves complete letter-boundary patterns, accounting, cash precision, and rounding.
Existing arithmetic templates emit the selected literals without a display switch or symbol
table. Existing default-runtime snapshots remain unchanged.

The compiler's checked Rust data artifact grows by 348,860 bytes; this is not application
JavaScript. Its unchanged input-tree hash, updated profile and identity expectations, and
offline byte-for-byte regeneration check verify the new table. The maintainer also rejects
malformed present standard/narrow symbol records rather than silently substituting them.

`tests/support/currency-usage.py --display narrowSymbol --output OUTPUT` reproduces 896 ICU
78.3 outcomes across 64 plans and eight locales. It uses ICU's native narrow unit width, exact
decimals, pinned patterns/fraction bounds, standard/cash usage, accounting, and full digit
strings. The original 1,792-outcome standard/code corpus still reproduces byte for byte.
Generated execution and native previews match the new corpus; aliases, explicit annotations,
function calls, inline bindings, callable forms, and captured defaults add 336 native/generated
source comparisons. Ordinary, physical, and standalone modules preserve named/positional calls,
signed zero, bigint input, coercion, and errors. The new curated formatter passes strict JS/TS.
All 39 maintainer, 43 CLDR, 60 IR, 94 common-planner, 255 emitter, and 129 CLI unit tests plus
CLI integrations pass, as do scoped strict Clippy, documentation registration, formatting, and
artifact ownership checks.

The production SvelteKit fixture adds one used narrow-CAD message. Its selected-locale file now
contains exactly nineteen messages, including sixteen functions. Live SSR and browser checks
pass, retaining zero localization/client requests on CSR-disabled pages and only two messages
in the separately hydrated child. On Node 24.13.1, formatter-page raw/gzip/Brotli bytes are:

| Locale | Before narrow message | With narrow message |
| --- | --- | --- |
| English | 17,055 / 6,864 / 5,342 | 17,415 / 6,894 / 5,375 |
| French | 17,157 / 6,911 / 5,377 | 17,525 / 6,939 / 5,410 |

This records the cost of an additional requested formatter/message, without an additional
locale-file request. No latency, retained-heap, or size-reduction claim is made. Wider raw
currency pattern slots, other styles, and exact helper/page delivery remain separate criteria.

## Sharing complete numeric formatter plans

GEN-A131 compares complete backend-independent `NumberFormatPlan` values before target
projection. Equal plans share one emitted body per locale. Runtime modules use native ESM
export aliases, avoiding unnecessary local bindings; standalone callers retain a local alias.
The comparison includes affixes, grouping, digits, precision, scale, rounding, padding, and
scientific layout. Date formatting remains outside this numeric comparison. Each source
application still performs its own conversion; formatted results are not cached.

English standard USD and narrow CAD share their implementation. French USD retains `$US`,
while narrow CAD uses `$`; they remain separate. CAD cash rounding, accounting negatives,
ISO-code display, and decimal formatting retain their distinct behavior. Both request orders
execute exact outputs, negative zero, coercion hints/counts, errors, and nonfinite fallback.
Ordinary, physical, and standalone source modules preserve independent conversions too.
Strict JS/TS checks the additional ESM alias and positive/negative helper call types. All
256 emitter and 129 CLI unit tests plus integrations, scoped strict Clippy, formatting,
artifact checks, and focused browser/SSR checks pass. The only changed curated runtime adds
the deliberately requested second export as an alias; its existing formatter body is unchanged.

Reproduce actual preserved-before/current CLI comparisons with
`node tests/support/formatter-plan-costs.mjs BEFORE_BINARY AFTER_BINARY`. Every complete
consumer has one chunk and no imports. Three English formatter bodies become two; all three
French bodies remain distinct. Positional/named calls preserve their results, six input
conversions, one named getter read, exact large values, signed zero, and exceptions. French
programs remain byte-identical. On Node 24.13.1:

| Host / locale | Before raw / gzip / Brotli | After raw / gzip / Brotli |
| --- | --- | --- |
| Vite 7.3.3 / en | 2,697 / 1,119 / 1,024 | 2,429 / 1,113 / 1,016 |
| Vite 7.3.3 / fr | 2,717 / 1,141 / 1,056 | 2,717 / 1,141 / 1,056 |
| Vite 8.0.13 / en | 2,593 / 1,082 / 982 | 2,347 / 1,079 / 977 |
| Vite 8.0.13 / fr | 2,619 / 1,100 / 1,009 | 2,619 / 1,100 / 1,009 |

The SSR fixture now deliberately requests standard USD alongside narrow CAD. Both compiler
versions build this same twenty-message/seventeen-function fixture, covering the shared plan
in English and its distinct French counterpart. The test accepts an optional absolute or
invocation-relative `LINGUINI_TEST_COMPILER` path for this comparison. Selected-locale files
remain self-contained; CSR-disabled pages issue no client/localization requests and the
separately hydrated child still contains only its two messages. Formatter-page costs are:

| Locale | Before raw / gzip / Brotli | After raw / gzip / Brotli |
| --- | --- | --- |
| English | 17,775 / 6,916 / 5,358 | 17,527 / 6,909 / 5,398 |
| French | 17,895 / 6,964 / 5,469 | 17,895 / 6,964 / 5,469 |

The larger English payload grows forty Brotli bytes despite removing a body and shrinking
raw/gzip output. Sharing is retained for the eliminated duplicate implementation and helper
identity; compressed-size improvement is not universal. No latency or retained-heap saving is
claimed. Whole-page compression choices and broader helper/delivery requirements remain open.

## Source-selected ISO week rules

GEN-A132 resolves `calendar = "iso8601"` during compilation. Gregorian patterns, symbols,
calendar-year arithmetic, and existing formatter templates are reused. Selected week rules
use four-day first weeks and Monday unless a valid `fw`/`rg` preference overrides the first
weekday. Existing default/Gregorian locale-extension behavior is preserved. This follows the
[pinned CLDR week-preference precedence](https://www.unicode.org/reports/tr35/tr35-78/tr35-dates.html#Week_Data).
The shared `DatePatternPlan.week` stores rules only for `Y`/`w`/`W`; native previews and target
projection consume that decision. Literal-choice merging rejects different week policies.

Mixed requests share equal week-year helpers and symbol vectors. Distinct policies emit
separate scalar arithmetic with readable helper names, without a calendar switch or pattern
interpreter. Year/month-week wording retains the existing build-time integer-plural lowering.
Requests without week fields emit no week-year helper. Existing application runtime,
declaration, and map snapshots remain unchanged; new curated snapshots cover the new contract.

`tests/support/date-calendars.py --calendars iso8601 --locales en ru fr gd zh ar-EG ff-Adlm ja ccp gd-u-rg-uszzzz en-US-u-fw-sun en-AU-u-rg-afzzzz en-u-ca-buddhist --output tests/fixtures/codegen/date-iso.json`
reproduces 169 plans / 7,943 outcomes with ICU 78.3. The corpus includes Gregorian controls,
week boundaries, BCE/year zero, both TimeClip endpoints, localized/supplementary digits, and
`fw`/`rg` precedence. ICU supplies calendar arithmetic and formatting; host ICU plural selection
chooses the pinned count-dependent wording. The ISO symbol table omits month/era names in
ICU, so the oracle explicitly supplies Gregorian display symbols after adopting the ISO
calendar. Differing unmodified ICU output is retained as `icu_expected`. Optional midnight
policy retains the same disclosure. The default Buddhist/ROC generator output remains
byte-identical. All 7,943 generated outcomes execute in three host time zones. Five selected
ISO skeletons plus Gregorian controls supply 21,996 comparisons through six native/source
paths; mixed ordinary/physical/standalone modules preserve getter counts, error identity,
invalid-input rejection, and SDK source-function collisions.

`node tests/support/date-calendar-costs.mjs target/debug/linguini` builds actual native output
and executes eight complete Vite consumers, each with one import-free chunk. Values below are
absolute raw / gzip / Brotli bytes, not a before/after optimization claim:

| Locale | Vite 7.3.3 | Vite 8.0.13 | Week-year helper bodies |
| --- | --- | --- | --- |
| en | 1,881 / 958 / 845 | 1,827 / 945 / 828 | 0 |
| gd | 2,184 / 1,118 / 1,018 | 2,134 / 1,094 / 996 | 1 |
| gd-u-rg-uszzzz | 2,275 / 1,133 / 1,021 | 2,223 / 1,104 / 994 | 2 |
| en-US-u-fw-sun | 1,881 / 958 / 845 | 1,827 / 945 / 828 | 0 |

Each bundle executes positional/named calls over its ICU samples, preserves three year reads
per composed message, and propagates caller getter failures. The SSR fixture adds one used
ISO `yw` message. Its single selected-locale payload grows from twenty messages / seventeen
functions to twenty-one / eighteen. English changes from 17,527 / 6,909 / 5,398 to
17,995 / 7,057 / 5,472 bytes; French changes from 17,895 / 6,964 / 5,469 to
18,366 / 7,117 / 5,540. This is new requested functionality, not a payload reduction. SSR,
CSR-disabled pages, child hydration, checked JS/TS, all scoped Rust tests, and getter/error
checks pass. No heap or latency improvement is claimed. Wider calendar/zone/matching and
page-delivery criteria remain open.

The additive CLDR lookup and required public `DatePatternPlan.week` field are documented in
migration notes. Direct Rust struct literals require migration; constructors resolve the new
field from validated data.

Strict Clippy passes for CLDR, IR, the shared planner, ECMAScript, and CLI with all targets and
features. Checked date consumers pass on TypeScript 5.9.3 and 6.0.3. A forced patch comparison
against `90d5c10` passes all 223 CLDR checks and identifies exactly the documented
`DatePatternPlan.week` struct-literal break in the planner; its other 222 checks pass. The
comparison intentionally fails patch compatibility for that prerelease source change.

## Equal complete date implementations

GEN-A133 extends resolved-plan sharing to ordinary date patterns and finite year/month-week
plans. Shared planner types still own CLDR resolution; the target caches their complete values
before projecting syntax or allocating target tables. The existing number/date alias renderer
uses canonical ESM exports or local constants. Different selected week policies remain distinct.
No input values or rendered results are cached, and public message wrappers retain identity.
Internal helper identity and `name` can reflect a canonical implementation.

The regression test fails on the previous compiler's duplicate English bodies, then executes
both request orders and export modes across six equal/distinct date/week cases. Each call still
reads the supplied Date independently and preserves getter exceptions and invalid-date errors.
Ordinary/physical/standalone source execution and strict checked JavaScript on TypeScript 5.9.3
and 6.0.3 pass. The English ISO standalone golden replaces one duplicate function with a local
alias; a checked ESM golden verifies the exported alias. Other existing goldens are unchanged.
All 260 emitter and 130 CLI unit tests plus CLI integrations pass, as does scoped strict Clippy.

`tests/support/date-calendar-costs.mjs` executes the same complete consumers against the
`61742de` compiler and the updated compiler. Values below are raw / gzip / Brotli bytes.
Each consumer retains one import-free chunk, all ICU reference results, three caller year
reads, and thrown getter identity:

| Locale | Vite | Before | Shared plans |
| --- | --- | --- | --- |
| en / en-US-u-fw-sun | 7.3.3 | 1,881 / 958 / 845 | 1,775 / 947 / 835 |
| en / en-US-u-fw-sun | 8.0.13 | 1,827 / 945 / 828 | 1,727 / 936 / 824 |
| gd | 7.3.3 | 2,184 / 1,118 / 1,018 | 2,081 / 1,109 / 1,015 |
| gd | 8.0.13 | 2,134 / 1,094 / 996 | 2,033 / 1,087 / 988 |
| gd-u-rg-uszzzz | 7.3.3 | 2,275 / 1,133 / 1,021 | 2,275 / 1,133 / 1,021 |
| gd-u-rg-uszzzz | 8.0.13 | 2,223 / 1,104 / 994 | 2,223 / 1,104 / 994 |

Equal-plan consumers emit two date bodies instead of three. The distinct-policy control keeps
three and retains the same measured sizes. The unchanged twenty-one-message / eighteen-function
SSR fixture still measures 17,995 / 7,057 / 5,472 bytes in English and 18,366 / 7,117 / 5,540 in
French; focused SSR, CSR-disabled pages, and child hydration pass. These results establish
removed duplicate code and measured transfer changes, without a heap or timing claim. Plans
with different unused metadata are deliberately outside this complete-equality change; broader
specialization, platform-operation pruning, and exact page-demand acceptance remain open.

## Native declaration provenance

GEN-A134 moves locale namespace/barrel and project-entry declarations out of raw-data artifact
classification and through the structured module/map renderer. Thin Svelte declaration
companions use the same map-ownership path as their JavaScript bindings. Source-only SDK output
still omits map companions; mapped native output now owns adjacent `.d.ts.map` files and trailers.
Metadata-only entry/facade maps contain no fabricated source identities.

Locale signatures, nested members/groups, and public enum/type-alias bindings retain qualified
schema origins. Namespace aliases also retain their definition documentation. One indexed origin
map serves each declaration body, counting only appended text; property-key policy is independent
of whether provenance exists. This preserves existing public keys while enabling mapped locale
types. Decoded V3 checks verify generated/source positions, nested prefixes, documentation, and
unchanged source-only declaration bodies where documentation already existed. Native warm-build
snapshots now include declaration map companions, alongside exact emitted code.

The fresh TypeScript consumer generates actual native output under both NodeNext and Bundler
resolution, with strict mode and `allowJs: false`. It checks positional/named calls, aliases,
namespaces, local/inline functions, forms/plurals, engineering/date formatting, finite locales,
and sparse fallback. Negative calls must remain errors. Both delivered JavaScript and declaration
maps retain real, relative schema/locale paths after output rebasing, and no TypeScript runtime
implementation is emitted. All seventeen TypeScript package tests pass, including packed and
watch/declaration-only delivery; the expanded consumer also passes its final focused rerun.

All 262 emitter tests, the Svelte/Vite generator tests, CLI unit/integration coverage, scoped
strict Clippy, strict complete-project JS/declaration gates, and the packed framework consumer
pass. The site regenerates with the native compiler and `svelte-check` reports zero errors and
warnings. Live SSR, CSR-disabled pages, and child hydration pass. Existing JavaScript goldens
remain unchanged; declaration goldens add only their map trailers, while new map goldens record
ownership/provenance. The unchanged twenty-one-message / eighteen-function SSR payload retains
17,995 / 7,057 / 5,472 raw/gzip/Brotli bytes in English and 18,366 / 7,117 / 5,540 in French.
No runtime byte, heap, or latency reduction is claimed. Remaining project-entry signature sharing
and broader architecture/delivery acceptance are not closed by this provenance fix.

## Shared project entry signatures

GEN-A135 completes the project-entry signature audit. Provider/configuration options, function
parameters/results, locale predicates, directions, loaders, and legacy locale-input aliases now
come from one canonical template description used by JSDoc and declarations. Message-call and
schema-helper signatures retain their existing shared models. Thin framework bindings reference
the maintained runtime package types rather than duplicating their implementation contracts.

The audit found a real discrepancy: project-entry JSDoc inferred its catalog from the base
locale implementation, admitting assignments that the schema-owned readonly declaration rejected.
Both surfaces now use the schema contract. The fresh native consumer first verifies declarations
with `allowJs: false`, executes all message/provider/configuration forms, and then regenerates
without declarations and checks the same application against JSDoc. Under both NodeNext and
Bundler, positive calls pass and invalid calls, non-finite locale callbacks, and catalog mutations
remain errors. Before the fix, the three readonly assertions failed as unused error directives.

All 262 emitter tests pass without snapshot updates in the final run. Exactly five project-entry
JavaScript goldens change one JSDoc typedef each; declarations, runtime bodies, and map goldens
are unchanged. Strict schema/project/complete-project checks pass on TypeScript 5.9.3 and 6.0.3.
Native namespace integration, scoped strict Clippy, site regeneration/typechecking, and live
SSR/CSR-disabled/child-hydration checks pass. The twenty-one-message / eighteen-function payload
retains 17,995 / 7,057 / 5,472 raw/gzip/Brotli bytes in English and 18,366 / 7,117 / 5,540 in French.
Together with GEN-A134's provenance and full TypeScript-package/packed-framework checks, this
closes ESM-A5's canonical runtime/type contract. Exact page delivery, broader CLDR specialization,
and final architecture/platform verification remain separate open criteria.

## Ignored lazy namespaces and finite computed keys

GEN-A136 narrows deferred export demand for Promise callbacks with no parameters, plus
computed literal destructuring and template keys without substitutions. Member and pattern
reads share one static-property-name interpretation. Callback scanning still rejects hidden
namespace reads through a function's own `arguments`, including nested arrows; nested ordinary
functions keep their own arguments. `eval`, dynamic keys, rest parameters, escaped namespaces,
and callable `then` exports retain conservative behavior. No application source is rewritten
by this analysis.

The regression fails before the fix because an ignored namespace reports unknown demand.
Complete consumers now emit zero additional locale assets for pure ignored namespaces, rather
than retaining unconsumed message exports. Effectful lazy modules retain only their initializer's
message dependency, and repeated actions execute initialization once with native module caching.
Finite computed-key consumers retain only `render`'s message. Application chunks remain equal
to builds without demand planning, with preload both enabled and disabled.

All seventeen Vite 7 tests pass; eleven focused import/page tests also pass on Vite 8. The shared
consumer contract executes the new cases on both hosts and verifies exact records, asset counts,
message results, initialization, and module identity. Six Kit deferred-linker/loader checks pass
after refreshing an outdated local file dependency; the first run failed because that installed
copy lacked `import-demand.js`. Locked metadata stays unchanged. Documentation registration and
the tracked-build-artifact guard pass. No timing, heap, or compressed-byte improvement is claimed.
Shared lazy callers, inlined imports, differing unprepared call-site demands, and final page-level
acceptance retain their open criteria.

## Canonical locale guards and prototype-free resolution

GEN-A137 fixes two generated entry validation errors. The finite resolution table previously
inherited `Object.prototype`, so `normalizeLocale("constructor")` returned the Object function
and `normalizeLocale("__proto__")` returned its prototype; both passed `isLocale`. A prototype-free
object literal now retains one initialization object and direct lookup, without a constructor,
prototype-mutation call, or per-lookup own-property guard. TypeScript treats literal `__proto__`
as an ordinary property, so the private dictionary annotation crosses `unknown` before applying
the schema-selected locale value type. These annotations erase during bundling.

Separately, `isLocale` previously accepted aliases/case variants without changing their values,
contradicting its finite canonical type predicate. It now requires the normalized identity to
equal the original string. Alias resolution remains in `normalizeLocale`; JavaScript direction,
provider, configuration, and preparation calls retain normalization and base fallback.

The inherited-name regression fails on the old compiler with the Object function in place of
`undefined`; the separate alias check fails before the predicate correction. Fresh generated
project entries execute invalid primitives, objects, inherited names, and a throwing
prototype getter across English, Arabic, and mixed-case regional configuration. Canonical and
case/alias resolution, directions, provider calls, and preparation remain covered. The native
NodeNext/Bundler consumer checks both declaration-backed and declaration-free JSDoc applications.
Four current locale JavaScript goldens change only table initialization/annotations and the guard;
declaration/map goldens stay unchanged. Frozen comparison implementations remain historical.

All 263 emitter tests and thin-generator ownership checks pass in the final run without snapshot
updates. Strict project/complete-project consumers pass on TypeScript 5.9.3 and 6.0.3, along with
the native NodeNext/Bundler application, checked JavaScript runtime consumer, scoped strict Clippy,
and documentation/artifact guards. Live SSR, CSR-disabled pages, and child hydration pass; the
twenty-one-message / eighteen-function payload retains 17,995 / 7,057 / 5,472 raw/gzip/Brotli bytes
in English and 18,366 / 7,117 / 5,540 in French. No timing or retained-heap improvement is claimed.

## Prototype-free page asset manifests

GEN-A138 preserves the build's dictionary identity when emitting the Kit server page manifest.
The planner already used `Object.create(null)`, but inserting `JSON.stringify(manifest)` as a
JavaScript object literal restored inherited properties. The empty development manifest likewise
used an ordinary object. A built-server regression reproduced an unknown constructor/constructor
lookup as a URL containing `function Function()` instead of returning no payload.

One build-only serializer now emits prototype-free literals at route and locale levels for both
development and production. Special own `__proto__` keys use computed properties, and all keys/
asset values retain JSON escaping. Runtime lookup remains direct; each dictionary still requires
one initialization object, with no added per-lookup guard, prototype-mutation call, or interpreter.
The implementation stays in the Kit build adapter; native message generation and web policy are
unchanged.

Two executed consumer cases verify development and production manifests, escaped/special own
keys, missing and inherited routes/locales, a throwing prototype getter, and assets/base prefixes.
The compiled emitted program is authoritative where host metadata retains removed dependencies.
All 22 scoped Kit manifest/preload/hook/graph/deferred/loader tests pass, along with the strict
package build. Fresh local-package installation preserves locked metadata. The real SSR build
now checks null prototypes on both levels of its actual emitted manifest; concurrent rendering,
CSR-disabled output, and child hydration pass. Site generation/typechecking reports zero errors
and warnings. Documentation/artifact guards pass.

The unchanged twenty-one-message / eighteen-function client payload retains 17,995 / 7,057 / 5,472
raw/gzip/Brotli bytes in English and 18,366 / 7,117 / 5,540 in French. No request, client helper,
or payload is added. No server-byte reduction, timing, or retained-heap improvement is claimed.
The wider exact-delivery and platform criteria remain open.

## Call-site-selected leaf payloads

GEN-A139 supports finite imports of one lazy module whose remaining message sets differ. The
core retains export-selected message requirements after subtracting guaranteed parent messages.
Opted-in adapters receive `deferredVariants` alongside existing compatible `deferred` records;
empty selections emit no asset. Other adapters keep an explicit capability error. Splitting is
limited to leaves with equal relevant parent guarantees, so union requirements cannot propagate
incorrect facts to children or duplicate path-guaranteed messages. Nested, cyclic, unequal-parent,
and opaque emitted selections retain diagnostics.

The shared Vite import analysis exposes positioned finite export demand, including UTF-16 source
offsets. Kit selects the matching payload during builds and wraps only imports requiring new
messages. Ownership and linking share one build-only payload projection. No export-key comparison or table, and no variant dispatcher, enters the browser. The original native import remains,
preserving initialization, cached bindings, and shared state.

The generic contract executes initial/parent preparation, independent action sets, common
initializer messages, empty selections, and sparse French fallback. Both Vite 7.3.3 and 8.0.13
pass the twelve affected import/page tests; all eighteen Vite 7 tests pass. Eight Kit linker/loader/
ownership checks pass. The expanded linker case exercises four parent sets with host preload
enabled and disabled, both action orders, locale changes, cached imports, and shared state.
The installed packed framework consumer checks the new API and readonly variant facts under
strict TypeScript 6.0.3 with `allowJs: false`, including negative flag/offset/mutation cases.

A native Kit fixture imports two actions from the same module. The first action uses an initial
message and requests only its lazy application module. The second reuses that module and requests
one additional locale file containing exactly one value: 50 raw / 70 gzip / 54 Brotli bytes in
each locale. Repeated calls request no additional files. Locale switching prepares only the
initial and activated additional sets before publication; the next action reuses both caches.
A shared counter proves the module is not cloned across export variants or locales. Only the
two consumed action exports survive host optimization. Prerendered and concurrent live SSR
execute the lazy message through request-local locale lookup. Chromium verifies these flows on
static and live servers; rendering with JavaScript disabled needs no locale payload.

The existing twenty-one-message / eighteen-function formatter payload remains 17,995 / 7,057 /
5,472 raw/gzip/Brotli bytes in English and 18,366 / 7,117 / 5,540 in French. The production site
passes its three-page/nine-locale graph checks, and `svelte-check` reports zero errors and warnings.
The new fixture component passes the official Svelte autofixer. Documentation and artifact guards
pass. No timing, retained-heap, or overall application-byte reduction is claimed; unsupported
import ownership/path cases and the broader exact-delivery criteria remain open.

Payload subtraction currently uses guaranteed page/parent messages and cached directory loads.
GEN-A140 below adds covered-subset reuse for one owning page; broader shared ownership and
partially overlapping additional code/data remain OPT-A8 work. The supported leaf split is
complete; this receipt does not claim global request/byte optimality.


## Reusing completed deferred supersets

GEN-A140 removes a redundant subset request after a larger additional payload has completed.
The build compares message sets and supplies static candidate directories only where a strict
superset exists. Eligibility currently requires one deferred owning node and one deferred page
route. Other page graphs do not import the optional coverage helper. No message IDs, export-name
dispatcher, or runtime set-inclusion computation is added to application code.

The existing per-request active-directory entry records its last completed locale instead of a
Boolean. A coverage query checks the active route, request identity, candidate directory, and
locale. It skips preparation entirely on success and preserves the original native import.
Pending or failed loads and another request's cached files do not activate coverage. Conservative
last-locale tracking may repeat preparation for an older already cached locale; it cannot skip
missing messages. The candidate array is allocated once per caller module, and an eligible
call adds a locale read and a bounded active-directory query. This trades optional control code
for fewer requests; it does not establish a total application-byte, timing, or heap reduction.

Eight focused Kit ownership/linker/loader/runtime checks pass. Export variants execute both host
preload modes, four parent sets, changing locales, and native cached module state. The native
fixture now has three actions: one uses initial messages, one selects two additional messages,
and one selects a subset of those two. Static and live SSR plus Chromium verify that loading
the larger set and then the subset requests only the larger file. A locale switch prepares the
initial and active larger set, omitting the subset in that locale too. Concurrent SSR and
JavaScript-disabled rendering retain request-local text without browser locale requests.

The fixture's two-message payload is 65 raw / 81 gzip / 69 Brotli bytes in each locale; its
one-message subset is 50 / 70 / 54. The covered action avoids that entire subset request and
its preparation. Both distinct selections remain available as independent build assets for
actions that start with the smaller set. The unchanged formatter consumers retain English
17,995 / 7,057 / 5,472 and French 18,366 / 7,117 / 5,540 bytes. The production site's three-page,
nine-locale graph retains twenty-seven initial payloads, French home 8,503 raw / 3,701 gzip,
and chunk-lab 111 / 117. Setter-only server/client graphs remain one chunk, zero catalogs,
and 5,500 / 22,286 raw bytes. Package and site typechecks pass; the site reports zero errors
and warnings, and the fixture passes the official Svelte autofixer.

Shared-page ownership, concurrent pending subset reuse, partial overlaps, and global request/byte
optimality remain open under OPT-A8 and MOD-A4. This bounded improvement does not close them.


## Pinned regional and default-content locale lookup

GEN-A141 fixes a discrepancy between the shared fallback planner and generated normalization.
A project declaring Arabic resolved `ar-EG` through native fallback, but its generated lookup
returned `undefined`. The candidate table contained supplemental alias/parent/likely-subtag keys,
omitting 267 actual source locales and 355 separately listed default-content locales. The offline
generator now includes both verified inventories. The sorted union grows from 8,460 to 9,082 tags.
Project plans retain only entries resolvable to their declared locales, preserve exact declared
spellings and canonical guard behavior, and do not add an implicit base for unknown inputs.

The pinned CLDR source commit is unchanged. Adding `defaultContent.json` contributes exactly one
5,125-byte input: the independently reconstructed old/new 6,162/6,163-file profiles match both
source-tree hash pins. A direct comparison verifies the generated candidate array equals the
sorted union of the source inventories and existing supplemental keys. Removing that one array
from old/new compiler artifacts leaves byte-identical remaining tables. Number/date/plural
semantics, symbols, and all other CLDR tables therefore retain their bytes. The compiler artifact
is 18,884,039 bytes, SHA-256
`9c5f2765e50b3fa81f1b1157dc50aa9bd601ad441ced5ffd0a53e03e1e529431`.
Offline `--check` reproduces both the artifact and manifest byte for byte.

The regression executes generated entry APIs for English, Arabic, regional English, German,
Portuguese, Chinese, Traditional Chinese, and Serbian. Regional/default-content tags, case
variants, prototypes, invalid inputs, canonical guards, direction, providers, preparation, and
configuration retain their contracts. Common candidate-driven tests now reach 765 distinct
Gregorian records instead of 508, without skipping newly reachable cases. All style, skeleton,
year-width, quarter-symbol, and date-plan checks pass. Week-family coverage pins the exact
thirteen branching locale tags instead of merely counting nine; four newly reached regional
defaults share their existing language wording. Native date-preview coverage also expands to
765 records.

All 45 CLDR, 39 maintainer, 95 shared-planner, 263 emitter, and 130 CLI unit tests pass.
Fresh native NodeNext/Bundler consumers pass both declaration-only `allowJs: false` and generated
JSDoc checking. Standalone checked JavaScript also passes TypeScript 5.9.3 and 6.0.3. Only four
active lookup goldens change; declarations, source maps, helper implementations, and message
snapshots retain their bytes.

This is a correctness expansion with a byte cost, not a size optimization:

| Complete generated lookup module | Before raw/gzip/Brotli | After raw/gzip/Brotli |
| --- | ---: | ---: |
| Russian baseline | 997 / 398 / 334 | 1,099 / 417 / 352 |
| English/French project, including both complete-project copies | 3,075 / 759 / 579 | 4,135 / 914 / 665 |

The production site still passes its three-page/nine-locale graph with twenty-seven initial
payloads. French home remains 8,503 raw / 3,701 gzip bytes and chunk-lab 111 / 117. The complete
setter-only graphs remain one chunk with zero catalogs, but required normalization entries add
1,215 raw bytes each: server 5,500 → 6,715 and client 22,286 → 23,501. The fix adds lookup entries
without a runtime CLDR parser, extra normalization dispatch, or a new loading mechanism. Arbitrary tag/extension matching
and the broader exact-delivery and formatter requirements remain separate open work.

Targeted all-target Clippy passes with warnings denied. Formatting, executable documentation
registration, and the tracked build-artifact guard pass.


## Request cookie authority and repeated header reads

GEN-A142 fixes unnecessary raw Cookie reads before framework cookie resolution. The generic
message-enabled `resolveRequest` helper now treats a supplied `getCookie` as authoritative,
including `undefined`; it cannot resurrect a stale raw cookie. Explicit `input.cookie` values,
including the empty string, retain precedence. Without either source, selected headers are
queried first and original request headers are a fallback only when they are a distinct bag.
The original headers getter is captured lazily and at most once. A default request without a
cookie therefore performs one Cookie lookup instead of two and one headers property read
instead of two. A framework reader performs zero raw Cookie lookups. No new per-request closure,
cache, getter descriptor, or candidate container is allocated.

Request preparation and Accept-Language negotiation now import one private header reader.
Method receivers and invocation-error handling retain their previous behavior; overrides that
fail can still fall back to a distinct original header bag. Native `Request.headers` identity
is guaranteed by the Fetch standard's [Request interface](https://fetch.spec.whatwg.org/#request-class).

All twenty-nine web tests pass, including a public request-resolution matrix for framework
presence/absence, ordinary present/absent cookies, same/distinct override bags, throwing override
methods, explicit empty input, frozen caller records, and exact lookup/getter counts. The existing
web parity corpus passes 243 tests. Five emitted metadata consumers retain their optional-platform
pruning. A freshly packed strict TypeScript consumer without `allowJs` executes authoritative
framework resolution and the new private header module, while preserving existing metadata,
request hook, type, and source-map contracts.

A complete consumer exporting request-selected message locale executes real Request inputs with
Cookie, Accept-Language, and neither header. A controlled build loads the previous two source
modules through the same TypeScript transpiler for the baseline; all other dependencies and
options are shared. Both Vite builds emit one chunk with no static/dynamic imports. The new build
retains one shared header module:

| Bundler | Before raw/gzip/Brotli | After raw/gzip/Brotli |
| --- | ---: | ---: |
| Vite 7.3.3 | 9,969 / 3,731 / 3,356 | 9,981 / 3,768 / 3,391 |
| Vite 8.0.13 | 9,747 / 3,612 / 3,261 | 9,746 / 3,647 / 3,295 |

The compressed increase buys correct authority and fewer observable header operations; no timing,
heap, or overall byte reduction is claimed. This does not close broader WEB-A13 capability pruning
or MOD-A4/OPT-A8 delivery requirements.

The refreshed production site passes its three-page/nine-locale graph: twenty-seven initial
payloads, French home 8,503 raw / 3,701 gzip and chunk-lab 111 / 117. Setter-only graphs retain
one chunk, zero catalogs, and the post-GEN-A141 6,715 / 23,501 server/client bytes. Documentation
registration and the tracked build-artifact guard pass.


## Shared callers with parent-covered pages

GEN-A143 supports one lazy caller shared between a page needing additional messages and another
whose parents already supply them. The core already records planned boundaries even when they
emit no additional payload. The Kit projection now distinguishes those empty prepared records
from unknown page ownership. Selected descriptors carry a static `false` only for a proven
parent-covered call; no runtime message-set comparison or export-name dispatcher is introduced.

A build-only ownership module compares export selections across page records, then follows
source dependencies through static imports and planned dynamic boundaries. Uniform selections
and separate source callers need no optional route query. Forward dependency records are used
because Rolldown's reverse importer lists can still be empty during loading. The selected fact
is computed once per compilation. A genuinely shared mixed caller gets a neutral preparation
entry, even when only one page owns additional payloads; selecting that page node as the owner
would pull its component into the prepared page.

The optional browser query checks the current request/route and the static prepared marker.
A covered call executes its original native import directly, without an additional Promise
wrapper, locale read, directory preparation, or locale asset request. Other routes retain their
selected payload preparation and native cached function bindings. Ownership is checked before the all-prepared fast path, so a known prepared page cannot hide
an unknown page in the same caller. Unknown source ownership or late chunk merging without a
selected capability retains an explicit build error. This does not
add branches to the ordinary preparation function or a query to separate page callers.

The Vite 7 run also exposed a facade-less nested chunk: its child statically reused its message
bindings, so Rollup omitted `facadeModuleId`. Both deferred-target lookup and page traversal now
match a single planned module contained in the chunk. Multiple ambiguous planned targets remain
an error rather than a union of message dependencies. This fixes the actual preload/non-preload
linker regression instead of disabling its case.

Nine focused Kit linker/runtime/loader/ownership tests pass on Vite 7.3.3 and 8.0.13. Shared and
separate source callers execute against real page plans; the emitted program has a prepared-route
import only in the shared case. Uniformly prepared/additional export selections skip source
ownership traversal. Missing capabilities and unknown ownership remain failure cases. Runtime
queries reject missing request data, wrong routes, non-prepared markers, and empty descriptors.
The private runtime module and all three changed fixture components pass the official Svelte
autofixer. A packed Kit archive contains the new build helper's source, JavaScript, and declaration.

The native fixture shares one Svelte action component across two pages. Its prepared page emits
exactly four requested values (layout, heading, client title, and nested label) in one selected
locale file: 99 raw / 108 gzip / 88 Brotli bytes in both English and French. The additional-message
page retains its exact two-message 65 / 81 / 69 and one-message 50 / 70 / 54 assets. A completed
larger payload still covers its subset, including after locale changes. Browser navigation to
the prepared page requests only that page's initial locale payload; subsequent actions request
no additional script or locale file, and changing locale loads only its initial selected set.
The same lazy module counter progresses from one through six across pages/locales. Walking the
actual emitted static-import program proves the prepared page cannot import the other page's
component. Prerender, concurrent live SSR, Chromium on static/live hosts, and JavaScript-disabled
rendering preserve their respective message and request contracts.

The normal site's three-page/nine-locale graph still emits twenty-seven initial payloads.
French home remains 8,503 raw / 3,701 gzip bytes and chunk-lab 111 / 117; formatter fixture payloads
remain English 17,995 / 7,057 / 5,472 and French 18,366 / 7,117 / 5,540 raw/gzip/Brotli. Setter-only
graphs remain one chunk with zero catalogs and 6,715 / 23,501 server/client bytes.

A neutral preparation entry remains in the application graph. This receipt establishes the
selected locale requests, dependency boundary, and native module semantics; it does not claim
minimum total application chunk count or a byte reduction against the previously rejected
program. Runtime collocation, unsupported ownership shapes, partially overlapping payloads,
and the complete MOD-A4/OPT-A8 matrix remain open.


## Kit linker host matrix

GEN-A144 adds Kit build/linker verification to the existing Vite 5–8 CI jobs. Each job installs
a compatible Svelte compiler plugin major and asserts that the Kit host and the payload planner
resolve the selected Vite major. Core/Svelte/Vue suites and the separate locked Node 20/24
runtime/package jobs remain enabled. This changes verification, with no production emitter or
runtime changes.

The emitted-import assertion now uses the active plugin context's parser. The shared-caller
fixture bootstraps both page graphs through its application entry before planning; unrelated
entry loading does not guarantee transformed descendants are ready. Existing assertions,
negative ownership checks, native binding/counter checks, and both shared/separate cases remain.

Actual peer-matched local installs pass TypeScript builds and all nine scoped Kit checks:

| Vite host and planner | Svelte compiler plugin | Focused checks |
| --- | --- | ---: |
| 5.4.21 | 4.0.4 | 9 passed |
| 6.4.6 | 5.1.1 | 9 passed |
| 7.3.8 | 6.2.4 | 9 passed |
| 8.4.0 | 7.3.2 | 9 passed |

The source manifests and lockfile retain their original bytes, and locked dependencies and the
normal Kit build are restored after these checks. The workflow parses as YAML, and all four
substituted run blocks pass Bash syntax checking. Later
[hosted run 46624509319](https://github.com/antepodeum/Linguini/actions/runs/46624509319) on
`fb44999` passed 25 jobs but failed all four new Kit steps: the clean checkout had no built web
package for pnpm to copy into Kit's local dependency. Local version checks had existing web
output and did not reveal that setup gap. The matrix now installs/builds web before installing
Kit and includes its lockfile in the dependency cache key. YAML and all four corrected shell
blocks validate; corrected hosted execution remains pending. The broader ESM-M11 framework and
final-architecture requirements remain open. No application byte, request, or timing improvement is claimed
for a CI-only change.


## Static date offsets and field demand

GEN-A145 adds source `time_zone = "UTC"` or signed `HH:MM` offsets within ±23:59.
`linguini-core::UtcOffset` defines the closed option domain; common date plans resolve the
selected CLDR GMT layout, signs/digits, and ISO zone forms into final literals. The rules follow
[UTS #35 48.2 localized GMT and ISO formats](https://www.unicode.org/reports/tr35/48/tr35-dates.html#Using_Time_Zone_Names).
The pinned compiler data and existing UTC output do not change. IANA names and daylight-saving
transitions remain unsupported and fail validation before output mutation.

Canonical templates emit only the used clock/civil/weekday operations. Fractional-minute carry
reads minutes once; whole-hour offsets omit that read unless output itself needs minutes.
Time-only output omits civil rollover; weekday-only output omits year/month/day reads. Civil
rollover uses the already selected offset sign and one shared Gregorian month-length helper,
also reused by ISO input validation. Supplied Date values are not copied or mutated, and each
call retains its own validation/getter/error observations. No extra Date construction limits
local fields at either TimeClip endpoint. Offset-independent ordinary patterns drop unused
offsets, allowing existing complete-plan equality to share their functions. Week families
retain their offset for count-dependent selection even when an individual branch is constant.

The maintainer oracle (`date-offsets.py`, `date-skeleton-oracle.cpp --time-zone`) uses pinned
patterns and ICU 78.3 arithmetic. Its 540 plans provide 9,180 outcomes across nine locales,
six offsets, and Gregorian/ISO/Buddhist/ROC/Japanese policies. Generated execution checks each
outcome in three host zones with host formatting disabled. Native previews check every outcome;
six aliases/functions/forms/inline source paths add 44,064 native/generated comparisons. ISO
strings retain their UTC or explicit-input-offset interpretation before selecting output fields.
Extended signed ISO strings remain outside the string-input domain; numeric endpoints remain valid.
Public `check`, `build`, and `generate` exercise ordinary/physical output and native
previews; invalid IANA input preserves existing output. Standalone output, SDK helper collisions,
strict JS/TS 5.9/6, and the same fresh consumer checked through declarations and JSDoc pass.

Complete mixed-offset consumers (`date-calendar-costs.mjs COMPILER offsets`) compile three
actually used requests, including a typed default and callable form, to one import-free chunk:

| Locale | Vite | Raw | Gzip | Brotli |
| --- | --- | ---: | ---: | ---: |
| en | 7.3.3 | 2,262 | 1,171 | 1,035 |
| en | 8.0.13 | 2,194 | 1,121 | 999 |
| fr | 7.3.3 | 2,265 | 1,172 | 1,046 |
| fr | 8.0.13 | 2,197 | 1,121 | 999 |
| gd | 7.3.3 | 2,268 | 1,174 | 1,047 |
| gd | 8.0.13 | 2,200 | 1,124 | 1,002 |
| ar-EG | 7.3.3 | 2,440 | 1,303 | 1,131 |
| ar-EG | 8.0.13 | 2,372 | 1,251 | 1,093 |

A separate complete consumer (`offset-sharing`) uses three nominal offsets whose whole-hour
parts cannot affect its retained minute/second fields. Before common-plan normalization it
contains three formatter bodies; afterward it contains one. Calls and validation remain distinct.

| Locale | Vite | Raw before → after | Gzip before → after | Brotli before → after |
| --- | --- | ---: | ---: | ---: |
| en/fr/gd | 7.3.3 | 1,537 → 1,369 | 806 → 795 | 711 → 694 |
| en/fr/gd | 8.0.13 | 1,499 → 1,335 | 779 → 768 | 680 → 674 |
| ar-EG | 7.3.3 | 1,654 → 1,450 | 872 → 863 | 758 → 754 |
| ar-EG | 8.0.13 | 1,616 → 1,416 | 846 → 834 | 733 → 729 |

All eight pre-existing complete UTC consumer chunks retain their SHA-256 hashes. The actual
Kit fixture adds one used offset message: its selected formatter page has 22 records, including
19 functions, in one locale payload. English grows from 17,995/7,057/5,472 to
18,532/7,212/5,615 raw/gzip/Brotli; French grows from 18,366/7,117/5,540 to
18,902/7,271/5,666. This is an additive-feature cost, not a byte-reduction claim. Prerender,
concurrent live SSR, hydration, selected-locale requests, and JavaScript-disabled output pass.
The wider delivery and formatter criteria remain open; no timing or retained-heap gain is claimed.


## Validated project option boundary

GEN-A146 removes the stale public `EcmaOptions` export and its unused external-plural option.
No current public compiler accepted that record: project artifacts derive locale options from
`ValidatedEcmaProject` and `EcmaProjectOptions`. Locale/global shared imports now cover only
schema types and argument helpers; runtime helper imports keep their existing demand analysis.
Independent `generate_plural_function` callers still supply canonical rules directly.

The callable/eager type audit found those surfaces already use `MessageCallSignature`,
`TypeModel`, and the shared project/shared-helper signature templates. Their runtime and
declaration representations remain unified. All 267 emitter tests and the shared-model
integration pass without generated fixture/map changes. An external Rust SDK test executes
project-owned Russian rules and an independent English classifier in the same process, proving
the documented boundaries remain separate. Scoped Clippy and dependent CLI compilation pass.
This is compiler/API cleanup, with no claimed application-byte, timing,
request, or retained-heap improvement. Broader specialization and page-delivery work remains open.


## Per-mille requests and scaling-slot provenance

GEN-A147 adds `@number(style = "permille")` through the existing common numeric plan and
arithmetic templates. It retains the pinned percent layout/precision while selecting scale
1000 and the locale's per-mille sign. Unquoted percent/per-mille marks remain typed compiler
slots; quoted marks remain literals. This follows the scaling-symbol semantics in
[UTS #35 48.2 number patterns](https://www.unicode.org/reports/tr35/48/tr35-numbers.html#Number_Format_Patterns).
Generated code contains the resolved affixes and selected scale helper, with no CLDR pattern,
symbol-slot model, style dispatcher, or additional runtime dependency.

All 766 distinct numeric records resolve both styles. The independent ICU 78.3 corpus has
13 locale plans and 325 outcomes, including localized/supplementary digits, bidirectional marks,
grouping thresholds, negative zero, and rounding after scaling. Eight native source paths add
2,600 comparisons. Ordinary/physical/standalone modules preserve positional/named calls,
coercion counts, thrown error identity, expansion limits, and nonfinite inputs. All 267 emitter,
101 common planner, 45 CLDR, 39 maintainer, and 61 IR unit tests pass; the external SDK boundary,
strict TS 5.9/6 declarations and the same consumer using only JSDoc, and scoped all-target
Clippy pass. Existing generated snapshots remain unchanged.

`tests/support/number-style-costs.mjs` executes three actual calls sharing one formatter in
complete selected-locale consumers. All 24 existing percent/scientific/engineering chunks retain
their SHA-256 hashes against `03d9e8f`. New per-mille consumers each have one import-free chunk:

| Locale | Vite | Raw | Gzip | Brotli |
| --- | --- | ---: | ---: | ---: |
| en | 7.3.3 | 2,081 | 1,073 | 983 |
| en | 8.0.13 | 2,036 | 1,037 | 947 |
| fr | 7.3.3 | 2,085 | 1,084 | 992 |
| fr | 8.0.13 | 2,042 | 1,044 | 954 |
| ar-EG | 7.3.3 | 2,173 | 1,141 | 1,039 |
| ar-EG | 8.0.13 | 2,126 | 1,104 | 1,005 |
| ff-Adlm | 7.3.3 | 2,176 | 1,124 | 1,031 |
| ff-Adlm | 8.0.13 | 2,129 | 1,089 | 998 |

The actual Kit fixture adds one used per-mille message to the existing formatter page:
23 records, including 20 functions, remain in one selected-locale payload. English grows from
18,532/7,212/5,615 to 19,075/7,261/5,639 raw/gzip/Brotli; French grows from
18,902/7,271/5,666 to 19,451/7,320/5,747. Prerender, concurrent live SSR, hydration,
selected-locale requests, and JavaScript-disabled output pass. This is additive feature cost;
no byte-reduction, timing, or retained-heap gain is claimed.

Offline regeneration reproduces the pinned compiler artifact and manifest. Input tree
`937d1aade339fab187c31e2910120bb9c0de3a723d0c7dd59e749c06b5ec0436` is unchanged.
Only `generated_number_formatting` changes; the other 24 generated sections retain their bytes.
The artifact grows by 63,455 to 18,947,494 bytes, SHA-256
`915e3169cf8ac21ec162fb7628de8c59df09ecc3e5ae346c148cb721e4536e33`;
manifest SHA-256 is `96e101d9301c564f473ab5790170cd0c62c1ffb0c7c1449ab4122c571888ea4e`.
The profile ends in `scaling-symbol-slots+layout-v16`. These are compiler inputs, not application
payloads. Broader number-pattern, style, and exact page-delivery requirements remain open.


## Joining pending deferred supersets

GEN-A149 extends build-proven subset coverage to an active superset still loading for the same
request, route, and locale. Preparation waits for message storage before native action-module
evaluation. Failed supersets leave the subset's own load available, and request/route replacement
aborts without fetching its asset or publishing into another request. A covered subset does not
activate a redundant directory for later locale switches. Same-directory preparation also reuses
its in-flight request-local task. Runtime CLDR parsing and message-set comparison are not added.

The held-response Chromium regression reproduces the extra request with `bf8d884` and passes
with the new runtime on both prerendered and live SSR pages. The original completed-coverage,
cached native state, sparse fallback, selected-locale switching, prepared shared-page, no-JS,
formatter, and concurrent SSR assertions remain. Nine focused Kit tests and the strict TypeScript
package build pass. The official Svelte 5.55.8 autofixer reports no issues or suggestions.

For the real English variant page, the bodies of all 18 initially requested JavaScript files
have these costs (gzip/Brotli summed per file, including framework code):

| Measurement | Before | After |
| --- | ---: | ---: |
| Raw | 101,134 | 101,585 |
| Gzip | 39,413 | 39,590 |
| Brotli | 35,514 | 35,672 |

The concurrent action avoids one additional subset locale file (50 raw / 70 gzip / 54 Brotli
bytes) and its request; the 65/81/69-byte superset was already requested by the larger action.
The page's initial file count stays equal. The larger initial helper cost is explicit: this is
a request-count correction, not a total-byte reduction. Asset bodies are measured independently
of browser caching, transport headers, and timing; no latency or retained-heap gain is claimed.
Shared deferred ownership, partial overlap, finer capability pruning, and global request/byte
optimality retain their open criteria.


## Numeric local weekdays

GEN-A150 compiles local weekday `e`/`ee` and `c`/`cc` fields. The common date plan resolves the
requested locale's first-weekday convention, including `fw`/`rg` overrides and ISO calendar
rules. It carries a scalar rotation rather than a complete week-year plan or name table.
Format `ee` pads; stand-alone `c`/`cc` do not. Equivalent numeric fields normalize during
compilation and retain independent calls/getter observations. Bounded numeric skeleton aliases
match the locale's pinned weekday layout; textual matching retains its original field identity
and grammatical context. The rules follow
[UTS #35 48.2 weekday fields](https://www.unicode.org/reports/tr35/48/tr35-dates.html#Date_Field_Symbol_Table).
No runtime locale-rule, skeleton, or CLDR-pattern parser is added.

The ICU 78.3 oracle seeds the pinned `E` pattern, independently selects the requested numeric
weekday pattern, and formats exact instants. Fourteen locales, Gregorian/ISO policies, three
fixed offsets, and four skeletons provide 336 plans and 6,384 outcomes. Every weekday, local
midnight crossings, BCE, both TimeClip endpoints, default Arabic/Adlam digits, and `fw`/`rg`
preferences execute in three host time zones. Supplied Date instances retain one weekday read
per field and caller error identity. Seven first-weekday overrides are checked across five
calendar policies without requesting names or week-year arithmetic. Native previews check every
outcome; six aliases/functions/forms/inline source paths add 38,304 native/generated comparisons.

All 102 common planner, 269 emitter, and 133 CLI unit tests pass, along with runtime ownership,
shared-model/public-SDK integration, and scoped all-target Clippy. Ordinary/physical/standalone
modules preserve named/positional calls and callable forms. The same fresh consumer passes strict
TS 5.9/6 against declarations and with declarations hidden using only JSDoc. Existing generated
runtime/declaration/map snapshots remain unchanged. Eight complete existing UTC Vite consumers
retain exact bytes against `fb44999`'s compiler; pinned compiler data is unchanged.

`date-calendar-costs.mjs COMPILER weekdays` executes three actual requests, with a typed default,
forwarded formatting and a callable form. Each selected-locale consumer has one import-free
chunk. Equal unpadded requests share their formatter body; French's padded request stays distinct.

| Locale | Vite | Raw | Gzip | Brotli |
| --- | --- | ---: | ---: | ---: |
| en | 7.3.3 | 1,449 | 829 | 719 |
| en | 8.0.13 | 1,413 | 802 | 694 |
| fr | 7.3.3 | 1,562 | 865 | 754 |
| fr | 8.0.13 | 1,512 | 834 | 723 |
| ar-EG | 7.3.3 | 1,552 | 898 | 778 |
| ar-EG | 8.0.13 | 1,516 | 871 | 758 |
| ff-Adlm | 7.3.3 | 1,555 | 876 | 759 |
| ff-Adlm | 8.0.13 | 1,519 | 851 | 737 |

The actual Kit fixture adds one used numeric weekday message: 24 records, including 21 functions,
remain in one selected-locale payload. English changes from 19,075/7,261/5,639 to
19,245/7,295/5,699 raw/gzip/Brotli; French changes from 19,451/7,320/5,747 to
19,616/7,349/5,725. Prerender, concurrent live SSR, hydration, selected-locale requests, and
JavaScript-disabled output pass; the Svelte 5.55.8 autofixer reports no issues or suggestions.
These are additive feature costs, not a general size, timing, or retained-heap improvement.
Broader calendars, closest matching, IANA/DST, and exact page-delivery criteria remain open.


## Weekday occurrence within a month

GEN-A153 adds numeric date field `F`, width one. The standalone skeleton resolves to its
intrinsic numeric layout only when no exact pinned entry exists. The emitted operation is
`String(Math.floor((day - 1) / 7) + 1)` using the selected local day and existing digit
localization. UTC reads only the day of month; fixed offsets retain the existing civil rollover
arithmetic. No week rules, plural classifier, weekday names, or runtime pattern parser are added.

The independent ICU 78.3 corpus covers five locales, five supported calendar policies, three
offsets, and 2,175 outcomes across month/seven-day/leap boundaries, BCE, and both TimeClip
endpoints. Generated functions execute in three host time zones with epoch and supplied-Date
inputs, one day read per call, caller error identity, and invalid-Date validation. Native previews
check every outcome; six existing source paths add 13,050 native/generated comparisons. Both
focused weekday emitter tests, the new native corpus test, and shared field-width rejection
checks pass. The extended oracle script regenerates the pre-existing weekday corpus unchanged.

This is an additive field feature. No new browser/version matrix, byte reduction, timing, or
retained-heap improvement is claimed. Broader calendar, zone, matching, and delivery criteria
remain open.


## Discarding unused calendar year policies

GEN-A154 normalizes the effective year policy after resolving selected calendar symbols and
folding constant eras. Without a retained `y` or `G`, Buddhist/ROC/Japanese policies cannot
affect evaluation; `Y` continues to use the extended Gregorian week year. The complete plan
still carries selected text, digit-localization proofs, week rules, and effective offsets.
The established plan-sharing path can therefore reuse equal bodies without changing calls.

The regression fails before normalization. All 103 common planner tests pass after it, including
clock, numeric date, local weekday, and week-year equality at three offsets. Live year/era
policies stay distinct; a folded Buddhist era retains its literal. Five focused calendar tests
retain their independent ICU expectations and observable Date behavior. Both sharing tests pass:
the new case groups the existing 2,175 `F` outcomes by locale/offset, verifies one implementation
for five calendar aliases in both request orders and both export modes, and checks independent
input validation, day/time reads, invalid Dates, and caller error identity. No new Cargo profile
or isolated build directory is used. This is a demonstrated body-ownership reduction, without
a new complete-consumer byte, timing, browser-matrix, or retained-heap claim.


## Expanded ISO input years and readable grammar

GEN-A155 accepts four-digit years and signed six-digit expanded years in date/date-time input,
rejecting negative-zero year `-000000`. The source template names and documents the year, date,
seconds, fraction, and timezone grammar parts and their capture indices. Assembly happens during
generation: runtime output retains one literal regex, one string-input match, and no dynamic
RegExp construction. This parses caller values, not CLDR patterns. The format follows the
[ECMAScript expanded-year rules](https://tc39.es/ecma262/multipage/numbers-and-dates.html#sec-expanded-years).

Native ISO parsing retains the year width and checks the final UTC instant after input-offset
rollover against TimeClip bounds. Both endpoints and nominal local fields outside an endpoint
that identify a valid UTC instant are covered. Malformed widths, invalid calendar dates,
negative zero, and instants one millisecond beyond the endpoints fail. The existing independent
epoch-field oracle also compares native parsing of each valid Date's `toISOString()` output.
Six source paths across four locales compare both ISO and numeric inputs, including BCE, year
10000, endpoints, and input offsets. Three host time zones execute the source comparisons.

All 271 emitter tests pass with current snapshot updates, including single-parse and Date
allocation/identity/error checks. All nine focused native date tests pass after replacing the
previous rejection of a newly supported endpoint string with its expected output and retaining
a one-millisecond-out-of-range rejection. Exactly two validation lines change in each of 22
current runtime snapshots. The same shared Cargo build configuration is reused; there is no
new toolchain/profile matrix or compiler-executable copy. No byte, timing, browser-matrix,
or retained-heap improvement is claimed. Native Date-object parity remains open.


## Numeric week fields without wording

GEN-A157 makes existing week arithmetic reachable through `w`/`ww` (week of year) and `W`
(week of month) across Gregorian/ISO/Buddhist/ROC/Japanese policies. `WeekDateKind` owns the
year/month distinction in the common plan; target and native evaluators no longer infer it
from the `MMMMW` spelling. Exact pinned patterns retain precedence. Intrinsic numeric patterns
need no plural rules or worded-family data. UTC `W` retains only day-of-month/weekday reads;
fixed offsets retain necessary civil rollover. New numeric output contains no month names,
era helpers, full week-year helper, or classifier. Compiler CLDR artifacts are unchanged.

The independent ICU 78.3 corpus covers five locales, five calendar policies, three offsets,
and 2,250 outcomes. Cases include week-year transitions, month weeks zero/six, leap day, BCE,
and TimeClip endpoints; BMP/supplementary digits and a locale without cardinal rules execute.
Generated functions run in three host time zones with epoch and supplied-Date inputs, exact
getter counts, caller error identity, and invalid-Date validation. Native previews check every
outcome, and six existing source paths add 13,500 native/generated comparisons. Seven focused
common week-plan tests, the numeric emitter test, existing month-week corpus, and both existing
sharing tests pass. No snapshot update mode is used; existing worded output remains unchanged.

Non-Gregorian `yw` cannot borrow Gregorian wording: independent ICU emits the selected calendar
year/era followed by its append-item week label, for example `2564 BE (week: 1)`. The pinned
non-Gregorian data lacks count-specific week skeletons. Worded families and general append-item
matching therefore remain open until the appropriate compiler metadata and composition exist.
This numeric feature adds no new build configuration, isolated Cargo tree, or compiler copy.
No complete-consumer byte, timing, browser-matrix, or retained-heap improvement is claimed.


## Compiler date-append metadata

GEN-A158 exports typed `DateAppendItem` records containing selected-calendar append patterns
and the locale's date-field display names. Equal complete record vectors share static compiler
storage. All 3,060 calendar/locale pairs are checked against the pinned source; missing labels,
malformed item values, unknown lookups, and equal-table storage have focused coverage. No
application formatter consumes this metadata until a build-time composition path selects it.

The input profile adds `date-append-items` and advances to layout v17. Its 6,929 files contain
173,751,596 bytes, including 766 newly consumed `dateFields.json` files. An independent inventory
script first reproduced the previous profile hash, then verified the expanded hash
`e1b9e0f299954ef582e36791dc4b917706f545cf49832d471b2629804ebf35fa`. The CLDR source commit
and version stay fixed. The compiler artifact grows by 392,597 bytes to 19,340,091 bytes, with
SHA-256 `d64941457be7d66e62f20a2f1899d694bf9b266b6b6f49b807faedb250c6e80c`; its manifest SHA-256
is `63e93fda897472c67f61eab576d07d62e94b3af82865cb8a8c216833aa5341a9`. The review compares balanced
generated function bodies without dumping the single-line artifact: only calendar records
change, while the other 24 functions remain byte-identical; new append constants are separate.

The 44 unchanged CLDR tests pass, and the manifest assertion passes after refreshing its
expected artifact hash. All 40 maintainer tests and byte-for-byte regeneration pass. Five
application snapshot checks pass without update mode. The shared build configuration and
directory are reused. This is compiler metadata, with no application byte/performance claim
and no claim that non-Gregorian wording or general append matching is implemented yet.


## Compiled week append families

GEN-A159 uses the new compiler metadata for `yw`/`MMMMW` when an exact/count-specific family
is absent. The shared one-pass composer substitutes selected calendar year/era or wide
standalone month patterns and a literal field label into the pinned append item. Inserted
patterns/labels remain opaque to substitution; LDML quoting preserves empty text, apostrophes,
Unicode, and braces. The resulting date plan compiles into the established arithmetic/text
templates. Generated JavaScript contains no append metadata or interpreter, and the compiler
CLDR artifact remains unchanged from GEN-A158. General missing-field synthesis is still absent.

Week calculation already reads the Gregorian calendar fields. Prepared-field facts now let
Buddhist/ROC year display and Japanese era/year selection reuse those values. Japanese week
requests also share the day read between week arithmetic and era selection. Month-week output
retains its selected month context without year reads in UTC. Existing pinned Gregorian/ISO
wording and all ordinary date paths keep their emitted snapshots.

The independent ICU 78.3 corpus covers eight locales, three non-Gregorian calendar policies,
three offsets, and 3,024 outcomes. Cases include week/month boundaries, BCE and signed Buddhist
years, ROC's 1912 boundary, Japanese era changes and first-year text, and TimeClip endpoints.
Epoch and supplied-Date execution runs in three host time zones with exact getter counts,
caller error identity, invalid-Date rejection, and disabled host formatting. Native previews
check every outcome; six source paths add 18,144 native/generated comparisons. The original
numeric week oracle regenerates its existing corpus byte-for-byte.

Common planning and both label-quoting tests pass, along with all 273 emitter tests in normal
mode. The week contract tests explicitly verify Buddhist year 2564 and its BE/append text, and
separately require the structured unsupported-calendar error through the public request API. Existing runtime/declaration/map snapshots need no updates. No new Cargo configuration,
isolated build directory, compiler copy, browser/version matrix, complete-consumer byte,
timing, or retained-heap improvement is claimed. Further calendars, general matching, zones,
and final delivery/SSR criteria remain open.

## Plural input parsing

The Russian public classifier fixture shrank from 2,667 to 2,221 source bytes. Using
Vite 7.3.3's esbuild transform with minification and an ES2022 target, the same fixture
fell from 931 to 856 bytes, from 527 to 505 bytes with gzip, and from 480 to 455 bytes
with Brotli. These measurements cover the standalone classifier.

The input grammar now captures only the integer, fractional digits, and exponent. The
parser bounds the exponent text before numeric conversion and checks the length of the
expanded decimal before allocating digits. The expanded length also bounds the original
mantissa. Native integer and fractional fast paths keep their existing category selection.

## Decimal input parsing

Ordinary decimal strings now keep their integer and fraction captures. Only an exponent
requires moving the decimal point. The parser bounds both sides before padding and walks
backward once over trailing fractional zeros. The Russian formatter fixture shrank from
6,880 to 6,515 source bytes.

The ES2022 consumer exports the number and USD currency formatters in one import-free
chunk. Sizes are bytes before and after the change, with Node's default compression.

| Vite | Minified | gzip | Brotli |
| --- | ---: | ---: | ---: |
| 7.3.3 | 2,006 → 1,905 | 878 → 824 | 800 → 749 |
| 8.0.13 | 1,943 → 1,834 | 848 → 792 | 760 → 706 |

Across 24,031 inputs, the parser and both formatters returned identical results or
matching error names and messages. The cases include signed zero, very long mantissas,
invalid syntax, and exponents at and beyond the 8,192-digit limit.

## Whole-number percent and per-mille output

The integer path shifts just two or three fraction digits. It checks the next digit
for a carry and returns the final integer string. This avoids an expanded copy of
the input, a leading-zero regex, and the scaled and rounded decimal objects. A
fractional pattern retains the unconsumed digits. Both paths enforce the previous
expansion bound before shifting.

An ES2022 consumer importing only the English percent formatter was built with
minification on Node 24.13.1. The control used the fixture at `b799bf4`. For each
build, 40,015 calls and failures agreed across integer, fractional, exponent,
bigint, signed-zero, non-finite, invalid and boundary inputs. The independent
integer-arithmetic tests also exercise both scales with fractional and integer output.

| Vite | Raw bytes | gzip | Brotli | Integer ns/call | Mixed ns/call |
| --- | ---: | ---: | ---: | ---: | ---: |
| 7.3.3 | 1,388 → 1,201 | 717 → 667 | 673 → 612 | 212 → 146 | 335 → 316 |
| 8.0.13 | 1,353 → 1,164 | 702 → 648 | 646 → 595 | 128 → 88 | 314 → 266 |

Timings are local medians of eleven alternating 100,000-call batches. The byte counts
apply to the isolated consumer. A page using other number styles can share helpers.

## Partial clocks in named zones

The compiler reduces offsets modulo one hour for minute displays and modulo one
minute for seconds alone. New York needs just the 1883 local mean time cutover.
Lord Howe still needs its recurring half-hour change. Adding an offset label
keeps New York's complete history.

| Consumer | Vite 7.3.3 Brotli bytes | Vite 8.0.13 Brotli bytes |
| --- | ---: | ---: |
| New York, `s` | 1,425 → 669 | 1,379 → 635 |
| New York, `ms` | 1,469 → 711 | 1,422 → 679 |
| London, `ms` | 1,562 → 709 | 1,524 → 681 |
| Lord Howe, `ms` | 1,188 → 1,136 | 1,137 → 1,099 |
| New York, `msXXX` | 1,488 → 1,488 | 1,441 → 1,441 |

Each build bundled nine individual message entry points for seven zones. All
18,126 results per Vite version matched the previous implementation, including
both TimeClip limits. The shared planner also checks each historical boundary and
400 years of future rule boundaries against the pinned time-zone database.

## Regional time-zone names

The compiler compares wall clocks at build time. An English generic name for
Berlin, for example, needs a country qualifier during the first occurrence of a
repeated hour. The generated schedule stores only changes in the displayed name.
An independent corpus of 180 ICU samples caught 71 missing qualifiers per Vite
version in the previous generator. Both corrected builds matched all 180 samples.

The comparison below starts with the corrected schedules. The optimized builds
replace a historical year with the annual rule only when its initial label and
every transition match. Both clock and name calculations count from March 1 to
avoid a separate leap-day adjustment.

| English consumer | Vite 7.3.3 Brotli bytes | Vite 8.0.13 Brotli bytes |
| --- | ---: | ---: |
| Berlin, `vvvv` | 982 → 962 | 949 → 929 |
| Berlin, `Hmvvvv` | 1,475 → 1,423 | 1,442 → 1,394 |
| Beirut, `vvvv` | 1,186 → 1,155 | 1,174 → 1,116 |
| Detroit, `vvvv` | 1,079 → 1,065 | 1,043 → 1,034 |

Fifteen locale, zone, and skeleton combinations were bundled individually for
each Vite version. Output hashes matched for every UTC hour from 1970 through
2050, covering 21,301,200 results. Twenty-four bundles shrank and six retained
their size. This comparison measures the optimization within the corrected
implementation. Supporting qualifiers costs additional bytes where they occur.

## SvelteKit layout loader

The root layout and deferred actions share a navigation callback in the payload
module. Lazy route code can register the callback without importing the root
loader. Vite 8.0.13 then kept the loader in the root layout.

Cold Chromium traces for English and Russian gave the following changes in
JavaScript requests and summed per-file body sizes. The counts include SvelteKit
and application code. Live SSR and prerendered pages gave the same script totals.

| Route | Requests | Raw bytes saved | Gzip saved | Brotli saved |
| --- | ---: | ---: | ---: | ---: |
| `/` | 17 → 16 | 59 | 87 | 32 |
| `/chunk-lab` | 21 → 20 | 77 | 88 | 113 |
| `/message-lab` | 19 → 18 | 77 | 91 | 77 |

Each route loaded one translation file. With scripting disabled, all three
loaded zero scripts. The two routes with lazy actions still shared a separate
121-byte module for deferred preparation.

## Fixed locales and partially overlapping actions

In the SvelteKit fixture with one effective locale, the hydrated page went from
one translation request to zero. The formatter page shared two records with lazy
actions on a different route. Its measured payload loads and message lookups fell
from 33 to three, one load and two lookups. Removing the lazy routes left both
pages with zero translation requests and lookups in live SSR and prerendered
Chromium sessions. The mixed fixture still loaded one file per additional
selection and reused the loaded records on repeat.

For two sibling imports with sets `[a, c]` and `[b, c]`, Vite 8 emitted seven
application chunks both times. The second request after `[a, c]` supplied only
`[b]`. Reversing the order in a different locale fetched only `[a]` on the second
request. The extra selection code has a measurable cost for small messages.
In the linked fixture with three short labels, summed application bytes grew
by 283 raw, 105 gzip and 108 Brotli. The second payload saved 13 raw, six gzip
and 13 Brotli. Both paths still needed two requests. The production site's
disjoint actions ship no partial selection code.

## Repeated argument keys and bounded plural comparisons

A locale module stores one array per ordered list of parameter names. Two messages
can share `["left", "right"]` even if their parameter types differ. A message
that reads `right` first needs its own array because a getter can observe that
order. Each independently importable message still owns its keys.

When Vite links a page, it shares identical ordered key lists across the selected
message files. The number and date calls on `/message-lab` now use one
`["value"]` array even though the date message comes from the fallback locale.
Across the nine locale files, Vite 8.0.13 reduced the total from 31,233 to
31,089 minified bytes, 13,852 to 13,794 gzip bytes and 12,388 to 12,361 Brotli
bytes. The home page and the constant-only page kept their original sizes.

The following ES2022 builds used Node 24.13.1. The 36-message namespace contains
five distinct signatures and inherits 35 messages from its parent locale. Each
cell gives minified, gzip and Brotli bytes, in that order.

| Consumer | Vite | Before sharing | After sharing |
| --- | --- | ---: | ---: |
| Namespace | 7.3.3 | 3,150 / 850 / 622 | 2,777 / 711 / 525 |
| Namespace | 8.0.13 | 3,068 / 838 / 624 | 2,695 / 698 / 517 |
| One inherited message | 7.3.3 | 495 / 353 / 287 | 495 / 353 / 287 |
| One inherited message | 8.0.13 | 478 / 339 / 280 | 478 / 339 / 280 |

In a separate 38-locale project with 138 messages per namespace, the number of
key arrays fell from 5,244 to 38. Replacing nested arrow functions with direct
method bodies increased the 36-message bundle by 29 and 43 Brotli bytes. Nested
calls retain the array adapter. Physical message functions use direct reads.

For a rule such as `i = 1 and v = 0`, a native number can be compared directly.
The compiler requires bounded integer comparisons and excludes modulo operations.
The string path still distinguishes `1` from `1.0` and validates compact exponents.
A repeated selector on a primitive number performed zero string conversions,
regular expression matches or slices. An object with an observable conversion
still received both calls in source order.

The mixed consumer exposes the public category, individual and paired selectors,
a shared result for `one` and `few`, and an all-equal result. Across 19 locales,
802,332 comparisons matched the previous public classifier and the independently
specified branch results. The seven affected locales saved 37–38 Brotli bytes
each on Vite 7 and 34 each on Vite 8. The other twelve runtimes were unchanged.
These measurements count emitted arrays, executed operations and transfer bytes.
They do not estimate retained heap or elapsed time.

Across the nine home page locale files, the Vite 8 production build fell from
76,065 to 75,913 minified bytes, 33,699 to 33,664 gzip bytes and 29,482 to 29,423
Brotli bytes. Each visit uses only its selected locale. Both lab routes retained
their payload sizes. The separate variants test measured the full initial client
graph, including application scripts. Its 18 responses grew by seven Brotli
bytes in the same comparison, from 35,193 to 35,200. A smaller locale file
does not guarantee a smaller compressed application graph.

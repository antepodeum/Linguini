# Migration notes

This file records required application changes when a public Linguini contract changes. The CI
contract gate requires source changes to public configuration, CLI, generated API, Vite, LSP, or
editor boundaries to update this file, public documentation, and executable tests together.

## Namespace loaders

Regenerate your project to use `catalogs/<namespace>.js` with
[`createPageCatalog`](../packages/web/README.md#route-specific-catalogs).
Existing `createCatalog(baseLocale, sources)` calls still work.

## Returning to a lazy Svelte component

With dynamic locale loading, a remounted component now fetches any missing
messages for the current language. You can remove workarounds that reload the
page after switching languages on a different route. Keep the Svelte and Vite
adapters on matching versions.

## Route-selected catalogs

The [React](../packages/react/README.md), [Solid](../packages/solid/README.md),
[Svelte](../packages/svelte/README.md#server-rendering-with-a-page-catalog)
and [Vue](../packages/vue/README.md) providers accept generated catalogs.
The Vue build plugin remains at `@antepodeum/linguini-vue/vite`. Import Vue
provider bindings from the package root.

For apps that import compiled modules directly, `linguini build --no-bundler`
skips the Vite message graph and retires its previously generated files.
Run a normal `linguini build` when switching back to the Linguini Vite plugin.

## Excluded switch paths

Keep the switch endpoint outside `routes.exclude`. Excluded endpoints now
fall through in the standalone web handler as they do in SvelteKit. Both
handlers preserve excluded return paths. Browser controls can still change
the locale and persist it on an excluded page without navigating.

For `localePrefix: "never"`, enable cookie writes or remove the switch endpoint.
JavaScript callers must provide all three boolean flags when setting
`locale.switch`. Pass a string for `localStorage.key` and an array of absolute
paths, regular expressions or predicates for `routes.exclude`. Invalid options
now fail when creating the adapter.

## Native language server startup

Rust callers of `linguini_lsp::run_stdio_blocking()` must handle its
`std::io::Result<()>`. Use `run_stdio_blocking()?` to propagate startup errors.
The CLI exits unsuccessfully if the server runtime cannot start.

## Rust plural parsing

`PluralRules::category_for` and `CompiledPluralRules::category_for` return
`PluralParseError` on invalid input. Use `error.kind` and `error.offset` for diagnostics,
or `error.to_string()` where a string is required. Offsets count bytes from the start
of the input. Plural rules reject missing clauses and descending ranges.

## Cookie writes

Pass `CookieWriteOptions` to `serializeLocaleCookie` and `persistLocaleCookie`.
Use positive integer seconds for `maxAge` and booleans for `secure` and `httpOnly`.
Keep `secure` enabled with `sameSite: "none"`. Automatic paths derived from the app base
must meet the same constraints as explicit cookie paths.

## Rust formatter options

When constructing `linguini_format::FormatOptions` with a struct literal, add
`sort_enum_variants: false` or use `..FormatOptions::default()` to preserve
the current variant order.

## Recursive references

`check` and the language server report recursive references before generation.
Break the cycle at one of the reported locations. Check inherited declarations
when an override introduces a cycle.

## Form coverage

Check enum-valued fields such as `Gender = neuter` for misspellings. Use a
declared variant directly. Interpolations and arbitrary text in these fields
now fail validation.

Replace misspelled plural categories and unknown enum keys in form maps.
An exhaustive enum map no longer needs a fallback. Only use `other` as an
enum key if the enum declares it. For a catch-all branch, put `_` last.

## Editor diagnostic filters

Update filters that matched broad LSP codes such as `linguini.duplicate`.
The editor now forwards the analyzer's code, for example `linguini.duplicate_message`
or `linguini.duplicate_parameter`. Parse errors still use `linguini.syntax`.

## Local declarations

Rename colliding top-level variables, functions, groups, or messages before
running `check`. The diagnostic links to the first declaration.

If a locale file declares a name and then uses `override` for the same name,
keep only the intended declaration. Overrides of inherited declarations still
work. The checker also reports invalid declaration names before a build.

## Locale tokens

Tools that match lexer tokens should handle grandfathered tags such as
`en-GB-oed` as `TokenKind::LocaleTag`. Their original spelling is preserved.
Project configuration and locale filenames keep the same validation rules.

## Shared lazy messages

Deploy the rebuilt client and locale assets together. Actions in separate lazy
modules can now select a smaller file when another action already loaded a
shared message. Include these additional files if you customize asset copying.

## Single-locale Svelte builds

Rebuild the client and server together with matching Vite, Svelte and SvelteKit
adapters. A page can now have no payload URL when all its messages are linked
directly. Custom adapters using a locale helper keep their current behavior unless
they opt into `inlineSingleLocale`. With page delivery enabled, return `null` from
`pageMessages.resolve` for names in the compiled `directMessages` set.

## SvelteKit layout loading

Rebuild the client and server together. The root layout can now include its loader
directly. If you preload a separate loader chunk by filename, remove that preload
and let SvelteKit use the client manifest.

## Localized URLs

Locale links, switch targets and canonical redirects now keep the input path's
trailing slash. With `localePrefix: 'always'`, selecting French maps `/shop/` to
`/fr/shop/`, `/shop` to `/fr/shop`, and `/` to `/fr/`. Pass paths in the form
your router serves. Update exact redirect assertions if they relied on a stripped slash.

## Indian national calendar

Use `@date(calendar = indian, skeleton = GyMd)` or select a date style and rebuild.
Omitting `calendar` still selects Gregorian dates. Rust consumers that match
`DateCalendar` or `CalendarYearPlan` exhaustively need an `Indian` arm.

## Routing with a known locale

When the server supplies the locale, shared hooks and browser controls can use
`createWebRouting(locale, policy, environment)`. Keep `locale.sources` and
`createWebLocaleI18n` in the request handler. The existing resolver API still works
with controls and links.

## Exact locale checks

The generated `isLocale` guard can now read the exported `locales` tuple directly.
If JavaScript code sorts or modifies that list, make a copy first with `[...locales]`.
The TypeScript declaration already marks it as read-only.

## Weekday skeletons

`EE` now consistently requests an abbreviated weekday, including in locales where
it previously produced a number. Use `e` or `ee` for a local weekday number. Named
`e` and `c` widths such as `eeee` and `cccc` can also match a locale's `E` pattern.

## Time zone identifiers

Date skeletons now accept `V` for the short CLDR zone ID, `VV` for the configured
zone name, `VVV` for the localized city, and `VVVV` for a location label such as
`Germany Time`. Use `HmVVV` to show the city alongside a 24-hour clock.
Standalone and clock skeletons also accept `z` through `zzzz`, `v`, and `vvvv`.
These fields now use localized names for named zones. To keep displaying a
localized GMT offset, use `O` or `OOOO`. Rust backends matching `DatePatternPart` or
`DateFormatPart` must handle `ZoneName`. Select the interval by UTC second, then
call `label` with the offset in seconds.
Generic names can now include a country or city during regional clock differences.
Rust backends must also handle `ZoneSchedule` by passing the UTC second and UTC
year to `ZoneNameSchedule::label`.
Minute and second skeletons such as `msXXX` can include a zone without adding an hour.
Rust consumers of `DatePatternPlan` should use `ZoneOffsetPlan::for_zone` for the
full UTC offset. A partial clock's plan now retains only the offset components
that affect its fields.

## Deferred messages on locale changes

SvelteKit now reloads a single covering payload even when the smaller action ran first.
A failed locale change leaves any pending action in the current locale active.
Rebuild with the updated adapter to omit coverage checks when no lazy action covers
another on the same page. Applications using the built-in page loader need no changes.

## Deferred imports in shared Rollup chunks

Update the Vite and SvelteKit adapters together. SvelteKit now uses the Vite analyzer's
`projectedExports` to resolve nested imports when Rollup shares a chunk across consumers.
Existing page imports need no changes.

## Native plural classification

Rebuild native tools that use `compiled_plural_rules`. Its predicates now keep exact integer
remainders above 2⁵³. Rules on `n` see `1.0` as the integer one, while rules on `v` still see
one visible fraction digit. For example, Arabic `2.00` selects `two`.

## Plural branch hovers

Wildcard and `other` hovers now show integers that reach the branch under the same dispatch
rules as the generated message. This also applies to plural selectors inside inline branch bodies.

## Lazy exports with nested imports

Adapters using `deferredVariants` can split a lazy module that itself imports another
module. Each child export selection now reuses the messages prepared by its own callers.
When the remaining messages are identical, look up the shared child payload in `deferred`.
When they differ, use `deferredVariants`. An empty selection needs no locale request.
Circular imports follow the same rules. Prepare the payload before the first import
and reuse it when the action calls back into its parent.
For a child export reachable both directly and through a covering parent, keep
the child's payload for the direct path. SvelteKit skips it when the parent is ready.
Update the Vite and SvelteKit packages together to reuse a partially prepared parent.
Custom adapters can opt in with `deferredRemainders: true` and select the smaller
payload only after the parent has loaded for the current page, request, and locale.
For nested imports a remainder can itself be narrowed by another ready parent.
Each entry's `supplied` array lists the numeric record keys omitted from `remaining`.
Check those keys against completed loads for the current page, request, and locale
to reuse a parent that was itself split across multiple files. SvelteKit does this automatically.
The `parent` field can also identify another export selection of the same lazy module.
Use the supplied keys to check availability even when the two imports have the same target.

## Localized GMT skeletons

`@date` accepts `O`, `OOOO`, and `ZZZZ` alone or with supported clock and date fields.
Editor completion includes these and the other standalone date skeletons.

## Julian day skeleton

Use `@date(skeleton = g)` for the CLDR day count at local midnight. Add a fixed
`time_zone` to change when the count advances, or repeat `g` to set the minimum digit width.
Combined skeletons such as `yMg` and `yMMMg` now place that count in the locale's
day position. Existing day-of-month requests keep their original meaning.

## Era, week-year and day-period skeletons

Use `@date(skeleton = GGGG)` for the full era name, or `a`, `b` and `B` for a
day period without a clock. Use uppercase `Y` for a week-based year. Keep lowercase
`y` for a calendar year, which can differ near New Year.

Use `@date(skeleton = bhm)` to request fixed day-period names such as noon, or
`@date(skeleton = Bhm)` for names such as “in the afternoon.” Both keep the locale's
clock layout.

## Locale-selected clock skeletons

Use `@date(skeleton = jm)` for the locale's preferred clock, `Jm` to omit the period
label, or `Cm` to allow a localized period such as “in the afternoon.”

## Appended date fields

Year-and-quarter requests such as `yQ` and `yQQ` now use the locale's quarter layout
instead of appending a separate labeled field. Lowercase `q` selects standalone names.
Update snapshots that depend on the previous wording.

Skeletons such as `yMdQ` and `yMdw` can add a quarter or week to the matched
date layout. Use `yMdQw` to include both, or `yMdQQQQwHm` for the full quarter name,
week number and time. Rust callers of `CalendarFormatData::append_item` pass an enum
variant such as `DateAppendField::Week`.

## Named date time zones

Rebuild generated output to use `@date(time_zone = "America/New_York")` or another IANA zone.
Rust callers constructing `DateOptions` wrap an existing offset in `DateZone::Fixed(offset)`.
Custom backends can resolve named zones through `DatePatternPlan::for_request` and render
`DateFormatPart::OffsetLiteral` with the selected offset.

## Framework-owned locale navigation

Framework adapters can use `createLocaleControlWithNavigation` to supply their navigation
callback. SvelteKit's `createControls` uses this path with `goto`.

## Selected browser persistence

Use `createControlsWithPersistence` with `browserCookiePersistence(web)` or
`browserStoragePersistence(web)` to select the browser's write transport.

## Currency display names

Use `@currency(code = USD, display = name)` to print the localized currency name.
Rebuild generated output to use the new display option. The name follows the rounded
displayed value, so the pinned currency precision also determines its cardinal form.

## Native currency name slots

Handle `NumberAffixPart::CurrencyName` in exhaustive matches. Use
`NumberFormatPlan::new_with_currency_code` for patterns containing `¤¤¤`. The plan keeps
the pattern's punctuation, word order, and explicit negative form.

## Compact currency notation

Use `@currency(code = USD, style = compactShort)` for amounts such as `$1.3K`.
Existing annotations retain standard currency precision. Rust callers constructing
`CurrencyOptions` must add `style: CurrencyStyle::Standard` to retain that behavior.
Consumers of `CompactTierPlan` now match `CompactForm` for resolved affixes.

## Compact decimal notation

Use `@number(style = compactShort)` for amounts such as `1.3K` or
`@number(style = compactLong)` for amounts such as `1.3 thousand` in English.

## Web application base paths

A web environment base of `//app///` now resolves to `/app` for locale resolution, links,
redirects, and the automatic cookie path. A base containing only slashes resolves to the site root.

## Schema hover examples

Schema hovers use the CLI’s first primitive example, including numeric zero and the quoted
ISO date. Update editor snapshots that compare the sample text.

## ISO offset skeletons

Use `@date(skeleton = XXX, time_zone = "+05:30")` to print the configured offset.
Use lowercase `xxx` when UTC should appear as `+00:00`. Use `HmXXX` to include the clock
and offset together. Linguini selects their order, spacing and punctuation from the calendar.

## Localized date fields

Regenerate single-field date formatters to pick up direct digit substitution on the selected
field. Compilers still preserve literal ASCII digits in CLDR patterns and display names.

## Server cookie persistence

`persistLocaleCookie` reads each request override once when writing through a framework cookie
setter. A target with only a header sink receives the serialized `Set-Cookie` value.

## Multiline message output

Rebuild generated files to fold consecutive text segments into one JavaScript literal. Raw
multiline messages keep CRLF, tabs, and trailing spaces. Rust callers supplying adjacent
`IrTextPart::Text` segments get the same folding.

## Generated plural classifiers

Rebuild generated modules to pick up the smaller plural input parser. The existing limit
of 8,192 digits applies both to the exponent spelling and to the expanded decimal.
If you snapshot generated JavaScript, refresh those snapshots for the simpler plural comparisons.
Custom backends can use `PluralDecisionPlan::starts_with_integral_guard()` to return
`other` before constructing a large integer. Validate the numeric input before taking that exit.
For rules that require zero visible fraction digits, `zero_visible_fraction_guard()` identifies
the guard satisfied when the expanded decimal point reaches or passes the last input digit.
Evaluate `PluralDecisionPlan::guards` even when the plan has just one category.
For English, the plan now checks `v = 0` before testing `i = 1`. Skipping the
guard would incorrectly classify `"1.0"` as `one`.

## Lazy imports with promise handlers

Rebuild the Vite application if a lazy import uses `.catch()` or `.finally()`. Page payload
planning follows the fulfilled namespace through these handlers. For example,
`import("./settings").catch(onError).then(mod => mod.title)` selects the messages used by
`title`. Existing application handlers keep their execution order. A block-local
`const mod = await import("./settings")` can also select just `mod.title` when every use
of the binding reads a statically named export. This also covers an unexported module-scope
binding and a destructuring declaration such as `const {title: label} = mod`.
A same-scope `const copy = mod` can now select just `copy.title`, including
inside promise callbacks. SvelteKit recognizes Vite's preload helper automatically.
Custom adapters linking preloaded imports can pass a helper export verifier as
the third argument to `analyzeDeferredImports`.
A handler such as `.then(mod => mod)` forwards the namespace, so a later
`.then(mod => mod.title)` selects only the messages used by `title`.
A conditional key such as `mod[short ? "label" : "description"]` selects both possible
exports in the same deferred payload. If a called export depends on its namespace receiver,
replace sibling access such as `this.debug()` with a
direct reference to `debug()` inside the exporting module.

## Milliseconds of the day

`@date(skeleton = A)` formats milliseconds since midnight in the selected fixed offset.
Repeat `A` to set the minimum digit count, for example `@date(skeleton = AAAAAAAA)`.

## Extended year

`@date(skeleton = uuuu)` formats the signed extended year with at least four digits.
Year zero represents 1 BCE. Use `y` for the year under the selected calendar's era rules.
`@date(skeleton = rrrr)` formats the related Gregorian year with the same minimum width.

## Day of year

Rebuild output to use `@date(skeleton = D)`, `DD`, or `DDD`. These numeric requests return
the day of year, from 1 to 366, with a minimum width of one, two, or three digits. They use
the selected fixed offset and locale digits for all supported calendar policies. Exact pinned
skeletons retain precedence; otherwise these single-field requests have an intrinsic layout.
Native previews follow the same rules. Custom backends must handle `DateFieldKind::DayOfYear`
at widths 1–3. The shared `gregorian_day_of_year` helper accepts validated Gregorian fields
with a zero-based month. Wider fields and general missing-field synthesis remain unsupported.

When an ordinal shares a pattern with a month or quarter, the generated formatter reads
`getUTCMonth()` once per call. This matters for Date objects that override the getter.

## Type alias lookups in Rust

For repeated lookups on lowered schema types, build `IrModule::type_alias_index()` once.
`resolve(name)` returns the terminal spelling or the shared cycle. For a diagnostic,
`cycle_path(name)` includes the full path from the queried name to the first repetition.

## Typed compiled date fields

Backend authors can use `DatePatternPlan::offset_fields()` to select civil-date, weekday,
hour, and minute adjustments for a fixed offset. For example, a minute-only pattern needs
an adjustment at `+05:30` and uses the UTC minute directly at `+05:00`.

Rust backends consume `DateFieldKind` instead of CLDR character codes. `DatePatternPart::Field`
and `DateFieldPlan` now expose `kind`; `DatePatternPlan::fields` is a `BTreeSet<DateFieldKind>`.
`DatePlanError::MissingFieldSymbols` likewise carries `kind`. Pass `DateFieldKind` to
`date_field_symbols` and `day_period_plan`. Use `from_symbol` when parsing CLDR input and
`as_symbol` when serializing patterns or producing diagnostics.

`DateSymbolGroup` describes month, quarter, weekday, or era name indexing. Numeric/textual
classification and supported widths belong to the shared field model. ECMAScript fragment
selection and native field execution exhaustively match the field variants, so a new field
requires explicit backend handling. Rust renders a concrete field fragment before composing
the complete formatter; the composition template receives emitted expressions. Shared numeric
wrapping and hour access stay in reusable macros. Existing date results, getter demand, and
generated JavaScript stay unchanged; regenerate custom backend source against the typed Rust API.

## Typed formatter options

Formatter values can be bare identifiers: `@number(style = percent)`,
`@currency(code = EUR, accounting = true)`, or `@date(calendar = buddhist, skeleton = yMMMd)`.
Quoted values remain accepted, including fixed offsets such as `time_zone = "+05:30"`.
The formatter preserves bare and quoted source forms. Currency completion uses the pinned CLDR
catalogue. Skeleton completion uses the pinned patterns for the selected calendar and locale.
Closed values use their shared semantic enum definitions.
`AnnotationArgument::value` is now `AnnotationValue::{Identifier,String}`; use `as_str()` and
`span()` when consuming source values.

`@currency` now rejects a missing `code` instead of silently choosing USD. Supply the intended
currency explicitly, including on schema aliases: `type Money = Decimal @currency(code = EUR)`.
A currency identifier has no default. Codes remain case-insensitive three-letter ASCII values.

Rust callers construct `IrFormatter` through `new(kind, source_arguments)` at a source boundary,
or `from_options(Formatter::...)` for semantic input. `options()` exposes the shared typed
formatter or recovery diagnostics; `kind()` and `arguments()` replace the former public fields.
`arguments()` serializes options for naming and diagnostics, and is not a behavior-selection API.
`FormatterSymbol::options()` likewise replaces its unvalidated argument map.
Use `FormatterRequest::formatter()` to inspect its immutable canonical IR.

The shared types live in `linguini_core::formatting`. Number style, currency display/usage,
date width, and calendar choices are enums. Currency codes and skeletons have validated
constructors, and time zones use `UtcOffset`. `DateFormat` separates date-only, time-only,
combined styles, and skeleton requests. Duplicate, unknown, malformed, missing required, and
conflicting source options remain errors rather than becoming semantic defaults.

`NumberFormatPlan::number` accepts `NumberStyle`; `currency` accepts `&CurrencyOptions`.
The `parse_number` and `parse_currency*` helpers explicitly parse external spellings before
calling those typed planners. `CalendarYearPlan::for_calendar` accepts `DateCalendar` and
returns its exhaustive policy directly. Invalid source date options report
`DatePatternError::InvalidOptions`; unsupported compiled calendar data still reports
`UnsupportedCalendar`.

Editor completion now offers formatter names, valid option names, and closed option values in
schema aliases and locale annotations. Its value domains are the same definitions used by
validation. Currency-code suggestions come from the pinned CLDR catalogue; skeletons remain
validated open values.

## Worded weeks for selected calendars

Rebuild output to use `yw` or `MMMMW` with Buddhist, ROC, or Japanese calendars. Missing
wording families now compose the selected year/era or wide month pattern with pinned CLDR
append items and localized field labels. Existing pinned families keep their output and
count-specific wording. Non-Gregorian year/week fallback displays the selected calendar year,
not an assumed Gregorian week-year string. Fixed offsets, localized digits, native previews,
and Japanese first-year rules remain shared with other date requests. No runtime configuration
or pattern data is added. General missing-field synthesis remains unsupported.

## Date append metadata for compiler backends

Rust callers constructing `CalendarFormatData` must initialize `append_items` with pinned
`DateAppendItem` records (`field`, `pattern`, `name`). Prefer `compiled_calendar_formatting`
and `append_item` for normal compiler use. The records combine selected-calendar append patterns
with the locale's date-field labels. They belong in compilation; application emitters should
produce the selected text and operations rather than serialize these patterns for interpretation.
This metadata addition alone does not change application formatting or enable new requests.

## Numeric week fields

Rebuild output to use `@date(skeleton = w)`, `"ww"`, or `"W"` for numeric week-of-year
or week-of-month. All supported calendars use their effective territory/ISO conventions,
localized digits, and selected fixed offset. These requests require no cardinal rules or
wording data. `ww` pads to two digits; `W` remains one digit, including week zero where required.
Worded non-Gregorian requests are covered in [the week-wording migration](#worded-weeks-for-selected-calendars).

Rust callers constructing `WeekDatePlan` must initialize `kind` with `WeekDateKind::Year` or
`WeekDateKind::Month`, re-exported by `linguini-codegen`. Backends should select the week
calculation from this compiled kind rather than a particular source skeleton string.
`week_date_request_plan` now recognizes the three numeric requests as well as wording families.

## Expanded ISO input years

Rebuild output to accept ISO date and date-time inputs with signed six-digit years, including
`Date.prototype.toISOString()` output before year zero and after 9999. The generated runtime
and native previews reject negative-zero year `-000000`, malformed widths, invalid calendar
dates, and UTC instants outside JavaScript Date's range. Date-only and zone-less input still
uses UTC; input offsets are applied before range validation. No source or configuration change
is required. Date objects and epoch numbers retain their existing handling.

## Unused calendar year policies

Rebuild generated output to share equivalent formatter bodies across calendar selections.
Each call retains its input validation and Date getter observations. `DatePatternPlan.calendar_year`
now describes the effective policy: Gregorian when no retained `y` or `G` field uses it.
Selected symbols, folded era literals, and week rules retain their resolved values. Rust
consumers should use the compiled parts and fields rather than infer the requested calendar
from an unused year policy.

## Weekday occurrence within a month

Rebuild output to use `@date(skeleton = F)`. It returns 1–5 from the local day of month
at the selected fixed offset, with localized digits, across all supported calendar policies.
This is the weekday's occurrence in the month, not territory-dependent week-of-month `W`.
Native previews use the same semantics. Custom date emitters consuming `DatePatternPlan`
must handle numeric field `F`, width one; no new plan fields or runtime data are required.

## Structured module export names

Pass semantic, unquoted names to `EcmaNamedImport`. Named imports and re-exports now quote and
escape export names that need string-literal syntax, including empty names, punctuation, and
embedded quotes or line breaks. Remove any manual JavaScript quoting workaround. Import-local
names must remain valid JavaScript binding identifiers; re-export aliases may be arbitrary
export names. ASCII identifier edges retain their syntax, and type-only erasure is unchanged.

## Numeric local weekday fields

Rebuild output to use date skeletons `e`, `ee`, `c`, or `cc`. The compiler matches the locale's
pinned weekday pattern and resolves its first-weekday policy, including `fw`/`rg` overrides and
ISO-calendar rules. Existing textual weekday requests retain their context and output.

Rust callers constructing `DateFieldPlan` must initialize `weekday_shift` (`None` for other
fields). Numeric local weekdays carry only the selected rotation, not a complete week-year
plan. Equivalent compiled numeric `c`/`cc` fields normalize to unpadded `e`; raw parsed pattern
parts keep their original field identity. Use the compiled field width for formatting.

## Concurrent deferred SvelteKit actions

Rebuild the application with the updated SvelteKit adapter. No application configuration or
message-source changes are required. A subset action now waits for an already loading,
build-proven superset in the same request, route, and locale instead of fetching its own locale
file. A failed superset falls back to the subset's own payload; replaced requests and routes
still abort before evaluating the action. Internal build-linked preparation accepts the
optional candidate directories supplied by the linker; applications should keep native imports.
An action whose own messages are already prepared can run while a larger payload is still
loading. Repeated actions on the same page reuse the prepared records for that locale.

## Per-mille requests and numeric symbol slots

Rebuild generated output to use `@number(style = permille)`, including typed defaults,
functions/forms, native previews, and SSR. Input is a ratio: English `0.125` produces `125‰`.
Existing styles keep their output. The new style uses the locale's percent layout and precision,
with exact scaling by 1000 and its pinned per-mille symbol.

Regenerate percent and per-mille formatters to combine scaling and whole-number
rounding in one step. The accepted inputs, digit limits and rounding rule are unchanged.

Rust callers constructing `NumberFormatData` must initialize `percent_sign` and
`per_mille_sign`. Exhaustive matches on `NumberAffixPart` must handle `PercentSymbol` and
`PerMilleSymbol`, resolving them from that selected symbol context. Unquoted scaling marks
remain semantic slots in compiler data; quoted `%` and `‰` remain literal text. Prefer compiled
locale data and `NumberFormatPlan` when producing final affixes.

## Validated ECMAScript project options

Remove imports and construction of `EcmaOptions`. That legacy type was still exported but no
current public compiler function accepted it. Its `plural_import` setting had no effect on a
validated project. Use `EcmaProjectOptions` with `ValidatedEcmaProject`; project artifact
compilers select pinned plural rules and helper ownership from actual message demand.
`generate_plural_function` remains available for an independent classifier from canonical rules.
Generated runtime code, declarations, maps, and application configuration retain their behavior.

## Static date offsets

Rebuild generated output to use the additive `@date(time_zone = "+05:30")` option. Omitted
zones, `"UTC"`, and signed zero offsets retain default UTC output. Offsets change the displayed
calendar and clock fields; date-only and zone-less input strings still identify UTC instants.
Aliases, explicit calls, functions/forms, native previews, and SSR use the same static option.
See [named date time zones](#named-date-time-zones) for identifiers and daylight-saving rules.

Rust callers constructing `DatePatternPlan` literals must provide `utc_offset` (use
`UtcOffset::default()` for UTC). Compiled ordinary plans discard offsets that cannot affect
their retained fields; zone labels are already literals. Prefer `DatePatternPlan::new`, `for_request`, or
`with_utc_offset`; `UtcOffset` is re-exported by `linguini-codegen`. Exhaustive matches on
`DatePatternError` must handle the new `UnsupportedTimeZone` variant.

## Shared deferred callers on prepared pages

Rebuild SvelteKit output to use a shared lazy caller from pages that already include its messages
and pages that need an additional payload. The build selects the current page's preparation and
keeps the native module cache. Fully prepared calls need no additional locale request or Promise
wrapper. Shared preparation stays independent of page components. No application or runtime
policy changes are required. Unknown source/chunk ownership is diagnosed before taking a
prepared fast path.

Vite 7 chunks without a facade identity can now match one planned deferred module through their
contained module IDs. Ambiguous merged boundaries still fail instead of combining message sets.

## Request cookie readers

Update `@antepodeum/linguini-web` to avoid raw Cookie reads in `createWebI18n().resolveRequest`
when `input.getCookie` supplies the framework cookie API. An absent framework cookie remains
authoritative. Ordinary requests now read each distinct header bag at most once for Cookie;
explicit cookie/header overrides retain precedence. No application changes are required.

## Regional and default-content locale normalization

Regenerate output to normalize pinned regional and default-content tags that were previously
missing from the lookup. For example, `normalizeLocale("ar-EG")` now returns declared `"ar"`,
and `normalizeLocale("en-US")` returns declared `"en"`. Explicit declared spellings retain
precedence; `isLocale` still accepts only exact configured identities. Unknown inputs still
return `undefined`, with no implicit base fallback in normalization.

The shared CLDR candidate inventory now includes all 766 source locales and 355 default-content
locales, alongside the supplemental candidates. Its sorted union grows from 8,460 to 9,082 tags.
Rust callers iterating `locale_resolution_candidates()` therefore see additional pinned tags;
function signatures and fallback policy are unchanged.

## Reusing active deferred message sets

Rebuild the SvelteKit adapter and application together. The adapter now checks larger
message sets separately for each page, including actions shared by multiple pages.
The internal loader receives candidate directories keyed by route. No application
configuration changes are required.

## Call-site-selected deferred messages

Rebuild with the updated SvelteKit adapter to support finite action imports from the same leaf
module with different remaining message sets. Each call prepares its selected closure; calls
whose messages are guaranteed by their page/parent imports emit no additional locale asset. Native imports, module
initialization, shared state, and source maps are preserved. No TOML or runtime-policy changes
are required. Splits with conflicting paths to the same selection or opaque emitted export
use remain diagnosed.

Custom framework adapters keep the existing rejection unless they opt in with
`compilePageBundles(context,pages,{deferredVariants:true})` and consume the optional
`deferredVariants` records alongside `deferred`. Each variant declares selected `exports` and
locale `payloads`; empty payload records need no wrapper. `analyzeDeferredImports` exposes
positioned finite export demand for linking, and opaque consumption must fail instead of
combining closures. The new metadata stays in the build and adds no client variant dispatcher.

## Page asset manifest lookup

Rebuild SvelteKit output with the updated adapter to preserve isolated route/locale dictionaries
in the emitted server manifest. Unknown route or locale names, including inherited object names,
now return no page payload. Public helper signatures, asset URLs, and application configuration
are unchanged; no runtime migration is required.

## Canonical locale guards

Regenerate to reject inherited object names such as `constructor` and `__proto__` during locale
resolution. Unknown values retain the base-locale fallback in JavaScript provider/preparation calls.
`isLocale` now returns true only for an exact configured identity, matching its `Locale` type
predicate. For aliases or case variants, use `normalizeLocale(value)` and check its result against
`undefined`; for example, `normalizeLocale("en-AU")` can return `"en"` while `isLocale("en-AU")`
is false when only `"en"` and `"fr"` are configured. No adapter configuration changes are required.

## Checked JavaScript catalog types

Generated project entries now reference the schema-owned message contract in JSDoc, matching
their declarations. Checked JavaScript consumers can no longer assign catalog namespaces,
message callables, or nested values; these properties were already readonly in `.d.ts` output.
Regenerate and remove such assignments if your project consumes JSDoc directly. Runtime catalog
construction and execution are unchanged; no application configuration changes are required.

## Native declaration source maps

Regeneration now adds `.d.ts.map` companions and map trailers for locale namespaces/barrels,
project entries, and thin Svelte bindings when maps are enabled. Public namespace type aliases
also retain the original enum/alias documentation. Message, nested-member, and type-alias
positions point to their schema definitions. The TypeScript integration delivers and rebases
these companions for ordinary, referenced, and declaration-only outputs; `allowJs` remains
unnecessary. No runtime JavaScript or application configuration changes are required.

## Source-selectable ISO week dates

`@date(calendar = iso8601)` now selects ISO week rules while retaining Gregorian display
patterns, symbols, and calendar-year arithmetic. Four-day first weeks default to Monday;
valid locale `fw` and `rg` overrides still take precedence for the first weekday. Existing
Gregorian/default locale-extension behavior is preserved. Use an updated compiler before
selecting the new calendar; generated output needs no adapter or policy changes.

The CLDR Rust API adds `compiled_week_data_for_calendar(locale, calendar)` for an explicit
calendar preference, reusing locale override validation and precedence. `DatePatternPlan`
adds `week: Option<GregorianWeekYearPlan>` for selected `Y`/`w`/`W` rules. Direct Rust struct
literals must initialize this field; prefer `DatePatternPlan::new` or `for_request` to resolve
it from validated calendar data. This is a prerelease Rust source compatibility change.

## Source-selectable engineering notation

`@number(style = engineering)` now compiles exponent groups of three from the locale's
scientific data. English `12345.678` renders `12.345678E3`. The locale's affixes, symbols, and
digit requirements remain; engineering supplies an exponent for Lao/Sinhala patterns that
omit it. Existing scientific/decimal/percent behavior is unchanged. Use an updated native
compiler before selecting the new style; no adapter or application-policy changes are needed.

## Narrow currency symbols

`@currency(code = CAD, display = narrowSymbol)` now selects the locale's pinned narrow
symbol; English `1234.5` renders `$1,234.50`. Missing narrow symbols retain the standard
symbol. Existing symbol/code output, accounting, and cash precision remain unchanged. Use
an updated compiler before selecting this value. The native CLDR API adds
`compiled_currency_narrow_symbol`; existing signatures and application policy are unchanged.

## Shared resolved date formatters

Regeneration also shares implementations for equal complete date plans, including year-week
and month-week plans. Runtime helpers can share function identity through ESM aliases;
standalone output uses local aliases. Internal helper `name` values can use the canonical binding.
Different selected week rules remain distinct, including
mixed Gregorian/ISO requests. Each call still evaluates its input and reads supplied
Date getters independently. Public message signatures and wrapper identity are unchanged.
No application configuration changes are required.

## Shared resolved numeric formatters

Regeneration shares implementations for equal complete numeric plans within each locale.
Runtime modules expose equivalent helper names through ESM aliases; standalone code retains
local aliases where callers need them. Internal helpers can share function identity. Public
message signatures, checked helper inputs, and each call's input conversion and exceptions
remain intact. Locale affixes, accounting, and distinct cash precision still distinguish plans.

## Decimal suffixes for plural fractions

Regeneration specializes fraction operands used exclusively with decimal moduli. Latvian,
Macedonian, and Serbian classifiers avoid full fraction integer construction; full nonzero
and digit-count tests retain their meaning. Mixed whole-value/non-decimal-modulo rules keep
their precision requirements. The common planner adds `operand_tail_digits`; its existing
`integer_tail_digits` API is unchanged. No application source changes are required.

The decision planner also separates zero-only whole-fraction tests when they coexist with
decimal moduli. Icelandic retains its whole-fraction zero distinction through significant
fraction length while its modulo tests use an exact numeric suffix. Other mixed full-value
and non-decimal-modulo requirements remain unchanged. Regenerate to receive this optimization.

## Bounded plural fraction comparisons

Regeneration also removes unnecessary `BigInt` construction for safely bounded `f` and `t`
comparisons. Native numeric inputs, canonical decimal/compact strings, visible zeros, limits,
coercion order, and errors keep their existing behavior. No source or adapter changes are required.
Rust backends can query `PluralRequirements::operand_comparison_bound`; `n`/`i` share their
integer storage, while the two fraction operands have independent bounds. The earlier
`integer_comparison_bound` query remains available.

## Bounded plural integer comparisons

Regeneration removes unnecessary `BigInt` construction when all selected `n`/`i` comparisons
have safely representable fixed endpoints and no integer modulus. Public category strings,
input validation/limits, and accepted `bigint` inputs remain unchanged. No source changes are
required. Rust backends can reuse the additive `PluralRequirements::integer_comparison_bound`
query; each backend must prove its representation preserves comparisons beyond that bound.

## Promise callback message demand

Rebuild application bundles to prune unused messages from static namespace reads in callbacks
such as `import('./action').then(module => module.render())`. Literal computed keys and templates
without substitutions now retain the same finite demand. Callbacks with no parameters omit
unused message exports, while preserving the imported module's initialization and its own
message dependencies. Pure ignored namespaces produce no empty localization asset.
This changes build-time analysis; application preload code is preserved. Escapes, dynamic keys, and modules exporting `then`
retain their declared namespace. A function callback that reads the namespace through its own
`arguments` now produces an explicit diagnostic; use its named parameter instead.

## Callable root `then` messages

The ECMAScript project validator now rejects a selected parameterized root message named
`then`. It previously produced a catalog that could hang during `prepareLinguini()` or a
locale's dynamic import because JavaScript treats a callable `then` as a Promise callback.
Place that message in a namespace, for example `status.then`. Plain text `then` values,
namespaces named `then`, and messages excluded by tree shaking remain supported.

## Direct message argument records

Regenerate shared and message artifacts together. Ordinary message functions now import
`namedMessageArgs` and read positional values directly, avoiding rest/result-array construction.
Public positional/named overloads, zero function arity, eager property reads, and validation
remain unchanged. Nested arrows retain their array adapter and function shape. Direct
`normalizeMessageArgs` callers keep the existing mutable/readonly array contract.
Those helper signatures now share one description across JSDoc and declarations; this
refactor preserves generated bytes and requires no further migration.

## TypeScript watch configuration delivery

Watch and solution-watch now poll configuration and generated declarations on the TypeScript
compiler side as well as the native side. Extended-config changes such as `outDir` therefore
reach both emitters when filesystem notifications are lost. Solution-watch forces one public
solution build per configuration-content revision so incremental caches cannot retain an old
output layout. Application source watch options and message-only incremental behavior remain
unchanged. No application configuration changes are required.

## Equivalent currency request identities

Regeneration now shares currency formatters across case variants of an accepted code and
explicit `accounting = false`. Public output text and input evaluation remain unchanged;
no source changes are required. Accounting, display, and cash requests with genuinely different
plans remain separate. Rust backend consumers should treat `FormatterRequest` keys as canonical
identities rather than preserving source option spelling.

## Cash currency requests

`@currency(code = CHF, usage = cash)` selects pinned cash precision and rounding during
compilation. `usage = standard` and omitted usage preserve existing output. Regenerate to use
cash formatting; no adapter configuration changes are required. Rust backend authors can use
`NumberFormatPlan::currency_with_usage`; existing currency constructors retain standard behavior.
Cash DKK retains the pinned two fraction digits, including `1.50` rather than ICU's default
one-digit cash display. Unsupported usage values fail source validation.

## Enum-alias form properties

Enum-valued form properties now resolve alias chains before function/form argument checks.
Programs such as `Pronoun(fruit.Tone)`, where `Tone` aliases the expected `Gender` enum,
no longer fail with a spurious type mismatch. Inherited forms and inline captures use the same
resolved type. String arguments still fail those checks. This corrects validation; the
source syntax, public signatures, and generated enum representation are unchanged.

## SvelteKit navigation state types

`createControls(...).setLocale(locale, { state })` now checks `state` against the application's
`App.PageState`, matching SvelteKit navigation. Correct invalid state values or application
field declarations. The option remains optional. This changes declarations only; emitted
JavaScript and navigation behavior are unchanged.

## SvelteKit cookie lifecycle

`createHandle(web)` owns framework cookie persistence through `event.cookies`; the
`persistCookie` option is a boolean and `false` disables normal hook writes. Configure optional
switch endpoints with `switchRoute: routeOptions`. Remove manual persistence callbacks and
`switchHandler` wiring from the interim API.

Cookie changes made by earlier hooks are now visible to locale resolution. Writes happen before
`resolve`, so route loads see the selected cookie and Kit emits it once. Canonical and switch
redirects use SvelteKit's redirect lifecycle, including data requests. Web policy, route matching,
and return-target safety remain shared; cookie serialization and request mutation belong to Kit.

## Component expression boundaries

Component interpolation, attribute, and script expressions now retain separate analysis
boundaries. Existing parameterless message references beside arrow handlers or other expressions
build without a false call-arity error. Regenerate native manifests; no source changes are required.

## Scoped plural category demand

`compile_message_module` now removes unobserved plural predicates from its private classifier,
combining every consumer in the message closure first. Public results, accepted inputs, errors,
and call signatures are unchanged. No application changes are required. Rust backend authors
can reuse `plural_category_demand`, `PluralCategoryDemand::merge`, and
`PluralDecisionPlan::for_category_demand` from `linguini-codegen`; the supplied IR must contain
every consumer of the resulting classifier.

Regenerate standalone messages and page payloads to specialize explicit `Plural(count)`
calls used as function selectors. A selector with only a `one` branch and a fallback
can now omit the other numeric categories. Public category strings are unchanged.
Rebuild private functions and their callers together. A function taking one unnamed
`Plural` selector can now receive a category computed by its caller, allowing multiple
selectors to reuse a single classification of the same message parameter.
Regeneration can also move an initial plural conversion into the message that calls
a multi-argument function and a form. Rebuild the message with its locale runtime to
pick up the additional classifier import.

New native Vite artifacts also carry compiler-owned category demand and reachable classifier
variants. Rebuild generated output to enable selection of one shared classifier per page/locale
closure, including lazy payloads. Older prebuilt manifests remain usable with full classifiers.
Routing, application configuration, public category results, and physical module signatures are
unchanged. Projects without plural usage omit the optional `plural_runtimes` manifest field,
retaining the legacy manifest shape; consumers may continue accepting an empty object too.
The Rust SDK exposes `compile_plural_runtime_variants` for bundler artifact planners.
Regeneration also removes numeric category predicates when every branch has the same decoded
literal result, even when those literals have different source spans. Validation and coercion
remain observable. This applies to private standalone and selected page classifiers; public
classifiers and dispatches without a fallback retain their behavior.

## Supplemental day-period inheritance

Flexible day periods now inherit supplemental rules through structural language parents.
Regenerate output for script variants such as `zh-TW` and `sr-Latn`: main-locale inheritance
could previously lose the language rules and substitute AM/PM. Traditional Chinese now selects
its localized night/morning/afternoon periods, retaining the documented optional midnight point.
No runtime CLDR resolver is added. Rust SDK exhaustive matches on `LocaleFallbackComponent`
must handle the new `DayPeriods` variant.

## Plural fraction presence

Regenerated plural classifiers test the existing digit suffix directly when `n` only needs to
know whether a fractional value is nonzero. They no longer allocate its expanded zero prefix
or scan an empty fraction for integer input. Operands that require actual fraction digits
retain them. Public categories, numeric/compact inputs, validation, and coercion behavior are
unchanged; no application changes are required.

## Japanese date requests

`@date(calendar = japanese)` now supports pinned styles and matched skeletons, including
Japanese era names and exact within-year boundaries. Regenerate application output to use it.
Native previews share the same year/era and first-year rules. Existing calendar output remains
unchanged. Time-only Japanese requests omit era/year machinery; multiple date requests share
one compiled era classifier. Non-Gregorian count-dependent weeks and selectable zones remain
unsupported.

For Rust backend authors, `CalendarYearPlan` becomes an enum with `Linear { offset, single_era }`
and `Japanese` variants. Replace field access with pattern matching or `single_era()` /
`signed_year()`. `year` and `era` now receive Gregorian `(year, month, day)`; era IDs are `u16`.
`DateFieldSymbols` gains `first_year`, and Japanese era `names` are indexed by the pinned era ID.
The shared date plan resolves algorithmic first-year widths before backend rendering.

## Buddhist and ROC date requests

`@date` and schema date annotations accept `calendar = buddhist` or `calendar = roc`
with styles or skeletons. Omitted calendars retain Gregorian output; explicit `gregory` and
`gregorian` share that default implementation. Regenerate output to enable the new requests.
Calendar patterns, symbols, offsets, and era choices resolve during compilation; no runtime
calendar table, option object, or pattern parser is added. Buddhist years preserve their sign
and zero; ROC eras change at Gregorian 1912-01-01. Week-year `Y` remains Gregorian.
Worded week families are covered in [the week-wording migration](#worded-weeks-for-selected-calendars).
Japanese requests are covered above.
Application date inputs and UTC interpretation retain their behavior.

Rust backend authors can use `CalendarYearPlan`, `date_request_calendar`, and
`DatePatternPlan::for_request`. `DatePatternPlan` gains `calendar_year`; literal-choice merging
requires matching year plans. Exhaustive `DatePatternError` matches must handle
`UnsupportedCalendar` and the added `calendar` field on `MissingSkeleton`. Use the request
constructor to normalize Gregorian aliases and date-only medium requests.

## Date skeleton widths

Regenerate output to use year-width variants such as `@date(skeleton = yyMd)` or
`yyyyMMMd`. The compiler selects an otherwise identical pinned skeleton and adjusts its
year field while preserving locale-specific month/day widths, literals, and grammatical
contexts. Exact skeletons and existing styles retain their output and precedence. No source
changes are required. Regeneration also enables unambiguous same-field numeric/text width
matches such as `yyyyMMdd` and `yMMMMd`. Matching skeleton widths retain locale pattern
overrides; hour/minute/second fields retain locale widths by default.

Combined date/time skeletons such as `yyyyMMddHHmm` can now resolve each part independently
when there is no complete matching record. Compilation joins those patterns with the locale's
short/medium/long/full date-time composition, selected from the requested month/weekday fields.
Narrow months use the short composition. Existing complete matches retain precedence, including
locale overrides; conflicting matches still fail. This adds no runtime lookup or CLDR parsing.

Fractional-second skeletons such as `HmsSSS` and `yyyyMMddHHmmssSSSSS` can also match a
seconds pattern. Regeneration inserts the pinned locale's decimal separator and requested
fraction width during compilation. Fractions truncate or zero-pad the existing millisecond
precision; exact/complete records and existing styles retain precedence. Short zero suffixes
are compiled as literals; signatures, supplied-Date getter/coercion behavior, and output are unchanged.
Standalone fractions such as `SSS` now display just the fractional digits. If minutes
and fractions are both present, regeneration supplies the seconds field when missing.
For example, `HmSSS` can now select a locale's `Hms` pattern.

## Default date request reuse

Regenerate output to share the date-only `@date(style = medium)` implementation with
the omitted date style. Results and call signatures are unchanged; date-plus-time, time-only,
and skeleton requests retain their semantics. No application changes are required.
For Rust backend authors, `FormatterRequest::new` canonicalizes this single-argument default;
multi-argument requests retain all arguments, including invalid combinations for validation.

## Callable form attribute names

Regenerate output for callable enum rows with attributes named `name`, `length`, `caller`,
`arguments`, or `__proto__`. These attributes now work as own data properties instead of
throwing during module loading or invoking an inherited prototype setter. The row remains
callable, attribute initializers retain their order, and public signatures are unchanged.
No source changes are required.

## Canonical runtime artifact paths in the Rust SDK

Manually constructed locale, locale-global, and locale-runtime artifact records must now use
`.js` module paths. Their compilers enforce the canonical output path instead of rewriting a
legacy `.ts` suffix. Prefer artifact descriptors returned by `ValidatedEcmaProject`, which already
use `.js`. This is a prerelease SDK behavior change; invalid runtime paths fail the module model's
path assertion. Application builds and TypeScript consumers retain their APIs and declaration
companions.

## Source-map generation

Source-map generation now resolves source positions incrementally and counts newly emitted lines
without rescanning the existing module. Schema declaration rendering also indexes origins once
and tracks each scope's emitted lines incrementally, preserving the last override's provenance.
JavaScript, declarations, map contents, and public APIs retain their existing behavior; no
application changes are required.

## Native fractional plural inputs

Regenerated classifiers whose shared rules require zero visible fractional digits return
`other` directly for finite native fractional numbers. Canonical string inputs still preserve
visible digits, and invalid inputs retain their errors. Public APIs and application configuration
are unchanged; no application changes are required.

## Scientific formatter plans

Regenerated scientific formatters use a single normalized mantissa/exponent record. Input
representations, sign handling, rounding, localized symbols, and public signatures are unchanged.
This removes an intermediate result wrapper.

Rust `NumberPatternPart` literals must initialize `max_integer_digits: Option<u8>`. Use `None`
for ordinary decimal and explicit significant-digit patterns, and `Some(width)` for fixed-digit
scientific patterns, counting required and optional integer placeholders. `NumberScientificPlan`
literals must also initialize `integer_digits`, `exponent_step`, and `precision`; prefer
`NumberFormatPlan::new`, which derives these choices. These are prerelease Rust source changes.

Scientific lowering now preserves fixed mantissa widths and engineering exponent groups.
For `12345`, `000.00E0` produces `123.45E2`, and `##0.00E0` produces `12.3E3`. Patterns with
unlimited precision retain their digits. Quantum rounding that changes magnitude reevaluates
the original input at the new exponent, fixing outputs such as `000.7E0` with `999.95`.
Native numeric previews share these plans and also support compiled significant precision,
decimal scaling, and padding. Source-level number formatter options retain their existing surface.

Regenerated significant rounding and padding helpers omit repeated leading-digit scans when all
their callers supply normalized scientific mantissas. Ordinary callers retain general rounding
and input-expansion checks. Formatted results, accepted inputs, and public APIs are unchanged;
no application changes are required.
Fixed significant scientific requests also retain required fraction zeros directly instead of
trimming and padding them again; engineering carries preserve the selected total digit count.

## Native date type annotations

Generated native date annotations now use `globalThis.Date`, preserving native `Date` arguments
when a source type also exports as `Date`. No application changes are required; public source
type exports and accepted date representations retain their meaning. Checked JavaScript and
declaration consumers now agree with executed ordinary, physical, and standalone output.

## Reused digit localization

Regenerate output to reuse digit-replacement functions across number, currency, and date
formatters. Formatting no longer creates a replacement function on each numeric call.
Accepted inputs, formatted text, and public signatures are unchanged.

## Visible decimal separators in Rust formatter models

`linguini_cldr::NumberPatternPart` and `linguini_codegen::NumberFormatPlan` now include
`decimal_separator_always: bool`. Rust code constructing either struct directly must initialize
this field; use `false` to retain prior behavior. `NumberFormatPlan::new` derives it from the
selected pattern. This is a Rust source compatibility change in the prerelease SDK.

The offline CLDR compiler retains trailing decimal separators such as `0.`. Native fraction
previews and generated number/currency/scientific functions honor the flag even when rounding
leaves no fractional digits. ECMAScript templates select direct concatenation at build time.
Application configuration, JavaScript inputs, and existing pinned message output are unchanged.

## Typed numeric affixes in the Rust SDK

`NumberPatternPart.prefix` and `.suffix` now use `linguini_cldr::NumberAffix`. Construct ordinary
text with `NumberAffix::Literal(text)` and a currency substitution with
`NumberAffix::CurrencySymbol`. Compose mixed affixes with `NumberAffix::Parts` containing
`NumberAffixPart::Literal(text)` and `NumberAffixPart::CurrencySymbol` entries. This is a
prerelease Rust source compatibility change; the `NumberFormatPlan::new` signature is unchanged.

Currency expansion preserves literal `¤` characters, including quoted CLDR text, and replaces
only explicit slots. Native previews and generated formatters share the resolved affixes.
Both affix enums now also include `CurrencyCode`, representing an unquoted `¤¤` marker.
Rust consumers with exhaustive matches must handle that variant. Use
`NumberFormatPlan::new_with_currency_code` for custom code-bearing patterns; provide the symbol
and code separately. The existing `new` signature is unchanged and returns `None` when a code
slot has no code context. Codes must be three ASCII letters and are uppercased during planning.
Exhaustive Rust matches on `NumberAffixPart` must also handle `NarrowCurrencySymbol` for
a five-sign marker. Custom patterns resolve it using the number-data locale and currency code.
JavaScript APIs and application configuration are unchanged.

## Currency letter-boundary patterns

Currency formatters and native previews now select CLDR's `alphaNextToNumber` variant when
available and the symbol's end facing the number is a Unicode letter. English CHF/KWD/CLF
output gains the required non-breaking space. Some pinned alternatives also change symbol
placement, grouping, or accounting style; the complete alternative applies. Symbol selection
and pattern lowering happen during compilation, with no extra generated runtime branch.

Rust `CurrencyFormatData` struct literals must initialize `standard_alpha_next_to_number` and
`accounting_alpha_next_to_number`, both `Option<&'static NumberPattern>`. Set them to `None`
to preserve custom patterns without alternatives. Use `NumberFormatPlan::currency` to share
style, symbol-boundary selection, separators, precision, and rounding with production output.
This is a prerelease Rust source change; formatter arguments and JavaScript APIs are unchanged.

## Optional integer zeros

Advanced numeric patterns with no mandatory integer digit and a required fractional digit now
omit the sole integer zero: `#.0` renders `.5` and `-.0` for `0.5` and negative zero. `0.0`
continues to render `0.5`, and `#.##` keeps its leading zero. Rounding carry retains a nonzero
integer. Native fraction previews and generated formatters share this decision through
`NumberFormatPlan::can_omit_integer_zero`; the Rust method is additive.

The offline compiler now accepts ordinary leading-decimal and leading-grouping patterns.
`.##` compiles with one required fraction digit; `,##0` selects grouping width three. Quoted
prefix punctuation keeps its literal meaning. These forms previously failed compilation.
Fraction-only scientific mantissas now compile too: `.00E0` formats `12345` as `.12E5`, while
`.##E0` permits optional fractional digits. Quantum carries use the same original-input
rerounding contract as other scientific layouts. Rust SDK consumers inspecting
`NumberScientificPlan::integer_digits` must handle zero as a fraction-only layout. Bare `.E0`
selects unlimited precision with a visible decimal separator. Application configuration and
JavaScript signatures are unchanged.

## Numeric padding

Padded number and currency output retains its existing Unicode width and placement. Regenerate
output to use specialized width calculations without constructing a character array; no API or
configuration changes are required.

## Number styles

Regenerated scaled formatters reuse the input parser's normalized fraction instead of trimming
it again. Results, input limits, signatures, and coercion behavior are unchanged; no application
changes are required.

Use `@number(style = percent)` for ratios: English `0.125` renders as `13%` under the
existing half-up rounding rule and pinned percent precision. Formatting retains locale-specific
percent placement, spacing, grouping, and digits; expansion limits also apply after scaling.

Use `@number(style = scientific)` for the pinned standard scientific form: English `1234.5`
renders as `1.2345E3`. The usual `#E0` pattern retains mantissa precision. Localized exponent
symbols/signs/digits and pinned exceptions, including brackets or exponent omission, are preserved.

Aliases, native previews, and SSR support these annotations. Existing `@number` output is
unchanged, and explicit `@number(style = decimal)` shares that default implementation.
Unknown styles/options fail validation.

Rust SDK: `NumberFormatData` now requires a `scientific_pattern` field. Update external struct
literals with the selected scientific pattern, or obtain a complete record through
`compiled_number_formatting`. `NumberFormatPlan::number(locale, "scientific")` resolves the
standard plan. Existing decimal and percent fields retain their values.

## Currency code display

Use `@currency(code = USD, display = code)` to render an ISO code with the locale's
currency pattern and currency-specific precision. English `1.005` becomes `USD 1.01`;
`accounting = true` retains accounting negatives. Aliases, nested calls, inline bindings,
previews, and SSR support the same annotation. Explicit `display = symbol` shares the
existing default implementation. Other display values fail validation.

Rust SDK callers can use `NumberFormatPlan::currency_with_display`; the existing `currency`
constructor retains localized-symbol behavior.

## Shared ISO date parsing

Generated date formatters now recognize ISO input and its timezone in one pass, reducing their
shared helper code. Accepted date strings, timezone-free UTC interpretation, numeric inputs,
supplied Date objects, validation errors, and formatter APIs retain their existing behavior.
No application changes are required.
The retired `createUTCDate` helper no longer reserves a private binding: accepted SDK IR
functions retain that name. Source naming rules and public exports remain unchanged.

## Native wide rounding increments

Native numeric previews now accept compiled decimal rounding increments beyond the former
65,535 bound, matching generated JavaScript. Small increments retain their integer arithmetic;
larger increments use exact decimal arithmetic and the shared half-way threshold. Significant
precision ignores an inactive fraction increment. Existing malformed-plan and input-size errors
remain enforced. No application configuration or generated API changes are required.

## Vite 5 projects without a package name

Page-demand analysis supports projects whose `package.json` omits `name`, including
programmatic Vite 5 builds. Application bundle naming follows the existing Vite configuration.

## Runtime link scheduling and cleanup

Runtime link localization skips text additions and coalesces duplicate mutation records.
Only newly queued subtrees contribute to its overflow fallback, avoiding unrelated document
scans. Public APIs and locale policy are unchanged; no application changes are required.

Destroyed runtime link handles now ignore `refresh()` and repeated `destroy()` calls without
accessing browser globals. No API or configuration changes are required.

## Offline CLDR number-pattern validation

CLDR updates now reject padding inside an affix or numeric skeleton. Padding escapes preserve
their literal character, and rounding digits 1–9 count toward mandatory digit widths. Current
pinned data and generated application output are unchanged; no application changes are required.

Leading `#` placeholders before the first `@` now affect grouping without increasing significant
precision. For example, `#,#@#` compiles to one–two significant digits. The offline compiler rejects
invalid digit order, empty integer groups, and grouping in scientific mantissas. Mixed significant
and fixed decimal syntax is explicitly unsupported. These checks add no application runtime code.

Trailing plus signs now compile as localized affixes, including after scientific exponents, and
an empty negative subpattern after a final `;` uses the implicit negative form. Affix text must
quote numeric pattern characters such as digits, `#`, `@`, `.` and `,`. Unsupported leading decimal
or grouping forms now fail instead of becoming literal prefixes. Pinned application output is
unchanged; these corrections belong to the offline CLDR compiler.

## Shared project locale matching

The project locale matcher now lives in `linguini_cldr::ProjectLocalePlan`. The existing
`linguini_codegen::ProjectLocalePlan` keeps its Rust type and method signatures through a thin
facade over the same implementation. Locale precedence and generated output are unchanged.
Source tools can use the neutral CLDR service without depending on code generation.

## Inherited source globals in native projects

Native `check`, `build`, and `generate` accept form, enum, function, and variable references
supplied by declared CLDR parents or the project base. Redeclaring these globals in every locale
is unnecessary. Nearer declarations still replace whole definitions, and missing-translation
warnings plus `--deny-warnings` retain their existing meaning.

Rust loaders can provide ordered fallback ASTs through
`SchemaDatabase::analyze_locale_with_fallbacks`. It checks only the current source; analyze each
fallback source independently too. Qualify source IR against composed relative declarations with
`qualify_locale_module_in_context`, then retain the established guarded merge. Original source
identities remain available for diagnostics, dependency manifests, and source maps. Existing
single-source analysis and qualification APIs remain available.

Native and in-memory editor hosts now derive the same declared fallback chain from project
configuration. Validation includes inherited globals within the current namespace, including
unsaved fallback edits, closing a buffer, and configuration changes. Missing-translation
warnings still describe the current locale. The built Node and browser WASM workers share this
behavior. No extension configuration changes are required. Custom Rust hosts can attach an
ordered chain with `LinguiniDocument::with_locale_fallbacks`; standalone documents infer no
implicit base, and ambiguous same-namespace fallback sources are excluded.

Definitions, references, and rename now follow inherited variable/function and locale enum type
ownership through that chain. References from consumers of the same declaration participate
together; nearer overrides and unrelated locales/namespaces retain their own identities. Existing
single-source APIs remain available, and no project or extension configuration change is required.
Rust tools can reuse `inherited_locale_globals` and `locale_navigation` for borrowed effective
globals and current-source occurrences without combining source roots or relying on unique
numeric source IDs. The LSP refuses a rename when an inherited body would acquire a different
binding in another locale. This uses the existing invalid-rename protocol error and leaves all
files untouched; ordinary unambiguous inherited renames remain available. Navigation for typed
form properties remains separate.

## Forwarding classified plural values

Native build and preview validation now accept an existing `Plural` result when a function or
form expects `Plural`, matching the analyzer. This includes explicit `Plural(count)` arguments,
forwarding through named functions, and captured inline values. Classified values remain distinct
from `Number`/`Decimal`; numeric parameters and the numeric-only `Plural(...)` intrinsic still
reject them. No syntax, runtime representation, or public message signature changes are required.

Regenerate messages that use `Plural(count)` several times to reuse the category of a
primitive argument within that call. The first conversion still happens at its original
position. Objects and functions are converted separately at each use.

## Function-call and parameter scope

Regenerate output when using the backend API with unqualified named functions whose names also
appear as message or function parameters. Calls now follow validation's named-function precedence
in dependency selection and emission. Private parameter bindings use readable numeric suffixes
when needed to avoid shadowing; named-object keys and public declaration signatures are unchanged.
Function calls no longer acquire implicit currency/date defaults from a same-named parameter.
Ordinary, standalone, and physical outputs share this resolution. No application changes are required.
Native build/preview qualification now also preserves schema message parameters and same-named
function calls in forwarded, inline, and form scopes. Rust loaders that qualify locale files
separately should use the additive `linguini_ir::qualify_locale_module(locale, schema, namespace)`
with both freshly lowered relative modules, then merge the qualified result. No syntax or
application-call changes are needed.

## Editor identity for named calls

Definitions, references, rename, and semantic highlighting now treat `helper(count)` as a named
function call even inside a function parameter or inline binding named `helper`, matching native
validation and generation. Bare `{helper}` references still belong to the local binding. The
shared semantic walk supplies native and WASM editors; no source or extension changes are required.

## Unnamed form receiver validation

Native `check` and `build` now accept existing unnamed form syntax such as `fruit(count)`.
The analyzer previously looked only for a named function and reported `unknown function`.
It now resolves typed enum receivers, including aliases and named/inline function scopes,
requires a callable implementation for every variant, and checks its one plural argument.
Named functions retain their existing precedence over same-named value bindings.

Tooling that constructs expression metadata can use `FormProperty::callable(span)` to describe
the unnamed plural operation. Invalid calls still fail before generated output changes.
Public message signatures and already accepted generated behavior are unchanged.

## Form attribute demand

Regenerate output to omit unused pure form attributes and their dependencies automatically.
The `tree_shaking` option continues to control message selection. Selection runs before inline
lowering, so excluded messages no longer create unused lifted helpers. The common backend plan
is available through `linguini_codegen::prune_unused_form_attributes`; direct message dependency
closures also contain projected forms and source identities from the retained content.

Public message signatures, property lookup/coercion, callable rows, and eager initializers retain
their behavior. Current form snapshots omit unused fields; historical comparison oracles remain
unchanged. Rebuild to share variant rows across pure attributes used by the same messages
in a locale. Each attribute keeps its named export. Callable and eager forms remain whole.
Update the Vite adapter and rebuild to share those rows across independently selected
messages on a page. Older manifests without `form_tables` retain separate tables.

Backend integrators should render semantic edges with `EcmaSemanticImport::ecmascript_bindings()`.
For form artifacts, `binding` denotes the consumer-local namespace; value functions/variables
retain named imports and locale enums remain type-only. No artifact struct fields or manifest
versions change. Ordinary and standalone form lookup shapes remain unchanged.

## Native numeric preview plans

Native decimal/currency previews now use `linguini-codegen::NumberFormatPlan` for literal
affixes, grouping widths/thresholds, and fraction precision/quantum. Pattern-defined increments
are no longer ignored, while supplemental currency rounding retains precedence. Unsupported
internal plan families and invalid metadata report preview errors rather than producing an
approximation. No formatter options or application APIs change, and generated artifacts remain
unchanged.

## Shared date-pattern planning

Date/time composition now preserves literal `{0}` and `{1}` text inside inserted date and time
patterns. Only placeholders in the composition itself are replaced; CLDR apostrophe quoting
retains its meaning. No application changes are required.

Code generation and native previews now consume the same resolved date-field/symbol and
shared day-period plan from `linguini-codegen`. Missing required symbols are checked alongside
pattern validity. The new `DatePlanError` retains structured symbol errors without changing
existing `DatePatternError` matches. The ECMAScript backend owns target bindings and rendering; native
previews own input evaluation. Source/configuration syntax and generated code, declarations,
and source maps remain unchanged.

## TypeScript watch delivery

`linguini-tsc` now polls known schema, locale, and configuration files through TypeScript's
adaptive priority queues. This removes reliance on delivery from successfully opened filesystem
event watchers; a macOS integration run timed out waiting for a locale text edit. Directory
events still discover source additions/removals. Watch and solution-watch keep declaration-aware
runtime delivery, last valid output on native errors, and explicit disposal. There are no CLI, configuration, generated
artifact, or application API changes, and no application-runtime polling is introduced.

## Native LSP path identity and CI

Native workspace paths now use the same file-URI representation as editor buffers. Windows
canonical verbatim prefixes no longer prevent unsaved buffers from finding their project context.
No client protocol or configuration changes are required. Host parity tests wait for each
versioned diagnostic event with a bounded timeout, preserving invalid-buffer/recovery assertions
under delayed scheduling. Dependency policy allows path-only private/development dependencies,
so unpublished test helpers stay out of registry package manifests. Registry wildcards and
public production path wildcards remain forbidden.

## Native date-time previews

Native `generate` adds noon and offset-bearing date-time cases after the existing date-only Date
sample. Previews normalize the same explicit ISO date-time strings accepted by generated messages
to UTC instead of rejecting them or assuming midnight. Clock fields, display-precision day
periods, year-of-era, and week-year rollover follow the selected compiled request. No generated
JavaScript, declaration, configuration, or application API changes are required.

## Programmatic IR type names

The ECMAScript SDK now emits valid, narrow typing for accepted IR enums and aliases named
`string`, `undefined`, `unknown`, `object`, and other TypeScript type keywords. Previously these
could emit invalid declarations or resolve parameter types to a TypeScript primitive. New safe
type names use a readable reserved prefix, such as `__lgl_type_string`. Imports, references,
short aliases, checked JavaScript, and declarations agree on the name.

Native source case rules, valid existing type names, value exports, and named argument keys
stay intact. This includes contextual names such as `intrinsic`, `type`, and `abstract`; source
names already beginning with the compiler prefix retain their distinct escaped names. Regenerate
SDK output and update imports of newly supported keyword types to their allocated names.
Primitive `TypeModel::String` continues to render `string`; `TypeModel::Named("string")` represents
a named source type and now renders `__lgl_type_string`.

## Custom public plural-function names

Rust callers of `generate_plural_function` can now use names such as `String`, `Number`,
`MAX_PLURAL_DECIMAL_DIGITS`, and `throwInvalidPluralNumber` without shadowing conversions or
redeclaring classifier helpers. Valid public names are preserved through static export aliases.
Invalid identifiers use the same safe-name mapping as other backend exports; `class` maps to
`__lgl_name_636C617373`, and `a.b` maps to `__lgl_name_a$b`.

Normal classifier output, category strings, passthrough categories, numeric parsing, errors,
and project output retain their existing behavior. Regenerate custom-name helpers to receive
the fix; no project configuration changes are needed.

## Public export names and compiler bindings

Regenerate artifacts to fix accepted message or namespace names such as `formatNumber`,
`normalizeMessageArgs`, `String`, and `lgl`. Previously these could redeclare generated helpers
or shadow JavaScript conversion. Public named exports and default-catalog keys retain their
spelling; local bindings now use static export aliases when required. Declarations preserve
positional/named overloads and source enum types, and do not export the private binding names.
Private functions and variables likewise leave standalone helper names available. No source,
configuration, or application import changes are needed.

## Locale variables and runtime globals

Private locale variable bindings now share the runtime-intrinsic protection used by local
functions. For example, `let undefined = Prefix` no longer replaces the numeric helper's
`undefined` sentinel in standalone output; `NaN` and infinities retain ordinary/physical output
behavior. Declaration, reference, aggregate-global export, and semantic-import names agree on
the private binding. Inline inputs retain lexical precedence. Existing source validation,
public message signatures, source properties, and named argument keys remain unchanged.
Regenerate artifacts to receive the correction; no application configuration changes are needed.

## Numeric helper type names

Canonical numeric helpers now use private JSDoc typedefs `__lgl_Numeric` and `__lgl_Decimal`.
The previous `GeneratedNumeric`/`GeneratedDecimal` names could duplicate source enum/alias
imports in a standalone message and make checked JavaScript fail. Source-owned exports and
message parameter types keep their names; executable formatter statements and public
application APIs are unchanged. Regenerate output to update the internal annotations. Compiler
helper typedefs are implementation details, not source types to import from runtime artifacts.

## Source types named Record

Generated checked JavaScript now accepts enums and aliases named `Record`. Previously the
shared argument helper's `Record<string, unknown>` annotation resolved to the source type,
causing TypeScript to report that `Record` was not generic. The helper now uses an anonymous
string-indexed object type. Source type names, public declarations, and runtime behavior remain
unchanged. Regenerate output to replace the annotation; no source or configuration changes
are required. Permanent enum/alias fixtures preserve positive and negative strict-consumer
contracts, including application TypeScript without `allowJs`.

## Private function names and JavaScript intrinsics

Unqualified backend input can contain valid local functions named `String`, `Number`, `Date`,
or other JavaScript intrinsics. These functions now receive collision-safe private bindings.
Previously `fn String(value: Number) { _ => {value} }` could recursively call itself when the
backend emitted JavaScript string conversion. Function declarations, calls, aggregate globals,
and physical semantic imports now agree on the private name. Public message/enum exports,
source properties, and named argument keys retain their spelling. Regenerate artifacts;
application APIs and configuration do not change. This correction covers local function
bindings; other declaration roles remain part of the broader identifier audit.

## Unicode first-weekday preferences

Gregorian `Y` and `yw` requests now honor valid `fw` locale keywords, such as
`en-GB-u-fw-sun`. Previously this locale silently retained Monday and could format the wrong
week/year near boundaries. Resolution uses the shared BCP 47 parser and retains the territory's
minimum-days rule. Invalid keyword types are ignored; text in private use or other extensions
cannot act as an override. Regenerate output to receive the corrected constants. Equivalent
weekday preferences produce identical formatter code, with no runtime locale parsing or extra
branches. Native previews and ordinary/physical generated modules use the same policy.
Week preferences now also honor regular region overrides (`rg`), regular subdivisions (`sd`)
and ISO week settings (`ca-iso8601`) for `Y`, `yw`, and `MMMMW`. For example,
`en-US-u-rg-gbzzzz` and `en-u-sd-gbeng` use GB's Monday/four-day convention, while an explicit
`en-US` region takes precedence over `sd-gbeng`. ISO weeks keep a four-day minimum even if
`fw` or `rg` changes their first weekday. The shared canonicalizer now applies the 147 pinned
subdivision aliases to `rg` and `sd`, including two-letter replacements suffixed with `zzzz`;
`rg` also accepts regular subdivisions. Invalid canonical preference values are ignored.
The pinned subdivision validity registry also recognizes obsolete `sd` IDs without replacement
metadata, such as `sd-gbgbn`; the same obsolete ID remains invalid as an `rg` value. Unmatched
likely regions now use the world week convention rather than the locale matcher's `und`
fallback. Regenerate artifacts to receive the corrected constants; no configuration or runtime
adapter changes are needed. Equivalent preferences retain identical formatter code.

## Constant week wording without cardinal records

Week-date requests now work for locales such as Sanskrit (`sa`), Chakma (`ccp`), Afar (`aa`),
and Latin (`la`) when the pinned count variants compile to the same pattern. Previously both
`yw` and `MMMMW` failed because these locales lack an explicit cardinal-rule record, despite
needing no plural choice. The shared planner proves variant equality before omitting that
requirement and emits one unconditional pattern.

Differing variants and missing fallback records still fail. Explicit `Plural(...)`, plural
selectors, and plural forms retain their existing missing-data errors. Native previews,
ordinary modules, physical modules, and standalone SDK output share this policy. Regenerate
artifacts; no application configuration or imports need changing.

## Gregorian month/week formatting

Use `@date(skeleton = MMMMW)` for the pinned Gregorian month/week family. The shared
`WeekDatePlan::for_skeleton` compiles reachable count-specific wording and month symbols, and
native previews use `GregorianWeekYearPlan::month_week_number`. An incomplete first week may
be zero; a final week stays in its calendar month. This corrects the earlier missing-skeleton
rejection without a runtime CLDR interpreter, year arithmetic, or new configuration.

Schema defaults, function forwarding, named/positional calls, and ordinary/physical output use
this policy. Existing static date/year-week output, declarations, and maps keep their snapshots.
Regenerate artifacts to use the request. Pinned calendar/week data remains required; cardinal
rules are required when count-dependent wording differs.

## Gregorian year/week formatting

Use `@date(skeleton = yw)` for the pinned Gregorian year/week format. Generation now resolves
its count-specific CLDR patterns, week number, week-based year, and locale wording during builds.
No application category selection or runtime CLDR parser is needed. The request works in schema
defaults, named functions, native previews, ordinary output, and physical message modules. Existing
static date output, declarations, and source maps retain their snapshots. Month weeks are now
covered separately below; other calendars, closest-match skeletons, and selectable non-UTC zones
remain open.

Rust backends can consume `WeekDatePlan`, `IntegerPluralPlan`, and `DateLiteralChoice` from
`linguini-codegen`; ECMAScript syntax stays in canonical templates. Public existing Rust types
and error variants remain compatible. Regenerate output to use the new request.

## Native numeric Date previews

Native `generate` now appends epoch-millisecond inputs `0` and `-1` to Date samples. Preview
arguments retain their input kind through aliases, named/forwarded functions, callable forms,
and inline captures. Numeric timestamps follow JavaScript's millisecond truncation and finite
Date range; ISO strings keep their existing validation, so the string `"0"` remains invalid.
Formatter results become strings before subsequent calls or formatters. Date errors now describe
an invalid date value rather than restricting the diagnostic to `YYYY-MM-DD`. Generated runtime,
declaration, and source-map output is unchanged. Native Date-object samples remain open.

## Constant plural classifiers

Regeneration specializes classifiers whose compiled numeric result is constant, such as Japanese
and Chinese. Finite native numbers bypass decimal parsing; category-name inputs, canonical
strings, bigints, caller coercion, and invalid-input errors retain their behavior. There are no
source, configuration, or application API changes.

## Shared native project loading and locale fallback

Native `build` and `generate` now share source loading, namespace qualification, guarded fallback
composition, and semantic IR validation. Previews inherit declared CLDR parents before the
project base: `en-AU` can use declared `en-001` messages. Invalid nested formatter options are
rejected during preview preparation too.

Regenerate projects declaring canonical siblings such as `he-IL` and `iw-IL`: each exact declared
spelling follows its own parent chain before the base. A sibling spelling no longer fills missing
messages ahead of that parent. Physical and standalone message compilation also prefer the
exact declared spelling; physical plural imports use that locale runtime's helper bindings.
Canonical metadata tags, application APIs, and configuration are unchanged.

## Native preview enum aliases

Native `generate` previews resolve enum aliases before selecting a form implementation, matching
generated code. Properties, callable plural forms, and named payload forwarding through an alias
no longer report a missing alias-named implementation. Source syntax and generated artifacts are
unchanged.

## Native preview formatting scopes

Native `generate` output now uses the same default-formatting and inline-capture lowering as
code generation. Plain numeric, currency-alias, and Date payloads inside named functions no
longer receive unintended display formatting. Schema defaults still apply at message display
sites and survive inline bindings/captures. Alias cycles remain errors. Generated JavaScript,
declarations, and maps are unchanged.

## Formatted function inputs

Regenerate output to preserve explicit formatters inside call arguments and inline payloads.
Previously those annotations could be silently ignored, rendering `1234.5` instead of English
`1,234.5`. Formatted inputs have type `String`; payload signatures must accept that result.
Native validation now checks nested names/options/input types before output changes, and preview
rendering follows the same explicit formatting. Inputs retain left-to-right, eager, single
execution, including unused inline payloads. Forwarding a value without an explicit formatter
retains its existing behavior. Backend planning reuses `expression_value_type` for scoped results.

## Shared source provenance

Backend authors can use `linguini_codegen::semantic_symbol_span` and
`semantic_symbol_source_ids` for effective locale declarations and their nested source identities.
Dependency slices and ECMAScript semantic artifacts now reuse one traversal. Generated code,
declarations, source maps, and application APIs remain unchanged.

## Shared dispatch planning

Backend authors can reuse `linguini_codegen::form_dispatch_plan` and `function_dispatch_plan`
with build-time selector/text projections. The common crate owns branch traversal, fallback
precedence, and grouping projected results; ECMAScript retains syntax and rendering. Function
selector indices refer to the complete parameter list, excluding named payloads from dispatch
depth. Generated code, declarations, maps, and application APIs are unchanged.

## Shared namespace planning

Backend authors can reuse `select_schema_paths`, `locale_module_for_schema`, `namespace_module`,
`root_module`, `top_level_message_namespaces`, and the nested `MessageTree` from
`linguini-codegen`. ECMAScript generation delegates those semantic operations to the common
crate. Generated code, declarations, maps, and application configuration remain unchanged.
Empty schema groups continue reserving namespaces without creating runtime values or extra modules.

## Shared number-format planning

Backend authors can reuse `linguini_codegen::NumberFormatPlan` and its affix/grouping/scientific
models to resolve selected CLDR number patterns. ECMAScript generation now projects this typed
plan into its existing templates, keeping syntax and helper naming in the backend. Generated
JavaScript, declarations, maps, and application configuration remain unchanged.

## Unchanged fraction rounding

Regenerate number/currency output to reuse canonical decimal digits when unit rounding leaves
them unchanged. Required fraction padding now belongs to the formatter; optional fraction
trimming is skipped for unchanged canonical input. Visible precision, ties, carries, rounding
increments, significant/scientific behavior, negative zero, and input limits remain unchanged.
Message and formatter APIs require no application changes.

## Shared locale fallback composition

Backend authors can use `linguini_codegen::compose_locale_modules` with locale modules ordered
from base to highest priority. It preserves whole-declaration replacement, declaration order,
source identities, and override history; the caller validates the composed locale against its
schema. ECMAScript generation now reuses this implementation. Application configuration,
generated output, declarations, and source maps are unchanged.

## Removed branch-table helper

Regenerate output: generated `shared.js` and its declarations no longer export `selectBranch`.
Rebuilding also reduces a single accepted key without a default to one conditional. An unknown
key still raises the same error after one evaluation of the selector. Applications
should call generated messages/forms/functions instead of importing this obsolete implementation
helper. Literal translation text containing `selectBranch(` no longer creates a false shared
runtime import in physical message or semantic modules. Named-argument normalization is unchanged.

## Shared project locale planning

Backend authors can reuse `linguini_codegen::ProjectLocalePlan` for project locale fallback
matching and finite resolution-table construction. ECMAScript generation now consumes that
shared model. Declared names, alias precedence, fallback order, generated code, declarations,
and source maps retain their existing behavior; applications need no configuration changes.

## Currency-specific separators

Regenerate currency output to honor the selected numbering system's `currencyDecimal` and
`currencyGroup` overrides. Austrian German currency now groups with `.`, and Swiss French
currency uses `.` for decimals; ordinary number formatting retains its own symbols. The native
preview follows the same selection. Missing overrides resolve to ordinary decimal/group symbols
during CLDR compilation, without runtime option handling.

Rust callers constructing `CurrencyFormatData` must supply its resolved `decimal_symbol` and
`group_symbol`. Compiled currency lookups supply both automatically.

## Compiled scientific symbols

Rust callers constructing `NumberFormatData` must now provide `plus_sign` and
`exponential_symbol` from the selected numbering system. Compiled locale lookups supply these
automatically. Internal scientific lowering uses those symbols and the existing `minus_sign`,
including bidirectional marks. Numeric digit substitution preserves literal separator/sign text.
Scientific and engineering styles remain outside the public formatter configuration.

## Native integer number formatting

Regenerate number and currency output to bypass decimal-text parsing for safe integer numbers
and bigint inputs. Input types, rounding, localized output, negative zero, caller coercion, and
the 8,192-digit bound retain their semantics. Fractional numbers and decimal/exponent strings
keep the validating parser. No application API changes are required.

## Explicit alternate-link helper

`LinguiniWebLocale`, message-enabled web adapters, request contexts, and browser/framework
controls no longer attach `alternateLinks`. Import `alternateLinks` from
`@antepodeum/linguini-web` and call `alternateLinks(web, url, input)` where alternate-language
metadata is needed. For request-local origins, forward the same input previously captured by the
request context, for example `alternateLinks(web, event.url, { url: event.url })`. Browser callers
can use their configured origin or current location. The SvelteKit examples keep an explicit
project-level wrapper. Locale order, `x-default`, prefix policies, external URLs, and error handling
are preserved. Unused SEO code can now be removed from routing and browser-control bundles.

## Native numeric preview digits

The native `generate` preview now applies the locale's pinned decimal digit symbols to number
and currency bodies. Persian, Arabic, Adlam, Chakma, and other selected numbering systems no
longer print ASCII digits in these previews. The shared substitution handles Unicode scalars,
including supplementary and non-contiguous symbols. Literal digits in affixes stay unchanged;
negative zero, grouping, separators, rounding, and accounting affixes retain their semantics.
Generated application code and its formatter inputs are unchanged.

## Native date preview planning

The native `generate` preview now uses the shared date-request selector, pattern compiler,
calendar symbols, day-period plans, and Gregorian week rules. `skeleton`, `time_style`, and
combined date/time requests previously fell back to a date style. They now render the selected
fields, UTC zone labels, contextual names, localized digits, and year-of-era/week-year values.
Invalid requests report the shared structured diagnostic. Date samples use `YYYY-MM-DD` at UTC
midnight, including year zero; generated application formatter inputs retain their existing
Date/epoch/ISO contract.

## Preview currency symbols

The native `generate` preview now resolves currency symbols from the same pinned locale lookup
as ECMAScript generation. Its fixed symbol map previously printed `$` for Polish USD and `¥`
for Japanese JPY, for example; those locales now use `USD` and `￥`. Lowercase codes still resolve
case-insensitively and unknown three-letter codes retain their uppercase fallback. Message source,
formatter options, fraction digits, and rounding are unchanged.

## Locale minimum grouping thresholds

Regenerate number and currency output to honor CLDR `minimumGroupingDigits` after rounding.
Spanish and Polish keep four-digit integers ungrouped; Ewe also keeps five-digit integers
ungrouped. The selected threshold compiles into a numeric constant. Group widths, digit
mapping, public formatter options, and precision are unchanged. The native preview applies the
same threshold. Direct Rust `NumberFormatData` construction must now supply
`minimum_grouping_digits` as well as `minus_sign`; compiled lookups provide both automatically.

## Gregorian week-year fields

Regenerate to use pinned Gregorian patterns containing `Y`, including Scottish Gaelic `yMMM`.
Week-year boundaries follow the requested locale territory's week conventions in UTC. They can
fall in the previous or next calendar year. `Y` keeps a signed extended year (including year zero
and BCE); `y` continues to render the year of era. `YY` keeps two absolute digits with the sign,
while other widths set minimum digit counts. Numeric symbols come from pinned locale data.
Only selected patterns emit boundary helpers; no CLDR week table or pattern parser is shipped.
Other week-number fields, other calendars, and selectable non-UTC zones remain under remediation.

## Localized numeric affixes

Regenerate output to receive pinned CLDR minus signs and bidirectional marks in decimal and
currency negative affixes, including negative zero. Implicit negative patterns previously used
ASCII `-` for every locale; explicit sign placeholders also remained unlocalized. Affix symbols
and percent/per-mille scaling now compile before CLDR quote information is discarded, so quoted
symbols stay literal. Public formatter options and inputs are unchanged; percent styles remain
internal pattern support rather than an exposed formatter option. Rust callers constructing
`NumberFormatData` directly must supply `minus_sign`, including the locale's bidi marks. Callers
using `compiled_number_formatting` receive it from the pinned artifact automatically.

## Canonical redirect URL resolution

`getCanonicalRedirect` reads each request URL and its base once. Ordered route predicates
share their own URL copy. Changes they make stay local to the exclusion check.

## Application origin validation

Web adapter construction now rejects malformed or relative `environment.origin` values,
non-HTTP(S) URLs, and embedded credentials with `TypeError("Invalid web environment origin")`.
Use an absolute HTTP(S) string or URL object, or omit the field for request/browser defaults.
Valid base URLs retain their existing path resolution and URL object identity. The origin getter
is read once during construction. Per-request origin parsing, explicit URL errors, and link-safety
helpers' false result for invalid links are unchanged; validation belongs to the application runtime.

## Automatic cookie security honors application origins

For `secure: "auto"`, cookie serialization and server writes now use the configured environment
origin when the call does not supply an origin. Previously that configuration was ignored, so a
server-side HTTPS application could serialize a cookie without `Secure`; a browser location could
also override an explicit application origin. Per-call origins still take precedence, browser
location remains the next fallback, and explicit secure flags/fixed policies retain their priority.
No configuration migration is required. The frozen parity oracle receives the effective origin
explicitly for this intentional behavior correction.

## Explicit cookie persistence helpers

`LinguiniWebLocale` and `LinguiniWeb` no longer expose `serializeLocaleCookie` or `setLocaleCookie`
methods. Replace `web.serializeLocaleCookie(locale, input)` with
`serializeLocaleCookie(web, locale, input)`, imported from `@antepodeum/linguini-web`. Replace
`web.setLocaleCookie(target, locale, input)` with `persistLocaleCookie(web, target, locale, input)`
from `@antepodeum/linguini-web/server`. The existing server helper now owns persistence directly.
Both helpers infer the allowed locale from `web`; the locale argument cannot widen that type.

SvelteKit hooks, switch handlers, and browser controls use these helpers internally. Their normal
configuration is unchanged. Serialization, cookie-sink precedence, append-only response headers,
HttpOnly/secure policy, and browser cancellation remain covered. Routing-only web consumers can
now shake the persistence implementation; normalized application policy still belongs to the web
object. Generic framework controls and exact page delivery retain their separate audit criteria.

## Shared property syntax rendering

Property keys and member access now use one canonical ECMAScript template, including computed
`__proto__` keys and escaped names. Public Rust helper signatures, generated JavaScript,
declarations, and source maps remain unchanged; no application migration is required.

## Shared module-edge rendering

Structured imports and re-exports now render through one canonical template instead of repeated
Rust string assembly. Public Rust module models and generated JavaScript/declaration/source-map
bytes are unchanged; no application migration is required. The schema alias test now exercises
production declaration generation, and the obsolete test-only re-export emitter is removed.

## Native integer plural inputs

Regenerate plural output to avoid string conversion and regex parsing of safe integer numbers
when the selected CLDR rules can use a bounded integer suffix. Public category-name results,
visible fractional digits, non-safe-integer input validation, caller coercion, and resource limits
are unchanged. Other inputs still use the original parser. The shared Rust
`PluralDecisionPlan::integer_input_suffix_modulus` proves guard and operand eligibility;
each backend must also bound its native input precision. ECMAScript enables this path only for
suffixes of at most 15 digits. This adds a small input branch; complete-consumer size and local
timing measurements are recorded in the generated-code cost audit.

## Plural data follows operation demand

Numeric and literal projects can use known locales such as `ccp` without an unused plural rule
set. Project construction checks the lowered locale and rejects `MissingPluralRules` only when
a plural operation requires absent data. Such failures now occur during validation, before
artifact generation; existing valid output remains intact. Formatter and direction requirements
retain their checks. Public message calls and runtime configuration are unchanged.

## Supplementary Unicode digits

Regenerate number and currency output for locales such as `ff-Adlm`. The old renderer indexed
a supplementary digit alphabet by UTF-16 unit, producing isolated surrogates. Shared scalar
planning now selects direct code-point arithmetic for consecutive alphabets and compiled
branches for other mappings. Date and number lookups share one template; public input types
and default-numbering-system selection remain unchanged.

## Compiled date digit substitution

Regenerate localized date formatters to remove per-field digit-alphabet arguments, symbol-array
construction, and numbering-system validation. Date inputs, output, and getter observations are
unchanged. ASCII-only date output omits localization support; supplementary Unicode symbols
use compiled scalar lookup. A build-time proof coalesces safe date output into one substitution pass;
literal digits and textual labels retain their original form. Rust backends can reuse
`linguini_codegen::decimal_digit_symbols` and `can_localize_date_result` before rendering
target syntax.

## Unpublished Cargo test helpers

The LSP and CLDR generation tool now refer to workspace-only `linguini-test-support` without
a registry version. Cargo omits that development dependency from published manifests, avoiding
a dependency on an unpublished package. Packaged-documentation staging still includes the
complete path-dependency manifest closure and verifies its external versions against the
workspace lock. Application runtime dependencies and APIs are unchanged.

## Shared type expression rendering

Primitive types and enum literal unions now render through the same ECMAScript type template
for declarations and JSDoc. Public Rust renderer signatures, generated bytes, and source maps
are unchanged; no application migration is required.

## Generated locale text references

Regenerating output removes redundant `String(...)` wrappers around generated locale text
variables, including imported variables and aliases. Message APIs and raw caller-input coercion
are unchanged. The shared Rust codegen crate exposes `StringResultFacts` for emitters that need
the same scope-aware proof; create it from the full visible locale before projecting individual
artifacts, and supply local binding names when querying it.

## Form selector bindings

Regenerate forms that reference a locale variable named `value`, or use a custom plural helper
with that name. The unnamed selector previously shadowed that binding and could render the
numeric selector instead of the locale text, or call the selector as a function. It now selects
a free name such as `value2` or `value3`. Non-colliding output and explicit source parameter names
remain unchanged; positional and named message calls keep their API.

## Locale metadata boundaries

`createWebLocaleI18n` now copies only the declared locale metadata fields from its runtime input.
It no longer enumerates the full runtime, reads unrelated catalog getters, or forwards extra
message APIs and symbol properties. Locale normalization/direction callbacks and the declared
web API remain available. Use `createWebI18n` for message-enabled request contexts; import the
generated locale metadata module when constructing catalog-independent hooks.

## Shared LSP host services

The editor includes a WASM worker fallback and a browser entry. Existing desktop native settings
keep their resolution order and LSP handshake, including explicit command/argument launchers.
`linguini.server.runtime` defaults to auto; native and wasm select a runtime explicitly. Auto uses
WASM for browser/virtual workspaces and when an automatic native candidate cannot be used.
The universal VSIX contains the worker; native VSIX packages include it alongside their binary.
No first-activation executable download is needed. Extension builds require the WASM Rust target;
`pnpm bundle` generates the worker and bindings in ignored build output.

Native CLI and editor protocol behavior are unchanged. The Rust LSP crate now also exposes
`MemoryWorkspace`, saved-file/source-root types, and a scheduler interface for embedding the
same server without native filesystem access. Host-provided paths use the config crate's
shared namespace classification. Updating saved files requires the normal watched-files
notification; it does not replace open-buffer synchronization. No editor setting or application
source migration is required. `source_plan` returns valid roots together with invalid-project
errors; `source_roots` retains its strict all-valid result for existing embedding callers.

## Functions without selectors

Native `check` and `build` now accept a single `_` body in functions with only named payload
parameters, including `String`, numeric, Boolean, and Date payloads, and in zero-argument
functions. This agrees with the existing validated-IR and codegen contract. Other keys and
nested dispatch remain errors; failed builds preserve existing generated output.

The existing `fn_without_strings` lint name is retained. It now suggests `form` only when
there are no named payload parameters; a named Date or numeric payload requires `fn` too.
LSP diagnostics use the same correction. Regenerate from the original sources; no application
API or generated runtime implementation changes are required.

## Framework-owned Vite adapters

Replace `@antepodeum/linguini-vite/svelte` imports with
`@antepodeum/linguini-svelte/vite` and rebuild. The former subpath is removed.
SvelteKit's existing `@antepodeum/linguini-sveltekit/vite` entry keeps its public name
and composes the Svelte package's adapter. Install the shared Vite package alongside the
Svelte package when using its build integration; runtime-only use keeps Vite optional.

Vue uses `@antepodeum/linguini-vue/vite` with the official Vue Vite plugin; React uses
`@antepodeum/linguini-vite` directly with its compiler. These representative integrations
link compiled base-locale `lgl` leaves. To choose the language per request, use the
[Vue](../packages/vue/README.md) or [React](../packages/react/README.md) provider. The Vite core owns shared planning,
watching, and exact linking and has no framework exports or production dependencies.

## Gregorian quarter fields

Regenerate to use exact quarter skeletons such as `@date(skeleton = yQQQ)` or `yQQQQ`.
Selected `Q`/`q` fields compile in Rust: widths one/two emit UTC quarter arithmetic with
localized digits and optional padding; widths three/four/five select abbreviated/wide/narrow
quarter symbols in the matching format or standalone context. Equal name vectors share data.
Message signatures and the Date input contract are unchanged. Unused quarter formatters and
tables are removed by bundlers. Week-number fields, other calendars, and selectable non-UTC
zones remain under remediation; unsupported selected patterns still fail before output writes.

## Shared date name tables

Regenerate output to share identical month/weekday vectors across the locale runtime's selected
formatter requests. Message APIs and input evaluation are unchanged. Different widths or contexts
retain their own data when their values differ. A formatter can reference a table first declared
beside another formatter; bundlers retain that table independently of the unused formatter body.
Executed supplied-Date getter counts and real Vite consumer graphs verify this separation.

## Exact Gregorian date skeletons

`@date(skeleton = yMMMd)` and `@date(skeleton = Hm)` select exact IDs from the locale's
pinned Gregorian `availableFormats`, including annotations on schema aliases. They cannot be
combined with `style` or `time_style`; those existing options retain their output. Skeleton
lookup and pattern compilation run in Rust. Generated functions receive only the date input,
with selected getters, literals, and name tables; no skeleton catalog or pattern parser ships.
Missing IDs and unsupported fields fail before the native build changes owned output.

Year/same-field widths and separate date/time composition are covered above; general closest
matching, appending other fields, other calendars, and selectable non-UTC zones remain under
remediation. Rust users
of `linguini_codegen::date_request_pattern` must now handle its `Result<String, DatePatternError>`;
the shared planner reports missing IDs and conflicting request forms instead of selecting a default.

## Svelte script insertion boundaries

Update the Vite adapter and rebuild; application syntax and configuration are unchanged. Message
imports, static-link helpers, and loader cleanup now share quote-aware tag boundaries, preserving
`>` inside TypeScript `generics` attributes. HTML/CSS comments containing script-like text cannot
receive injected code. Script module attributes are read outside quoted values, so a generic
constraint containing the word `module` remains an instance script. Both Svelte compiler targets
verify the resulting source. Raw script/style bodies remain the host compiler/preprocessor's input.

## Exact namespace message imports

Rebuild with matching native compiler and Vite adapter versions. ECMAScript namespace imports
now track static message roots, including `catalog.lgl` for the base entry and `catalog.l` or
`catalog.messages` for Svelte. Message values, function references/calls, property/method tails,
and finite computed access use the same exact leaf bindings as named imports. Separately used
locale metadata and `setLocale` exports preserve their original namespace import. Escaped
namespaces, unknown exports/computed roots, and provider/catalog exports fail explicitly;
they cannot fall back to a whole catalog. Default and mixed import declarations remain outside
this receipt.

Custom manifest producers represent a namespace binding with `imported: "*"`; each reference's
provenance still names its actual message export. Namespace bindings require boolean
`retain_import`, set only for separately used metadata/control exports. Named bindings retain
the existing contract and may omit that field. This is build metadata, with no client table
or namespace wrapper added to the generated application.

## Nested deferred message closures

Rebuild with matching Vite and SvelteKit adapters; application imports and configuration stay
unchanged. Nested imports now prepare their additional messages before evaluation. Child payloads
exclude messages guaranteed on every parent path; a direct child import still gets the full
additional set for that path. Shared entries use the intersection of available messages, and
the build handles cyclic parent relationships conservatively. Transit-only modules add no files.
Export variants are compared after those parent facts are applied. Different already prepared
reads can share the same additional closure, including an empty closure with no extra file.
Partial parents, independent direct paths, and self-justifying cycles cannot supply missing
preparation. Genuinely different remaining sets require a call-site-capable adapter; the leaf
support described above preserves the other nested/path guards.

`compilePageBundles` also returns optional build-only `deferredImports`, mapping each page to
its message-bearing lazy module targets, including transit modules. Framework adapters use it
to identify nested callers without following global framework route registries. Hosts must
prepare every message-bearing boundary along the application's import path before evaluating
it; a child's record set can depend on already prepared ancestor records. This metadata is not
shipped as a client catalog or route manifest. Inlined imports, unsupported nested/path call-site
variants, and unrelated shared callers retain their guards.

## TypeScript compiler paths and source discovery

No application change is required. Emit planning normalizes input file names to TypeScript's
`/` spelling, including source-file command lines with an explicit `rootDir`. Directory-watch
events are resolved and compared by path components using the host's separator and case rules.
This restores discovery of added or removed schema/locale namespaces on Windows, where
TypeScript reports `/` paths alongside native `\` paths. Watch deadlines and output-validation
rules are unchanged. The macOS TypeScript job uses `macos-latest` after GitHub rejected the
older runner configuration; mutation testing remains limited to pull requests.

## Conditional deferred loaders

The public `@antepodeum/linguini-sveltekit/load` import and `createClientLoad` calls stay unchanged.
Rebuild with the matching SDK to select the base loader when no additional lazy messages exist.
Deferred navigation preparation and its registration now live in the internal deferred-loader
module, linked only for client builds that need it. SSR retains the base implementation.
This removes unused callback branches without relying on the bundler to prove that a mutable
registration is never assigned. Both implementations share payload loading. The enhanced
loader preserves parallel preparation and request-scoped publication without an extra async
wrapper or a repeated metadata lookup.

## TypeScript output paths and clean CI installations

No application change is required. The TypeScript adapter now serializes derived native output
arguments with `/` separators on Windows as well as Unix hosts. Output ownership, containment,
and traversal validation remain unchanged. Existing build, declaration-only, reference, and
watch tests continue exercising actual native output on the platform matrix.

CI retains Node 20 compatibility tests while running pnpm 11 as a standalone executable there.
Packed-consumer tests accept both script and native package-manager launchers and use
`--prefer-offline`, allowing missing registry metadata to be fetched on clean runners.
The dependency policy runs on the installed stable host toolchain; Tokio and URL dependencies
are updated for RUSTSEC-2026-0386 and RUSTSEC-2026-0592 without advisory suppressions.

## Deferred dependency planning

Application imports and configuration are unchanged. Build analysis now separates initial
messages from each lazy entry's consumed exports, then re-shakes those exports independently.
This preserves exact demand through shared eager/lazy modules, pure re-exports, default exports,
and nested boundaries. Async facades exist only in the in-memory analysis build; they are not
application artifacts and do not impose top-level await on the configured browser target.
The SvelteKit adapter now prepares new deferred messages before evaluating the application
import. Use matching Vite/SvelteKit SDK versions and rebuild; no application configuration or
manual preload call is required. Initial and additional closures remain separate, and identical
additional closures share cached assets across pages. Activated closures follow locale changes
on the same page; another page does not inherit them. Inlined imports, callers without proven
page ownership, and nested/unequal-parent export variants retain explicit errors until those
shapes can be lowered exactly.

Framework authors can use `compilePageBundles`, `pageMessages.resolve`, and
`pageMessages.analysisModule` to implement preparation. `compilePages` retains its strict
initial-only contract. The SvelteKit build links its internal deferred entry only through
owning page nodes. Applications should continue importing the public `/load` helper;
`/internal/deferred` is SDK implementation plumbing.

The SvelteKit client's private package import now selects separate browser and server locale
readers. Server message calls use `getRequestEvent().locals.linguini`, supporting loads/actions
without component context. Hook setup remains required. Access after `await` depends on the
platform's `AsyncLocalStorage` support; explicit locale providers remain available otherwise.
Browser hydration still uses serialized page metadata or the server's HTML language marker.

## Catalog-independent Svelte setters

Regenerate Svelte bindings with the matching runtime SDK. The locale helper now imports
`createLocaleSetter` and its declarations use `LocaleSetter`; custom `--svelte-host-module`
implementations must export both alongside `createLocaleState`. The generated facade directly
re-exports the helper's setter and passes the same function to `createLinguiniRune` through
its optional `setLocale` option. Existing calls remain compatible, including setter identity.
Latest-choice and request-identity guards share one implementation.

The Svelte Vite adapter declares generated entry initialization discardable using the new
optional boolean `entrySideEffects`. Custom host factories must not depend on construction
effects surviving an unused entry. Required effects belong in explicit application lifecycle
registration. A real native-output/SDK/Vite regression now builds and executes a setter-only
entry in one chunk with no message catalog modules, replacing its previous ten-chunk graph.

## Superseded locale changes

Client controls now let the latest pending locale choice take precedence within its request
context. A change superseded during preparation resolves to the current locale without publishing
state or starting persistence/navigation. Checks after asynchronous persistence and navigation
also prevent stale publication or cleanup from overwriting a newer change. Destroyed controls
invalidate their pending changes.

`createLocaleControl` accepts an optional `getRequestIdentity` callback; replacing that identity
invalidates pending preparation. SvelteKit controls supply their page metadata identity by default.
No SvelteKit application change is required. SSR retains preparation-only behavior and never reads
the client identity callback.

Direct `createLinguiniRune` setters now apply the same latest-choice rule. Its optional third
argument accepts `getRequestIdentity`; SvelteKit supplies the page identity automatically,
including for the generated `setLocale` export. Existing two-argument calls remain valid,
and server providers never read the client identity callback.

## Live SSR page preloads

The SvelteKit hook now recognizes live hydration hints in HTTP `Link` headers as well as
prerendered HTML tags. It prepends only the selected page/locale payload, with
`media="(scripting: enabled)"`, preserving existing hints, streaming bodies, and optional
cookie persistence. Payload URLs follow browser URL resolution, including relative paths,
Unicode, existing percent escapes, and external asset origins. No application API change
is required. Chromium verifies that the payload arrives before framework entry execution
and that scripting-disabled clients request none.

## Site output is generated during builds

The site no longer commits a compressed message archive, its manifest, or native highlight
tokens. Archive restoration and packaging commands are removed. `pnpm --dir site build`
generates current messages and examples; development watching runs the real compiler.
`pnpm --dir site linguini:build` prepares generated declarations before a standalone check.
Outputs remain ignored under `site/src/lib/generated` and `site/.svelte-kit`.

Site generation runs a prebuilt CLI directly. Set `LINGUINI_COMMAND` to an executable
from the same revision or run `cargo build --locked -p linguini-cli` from the repository
root to prepare the default binary. Rebuild that binary after changing compiler sources.
CI and Pages build the compiler before generating the site. The repository gate rejects
tracked application build output; golden test expectations remain reviewable fixtures.

## Rust toolchain and minimum

Source development and CI use the moving `stable` toolchain. The tested minimum is declared
once in `[workspace.package].rust-version`; CI reads it and verifies the whole workspace with
`cargo-msrv`. The current minimum is Rust 1.87, found by checking all workspace targets while
ignoring the previous declaration. Native npm/VSIX binaries do not require an installed Rust
toolchain. See [contributing](../CONTRIBUTING.md) for the discovery command.

## SvelteKit shared locale metadata

`createLoad()` now tracks `event.url.pathname` so SvelteKit refreshes shared root-layout locale
metadata when a localized URL changes. Direct `export const load = createLoad()` usage needs
no changes. Custom load composition should pass the original event to the helper, including
its `url`, instead of constructing a locals-only object. Locals-only calls remain accepted for
metadata extraction outside SvelteKit's dependency-tracking lifecycle.

This fixes metadata invalidation; exact composed-page payloads and preparation during ordinary
cross-page/cross-locale client navigation remain open remediation requirements.

## Framework-neutral Vite imports

The default `@antepodeum/linguini-vite` entry now accepts the native non-Svelte manifest,
whose `runtime_helpers` is empty. Imports of `lgl` from generated `index.js` link directly
to their base-locale message implementations, including aliased and bounded computed
access. Rebuild generated output to refresh tracked `lgl` import bindings. No message
call-site change is required.

Custom adapters may omit `localeHelper` for the same static base-locale behavior. Select
that descriptor explicitly when the adapter needs request/client locale state. Only
stateful dynamic adapters require top-level await and the default ES2022 target; plain
`lgl` imports keep the application’s normal target. Svelte and SvelteKit adapters retain
their stateful behavior. This does not complete composed-page locale delivery.

## Deferred page demand

The composed-page guard now checks the page's actual deferred import consumption instead
of retaining every public export of a lazy module. Deferred reads that reuse prepared page
messages work without another message request. Unused shared exports remain excluded even
when another page uses them. The analysis preserves dynamic boundaries to avoid Vite 8's
namespace retention during import inlining; each compiled message payload is still one file.
Deferred boundaries needing new messages continue to fail explicitly until their preparation
protocol is implemented.

## Exact message leaves before JavaScript operations

Static property and method tails now resolve their known message prefix. For example,
`l.main.title.toUpperCase()` imports `main.title` and preserves `.toUpperCase()`;
captured callable leaves also preserve `.call(...)` and other static operations.
Unresolved uses of a named generated message namespace now fail the Vite build instead
of retaining its catalog import. Resolve the message leaf or configure a finite dynamic
allow list. Unrelated imports with the same local name remain unaffected.

## SvelteKit composed-page payloads

With the SvelteKit Vite adapter, import `getPagePayload` from
`@antepodeum/linguini-sveltekit/server` and pass it to both `createHandle` and `createLoad`.
Add `createClientLoad<Locale>()` from `@antepodeum/linguini-sveltekit/load` as the universal
root layout load. Await the server helper when composing its result with another load.
Metadata-only hook consumers can keep their existing synchronous `createLoad()` calls.

The adapter returns a Vite plugin array, still used as `plugins: [linguini(), sveltekit()]`.
It now selects one composed-page/locale payload instead of independent source-file registries.
The root load awaits incoming messages without changing the currently rendered page. Client
controls prepare alternate locales before publishing an override; a new request context
invalidates an old override. The server hook preloads the selected payload for script-enabled
clients. No route/locale loader table or message implementation is serialized into server data.

The shared Vite build API accepts page roots and selected nested export paths, preserving tree
shaking of unused shared functions. Payload source maps follow the application’s normal,
hidden, inline, or disabled setting. Deferred localization boundaries and the remaining
framework/configuration matrix are still open remediation requirements.

## Svelte request identity

`createLocaleState` accepts an optional `getRequestIdentity` callback. A client override
belongs to the request identity present when it was selected; a new identity makes the
authoritative request locale take effect. Selecting the same client locale again remains
reactive. Consumers without this callback retain their existing override behavior. SSR does
not read client request identities or publish client overrides.

## Captured message functions

Parameterized leaves can now be used as function values through native bundler manifests
and Vite transforms. `const format = l.main.items` retains the callable instead of being
reported as an arity mismatch or invoked during assignment. Direct calls and parameterless
values retain their existing forms. Rebuild generated manifests after upgrading; calling a
parameterless string as a function still remains an arity error.

## Generated numeric implementations

Rebuild generated output to receive the formatter/plural specialization changes. Message call
signatures, accepted plural category names, validation errors, and locale payload interfaces
remain compatible. Proven scientific rounding carries now retain the requested precision
(for example, zero-fraction `9.9` produces `1E01`). Shared Rust rounding/plural plans expose
build-time carry and finite integer-modulo exhaustiveness proofs for backend reuse.

Plural output can return a proven final category directly; rejected fractions and malformed
inputs keep their original behavior. Date validation constructs only the returned date and
checks calendar fields before allocation. Successful named-argument calls avoid unknown-key
collection/conversion arrays and sorting, while preserving validation before value reads.
These implementation changes require no application call-site migration.

## npm packages and runtime adapters

Install the CLI as `@antepodeum/linguini`; supporting npm packages use
`@antepodeum/linguini-*`. Replace earlier scope names in dependencies and imports, then refresh
the package-manager lockfile. The executable remains `linguini`.

Web and SvelteKit are reusable TypeScript runtime packages. Move routing, cookie/storage,
locale-source, and hook options into application modules using `@antepodeum/linguini-web`
and `@antepodeum/linguini-sveltekit`. Configure request handling with `createHandle`, URL
rerouting with `createReroute`, and serialized request metadata with `createLoad`. Runtime
resolvers are explicit capabilities: `pathLocale()`, `cookieLocale()`, `requestLanguage()`,
and `localStorageLocale()`. Server hooks use locale metadata without loading message catalogs.

Remove `[web]` and `targets.ts.framework` from neutral TOML. The temporary
`linguini.config.mjs` / `defineModules` policy DSL, native JSON module plans, and `/modules`
SDK entries have been removed. Native generation does not evaluate runtime configuration.
See [Web and SvelteKit](./web-sveltekit.md) for the current application setup.

### Moving flat web settings into application code

Pass these options to the web factories in your application. If you already
use nested TOML, move each section into the corresponding TypeScript object
and convert durations such as `"1d"` to seconds.

| Former setting | Current application setting |
| --- | --- |
| `strategy` | Preserve order in `locale.sources`. Replace `url`, `cookie`, `localStorage` and `header` with `pathLocale()`, `cookieLocale()`, `localStorageLocale()` and `requestLanguage()` respectively. The base locale is the implicit fallback. |
| `global_variable_name` | Remove it. Choose a supported resolver instead of a global variable, `preferredLanguage`, `navigator` or a custom strategy name. |
| `cookie_name`, `cookie_path`, `cookie_domain` | `cookie.name`, `cookie.path`, `cookie.domain` |
| `cookie_max_age` | `cookie.maxAge` in seconds, for example `86400` for one day |
| `cookie_same_site`, `cookie_secure`, `cookie_http_only` | `cookie.sameSite`, `cookie.secure`, `cookie.httpOnly` |
| `local_storage_key` | `localStorage.key` |
| `prefix_default_locale` | `routing.localePrefix` is `"always"` for true and `"except-default"` for false. Use `"never"` for pathless routing. |
| `redirect` | `routing.canonical` is `"redirect"` for true and `"preserve"` for false. |
| `exclude` | `routes.exclude` |
| `localize_links` | `links.mode` is `"runtime"` for true and `"manual"` for false. For static links, configure the [Svelte transform](./web-sveltekit.md#links-and-excluded-routes). |
| `base_path`, `origin`, `trailing_slash` | Use SvelteKit's `$app/paths`, request or browser origin, and the route's `trailingSlash`. |
| `targets.ts.module` | Remove it. Generated modules use ESM. |

For applications using the former flat JavaScript options, the same mapping
applies to `cookieName`, `cookiePath`, `cookieDomain`, `cookieMaxAge`,
`cookieSameSite`, `cookieSecure`, `cookieHttpOnly`, `localStorageKey`,
`globalVariableName`, `prefixDefaultLocale`, `localizeLinks` and `trailingSlash`.
Move `sources` to `locale.sources`, `localeSwitch` to `locale.switch`, and
`localePrefix` to `routing.localePrefix`. Outside SvelteKit, pass `basePath`
and `origin` as `{ base, origin }` in the factory's third argument.

### Build adapters

SvelteKit projects import the build adapter from `@antepodeum/linguini-sveltekit/vite`.
Standalone Svelte uses `@antepodeum/linguini-svelte/vite`. These adapters share the Vite core;
web/server handling remains in the runtime packages. Direct native builds can request thin
Svelte bindings with `--svelte`; `--svelte-host-module MODULE` selects an integration runtime
exporting the state/provider factories and request-locale getter. This selects imports and
types, independently of routing or persistence settings.

Rust integrations must remove the retired `linguini-codegen-ecmascript-web` and
`linguini-codegen-sveltekit` dependencies. `linguini-codegen-svelte` now emits project bindings
backed by `@antepodeum/linguini-svelte`, with an optional `host_module`; it emits no generic
runtime bodies. Rebuild owned output to remove old `web*`, `sveltekit*`, and Svelte control/effect
artifacts. Application controls use the npm adapters. npm runtime source is TypeScript; builds
produce JavaScript, declarations, and source maps.

## Compiled UTC names and date-pattern validation

Rebuild generated output to use pinned localized long UTC names in full time styles. Short
styles retain the pinned short name; missing names fall back to the locale's GMT-zero label.
Chinese patterns retain their zone-before-time order. Zone labels are compiled string literals,
with no runtime CLDR lookup or host `Intl` dependency. Unsupported date fields or unclosed CLDR
quotes now fail generation instead of emitting a fabricated `UTC` value.

Rust consumers constructing `TimeZoneFormatData` must provide `utc_standard_long` and
`utc_standard_short` (`Option<&'static str>`). `None` selects the GMT-zero fallback. The shared
`linguini-codegen` crate exposes `date_request_pattern` and `compile_date_pattern` for other
backends. Selectable non-UTC zones, calendars, and skeletons remain under remediation.

## Standalone weekdays in full dates

Rebuild generated output to correct Finnish and Inari Sami full-date formatting. Their pinned
CLDR patterns select standalone weekdays (`c`); these now use the appropriate weekday names
instead of the old `UTC` placeholder. Named formatting/standalone contexts and short/narrow
widths remain distinct. The public date request and JavaScript/declaration APIs are unchanged.

## Runtime link and request snapshots

Import `shouldLocalizeHref`, `shouldLocalizeLink`, `localizeHrefAttribute`, and `localizeLinkHref`
from `@antepodeum/linguini-web` where needed. These optional helpers are no longer methods on
routing metadata, request contexts, or browser/framework controls. Pass `web` first, for example
`localizeLinkHref(web, href, locale, attributes, input)`. Existing application wrappers can retain
their call shape by reading `linguini.locale` inside the wrapper at call time; see the web guide.
For request-specific origins, forward input such as `{ url: event.url }` explicitly.

Use `localizeLinkHref(web, href, locale, attributes, input)` for combined validation/localization.
`localizeHrefAttribute` delegates to it without additional attributes. These operations resolve
one environment/URL snapshot, and exclusion predicates retain order and receive an isolated URL.
Runtime DOM link handling uses this operation instead of separately checking and reparsing a link.
Request contexts resolve direction once; `direction`, `textDirection`, and `htmlAttrs.dir` share
that value. Direction callbacks are evaluated again for each new context, never cached globally.

## SvelteKit hydration locale and redirects

Keep `lang="%linguini.lang%"` on the root HTML element, as shown in the web guide. The server
hook writes the selected request locale there. During initial hydration, route modules can load
before SvelteKit publishes `page.data`; the client adapter uses that server-selected HTML locale
until serialized page metadata is available. This avoids loading a base-locale payload for a
non-base SSR page. It does not infer the locale from browser preferences or persistence.

The SvelteKit hook ignores slash-only canonical URL differences. SvelteKit retains ownership of
`trailingSlash`; the adapter still redirects missing or incorrect locale prefixes. This prevents
redirect loops when the framework requires a trailing slash.

## Generated string results and form formatting

Rebuild generated output to remove redundant interpolation coercion around validated function,
inline-function, callable-form, and plural results. Raw input coercion and public call signatures
are unchanged. Generated form objects use multiline formatting; runtime behavior and the
canonical JavaScript/declaration boundary are unchanged.

## Compiled number fraction presence

Rebuild output to remove impossible empty-fraction branches in fixed-fraction currency/number
requests. Non-scientific integer-only requests omit unused fraction/formatted bindings; mandatory
fractions concatenate directly, and identical positive/negative prefixes are selected during
generation. Optional/significant fractions, negative zero, grouping, localized digits, padding,
and public formatter signatures are unchanged.

## Bounded plural integer operands

Rebuild output to obtain build-selected decimal integer suffixes for plural rules such as Russian.
These rules now read only the needed final digits, use exact number arithmetic up to 15 digits,
and omit a redundant largest-modulus operation. Wider suffixes retain bigint arithmetic. Direct
integer comparisons and non-decimal moduli retain the full integer path; numeric input validation,
visible fractions, compact exponents, category strings, and public call signatures are unchanged.
The backend-independent `PluralRequirements::integer_tail_digits` exposes the static proof to
other generators. It does not cache plural results across message/function calls.

## Generated argument normalization

Static message parameter names are initialized once per generated module. Positional calls reuse
their argument array; named calls retain own-property checks, unknown-key errors, and schema-order
property reads. Direct users of `normalizeMessageArgs` must not rely on a fresh positional copy.
Mutable inputs retain mutable result typing; readonly inputs have a readonly overload. Public
message call signatures are unchanged. Rebuild generated output to obtain the optimization.

## Plain TypeScript compiler integration

Use `@antepodeum/linguini-tsc` to build a TypeScript application with generated JavaScript and
declarations while keeping `allowJs` disabled. The `linguini-tsc` executable supports project
builds, incremental solution builds (`--build`), and both watch modes through TypeScript's public
APIs. It reads `extends` and project references and uses the native CLI for all generated files
and source maps. Update the native CLI alongside the adapter to obtain declaration-output support.

The adapter delivers generated types beside application declarations, including separate
`declarationDir` output, and runtime beside emitted application JavaScript. `--noEmit` prepares
source types; `--emitDeclarationOnly` emits types without a new runtime. Message-only edits update
runtime even when TypeScript skips compilation. Existing runtime output survives a failed native
rebuild. Programmatic watch callers must call the returned `close()` when finished.

See the [TypeScript build integration guide](./typescript.md) for setup and output rules.

## Explicit Vite framework adapter

Standalone Svelte projects import the Vite plugin from
`@antepodeum/linguini-svelte/vite`; SvelteKit projects use
`@antepodeum/linguini-sveltekit/vite`. The main package entry is framework-neutral. It accepts an
explicit `LinguiniFrameworkAdapter` for generated entry/export names, runtime descriptors,
source extensions, script scopes, static links, and locale-loader cleanup. Other integrations
can reuse Vite's graph, watch, validation, and message transform without importing Svelte.
The Svelte adapter preserves existing generated paths and manifest descriptors; this step
requires only the import-path update in application Vite configuration.

## Integration ownership

Web URL/resolver/persistence behavior lives in `@antepodeum/linguini-web`. Svelte state and
message-provider behavior lives in `@antepodeum/linguini-svelte`; SvelteKit hooks and navigation
live in `@antepodeum/linguini-sveltekit`. These packages have one TypeScript implementation each.
`linguini-codegen-svelte` emits project-specific import/type bindings, while
`linguini-codegen-vite` owns physical message leaves, provenance, and the framework-neutral
manifest. The base ECMAScript backend depends on neither framework nor web runtime code.

## Canonical JavaScript generation

The ECMAScript backend emits one JavaScript implementation and optional adjacent `.d.ts`
declarations. TypeScript consumption remains supported, including strict NodeNext and Bundler
projects with `allowJs = false`. The generated runtime files now end in `.js`, with `.js.map`
companions; Svelte rune helpers use `.svelte.js`. Update explicit generated `.ts` imports to `.js`.
Keep application TypeScript source files and ordinary TypeScript compiler settings as before.

For Rust integrations, replace paired `compile_typescript_*` / `compile_javascript_*` functions
with `compile_*`. Replace `generate_typescript_project_files` with `generate_project_files`, and
`generate_javascript_schema_files` with `generate_schema_files`. If you already generate a
complete project, use its `shared.js`, `messages.js` and declaration companions directly.
Generating the schema separately would overwrite the project's selected message types.
Backend model names now use the `Ecma` prefix, including `EcmaProjectOptions`,
`ValidatedEcmaProject`, `EcmaLocaleModule`, and
`CompiledEcma*Module`. Use `EcmaGeneratedFile` directly; the TypeScript alias is removed.
`compile_ecmascript_project_files(project, sources)` no longer accepts a runtime target.
`EcmaModuleKind::{JavaScript, Declaration}` distinguishes JS grammar from `.d.ts` grammar and
cannot request a TypeScript implementation. Custom plural-rule emission also produces JavaScript.

The Vite integration consumes these JS artifacts directly. Module paths recorded in the bundler
manifest and helper descriptors now refer to `.js` files. Rebuild generated output before using
an updated plugin; existing owned `.ts` runtime files are removed by the normal build transaction.
A plain `tsc` application build must deliver generated JS to its runtime output; integrations can
reuse `linguini build --emit-dir DIRECTORY` without enabling `allowJs`.

The site output archive has been regenerated from the canonical JavaScript backend. Its
Node-only restore path now delivers `.js` runtime and `.d.ts` companions, including the new
SvelteKit host bridges. Rebuild an application archive after updating the native generator;
restoring an archive produced by the retired TypeScript emitter does not migrate its contents.

Repeated native builds preserve unchanged owned files instead of replacing them. Message-only
changes retain declaration timestamps, allowing TypeScript incremental and watch builds to reuse
their type graph. Existing ownership, stale-file removal, and rollback rules still apply.

Native build integrations can prepare dependent types with repeatable `--emit-declaration-dir`
arguments. These output roots receive declarations and declaration maps while retaining any
previously owned runtime. Use `--emit-dir` after successful application compilation to update the
runtime as well. This supports project references and separate TypeScript declaration output
directories without copying or rewriting generated source in the JavaScript integration.

The web runtime helpers now live in build-time templates, including URL and request operations,
locale resolvers, route matching, bounded DOM traversal, and server cookie/switch handling.
There is no paired TS implementation body for these helpers. Declarations retain their public
contracts and explicit runtime `.js` imports.

Physical message exports, namespace aliases, value re-exports, and imported JSDoc typedefs now
use shared module templates. Standalone and bundler message compilation reuse the same constant
and function templates as project generation; their generated bytes and source maps are preserved.

Declaration exports, positional/named overloads, callable types, and JSDoc blocks also render
through shared templates. Locale declarations and the schema-owned message contract reuse one
namespace-type renderer, preserving nested message and group source locations. No application
configuration or generated API changes are required for this extraction.

Function and form dispatch now uses direct branches and returns. Inline functions are lifted to
static helpers with explicit captured arguments; generated calls preserve eager inputs and lazy
branch results without building branch objects or callback tables. Unnamed selectors receive
readable names derived from their types, with deterministic collision handling. Internal form
bindings now retain source names (`__lgl_form_Fruit`); safe qualified names retain their components
(`__lgl_name_shop$Money`). Reserved internal prefixes and ambiguous names remain encoded. Rebuild
all generated artifacts together; applications should use the public message/type API rather than
importing private generated bindings. Argument-key tables now use the same scoped naming rules
as forms; a qualified table such as
`__lgl___lgl_name_account$personalized_keys` becomes `__lgl_keys_account$personalized`.
Only private binding names change; public exports, declarations, source maps, normalization,
and call evaluation remain unchanged. Argument normalization retains a JSDoc tuple assertion
from the same call signature, and locale globals import their schema typedefs. This preserves
strict checking of implementation bodies as well as declaration-only consumer checking. Static
form attributes retain literal types so their enum values can be passed directly to generated
functions. These annotations add no runtime validation or allocation.

Formatter calls now pass only the input value. The compiler resolves each used request into
specialized number/currency/date code and selected helpers. Currency symbols come from pinned
CLDR data instead of host `Intl.NumberFormat`; explicit formatter options produce separate,
readable helper bindings. These locale-runtime helpers are generated implementation details;
applications should continue calling the schema's generated message API. Numeric scaling,
scientific notation, significant rounding, and significant padding now have independent helper
selection. A request for one operation neither emits unrelated helpers nor relies on another
operation being enabled. Fraction precision, rounding quantum/halfway threshold, scale shift,
and significant-digit widths are now compiled into selected, deduplicated numeric helpers.
Their runtime APIs take actual values rather than static pattern options. Fixed-width currency
fractions skip optional-digit trimming, and date padding helpers follow the compiled fields.
Input validation and exact arithmetic remain covered by executed corpora, including a rational
rounding oracle, long fractions, increments, carries, negative zero, and bigint inputs.
Input-derived significant precision still checks the decimal expansion limit before padding;
the removal of static option validation does not remove that runtime input bound.
Plural rules now compile to direct numeric comparisons, shared guards,
and one calculation per required remainder. Operand calculations are emitted at the first rule
that needs them; no per-call operand object, range array, or generic relation interpreter remains.
Visible-digit counts and compact exponents use bounded numbers; integer and fractional values
retain exact bigint arithmetic. Shared decision and requirement plans live in `linguini-codegen`.
Input validation, compact exponents, and explicit plural-category inputs retain their behavior.
The formatter regression corpus is kept in its own backend test module, including generated-code
execution and checks for omitted helper families.

Namespace modules now import only the global values directly used by their messages; static
namespaces and re-export-only barrels omit global runtime imports. Rebuild generated files
together. Public message APIs remain unchanged. Direct semantic dependency planning now lives
in `linguini-codegen` alongside the transitive closure planner; the ECMAScript symbol-kind name
remains a compatible re-export. Both planners preserve simultaneous inline-input scope, and
alias-typed form calls use the resolved runtime form binding instead of an undefined alias binding.

Switch-route generation now compiles the configured `{locale}` marker into a fixed prefix/suffix
and extraction bound. Generated requests no longer search or split the route template, and routes
without a suffix omit its check. Host base paths remain dynamic. Redirect status, percent decoding,
same-origin return validation, and selected cookie/path transports keep their existing contracts.

Accept-Language selection now scans preferences without per-locale filtering/sorting or candidate
objects. Most-specific exclusions, quality, input order, base preference, and configured locale
order retain their behavior. Navigator fallback and the public resolver signature are unchanged.

Number/currency grouping now emits a direct string loop specialized for the compiled group
widths. It no longer builds/reverses/joins a temporary group array. Public formatter inputs and
outputs are unchanged, including primary/secondary grouping, padding, exact long values, and
negative zero.

Date generation now resolves locale/context/width-specific symbols from pinned CLDR data:
formatting and standalone month names, narrow/short name widths, AM/PM, and Gregorian era labels.
Rebuild generated code; Arabic and Hindi time results now use `م` and `pm` instead of the incorrect
hard-coded `PM`. Identical selected name tables within one formatter share a binding. The shared
Rust `date_field_symbols` plan and `CalendarFormatData::symbol` lookup contain no target syntax;
JavaScript receives selected literals/tables without runtime CLDR symbol-path lookup.

The intermediate APIs and paired-output parity receipts below describe earlier remediation
stages; this section supersedes their runtime target names and `.ts` output paths.

## 0.1.0-alpha.4 remediation baseline

Unquoted locale text now selects its mode at the start of the value. A later `"`
is literal text, including an unmatched quote; it no longer starts a quoted fragment,
silently disappears, or raises an unterminated-string error. The same rule applies
after a placeholder and inside named/inline function branches. If existing source
used a later quoted fragment for decoding, begin the value with a quoted fragment
instead, for example `"Hello "{name}"!"`. Explicitly quoted strings retain their
escapes; `"""` and `raw"""` retain their dedented and byte-preserving block semantics.
The reference now documents all four modes, brace handling, and invalid escapes.

- CLI commands now resolve project roots consistently across filesystem aliases on
  Windows and macOS. Diagnostic paths, file-scoped fixes, formatting reports, and
  generated source maps use the same root identity. Formatting reports portable
  project-relative paths; symlinks below the root remain rejected for modification.
- Schema dispatch, argument normalization, and numeric/date/digit formatters now
  share runtime bodies across TypeScript and checked JavaScript. Regenerated bytes
  and public helper contracts are unchanged; obsolete helper templates were removed.
- Project locale and index entries now share locale resolution, lazy preparation,
  and provider bodies across both targets. Import paths, declarations, emitted bytes,
  and source-map contracts remain unchanged.
- Plural operands now use that same target-aware runtime renderer; the final paired
  TypeScript/JavaScript runtime templates were removed. Existing decimal bounds,
  compact-exponent behavior, public APIs, and generated bytes are unchanged.
- Stateful Vite adapters using `locale_loading = "dynamic"` now default to an ES2022
  build target when `build.target` is unset, so initial-locale preparation also
  builds on Vite 5 and 6. Explicit targets remain authoritative and must support
  top-level await; eager locale loading keeps Vite's default target.
- Regenerate TypeScript output after upgrading. Generated `normalizeLocale` now uses the complete
  project-specific lookup lowered from Linguini's pinned CLDR graph instead of combining a
  JavaScript truncation heuristic with exceptional overrides.
- Rust integrations using `linguini-syntax` must replace direct `SchemaFile::declarations`,
  `SchemaFile::span`, `LocaleFile::declarations`, and `LocaleFile::span` field access with the
  `declarations()` and `span()` accessors. Parsed file roots are immutable outside the crate;
  transform source and reparse it instead of mutating an AST in place.
- Configuration tooling can consume the committed JSON Schema through
  `linguini_config::CONFIG_SCHEMA_JSON`; keep editor integrations pinned to the matching Linguini
  release.
- Codegen integrations that inspect public parameter types can use `TypeModel` plus its TypeScript
  and JSDoc renderers instead of recreating source-type mappings.
- Codegen integrations can use `generate_javascript_schema_files` for the schema-owned checked
  JavaScript/JSDoc runtime and its declaration companions. The returned `EcmaGeneratedFile` is the
  common record also exposed as the existing `TypeScriptGeneratedFile` alias.
- Rust integrations now use the validated project options described above. The former
  `TypeScriptOptions`/`EcmaOptions` plural-source/import configuration is retired.

- Bundler integrations can compile each validated locale runtime artifact directly through the
  TypeScript or checked-JavaScript artifact compiler. These APIs preserve exact helper demand,
  ordered source identity, and target-owned source-map paths.
- Rust codegen integrations can enumerate `project_artifacts` and compile each `locale` or `index`
  entry with `compile_typescript_project_artifact_module` or
  `compile_javascript_project_artifact_module`. Existing generated TypeScript module paths and
  declarations are unchanged; the new checked-JavaScript entry artifacts use `.js` imports and
  return adjacent source maps.
- Rust codegen integrations that need the generated web route-exclusion helper can call
  `compile_typescript_web_routes_module` or `compile_javascript_web_routes_module`. Existing
  generated TypeScript route bytes and declarations are unchanged; the JavaScript artifact uses
  checked JSDoc and an adjacent source map.
- Rust codegen integrations that need the generated path-locale resolver can call
  `compile_typescript_web_path_module` or `compile_javascript_web_path_module`. Existing
  generated TypeScript path bytes and declarations are unchanged; the JavaScript artifact uses
  checked JSDoc and an adjacent source map.
- Rust codegen integrations that need the generated cookie-locale resolver can call
  `compile_typescript_web_cookie_module` or `compile_javascript_web_cookie_module`. Existing
  generated TypeScript cookie bytes and declarations are unchanged; the JavaScript artifact uses
  checked JSDoc and an adjacent source map.
- Rust codegen integrations that need the generated local-storage resolver can call
  `compile_typescript_web_local_storage_module` or `compile_javascript_web_local_storage_module`.
  Existing generated TypeScript local-storage bytes and declarations are unchanged; the JavaScript
  artifact uses checked JSDoc and an adjacent source map.
- Rust codegen integrations that need the generated Accept-Language resolver can call
  `compile_typescript_web_accept_language_module` or
  `compile_javascript_web_accept_language_module`. Existing generated TypeScript bytes and
  declarations are unchanged; the JavaScript artifact uses checked JSDoc and an adjacent source
  map.
- Rust codegen integrations that need the selected transformed-link helper can call
  `compile_typescript_web_link_transform_module` or
  `compile_javascript_web_link_transform_module`. Existing generated TypeScript bytes and
  declarations are unchanged; the JavaScript artifact uses checked JSDoc, `.js` imports, and an
  adjacent source map.
- Rust consumers matching `EcmaImportBindings` exhaustively must handle the new `NamedWithTypes`
  variant. `EcmaImport::named_with_types` preserves mixed value/type imports in TypeScript and
  emits only value bindings in JavaScript; type-only dependencies create no runtime imports.
- Rust integrations generating Svelte locale state can use
  `compile_typescript_svelte_locale_module` or `compile_javascript_svelte_locale_module` with
  `SvelteLocaleMode::{Context, Standalone, SvelteKit}`. TypeScript bytes and declarations remain
  unchanged. JavaScript retains `.svelte.js` runes for framework compilation, checked JSDoc,
  and an adjacent source map; it is not a plain-JavaScript replacement for Svelte compilation.
- Svelte browser-effect codegen callers can use `compile_typescript_svelte_effects_module` or
  `compile_javascript_svelte_effects_module`. The shared emitter groups imports before browser
  initialization; runtime bodies and declaration bytes are unchanged. Unselected capabilities
  are omitted structurally, rather than removed from rendered TypeScript text.
- Lightweight Svelte controls can be compiled with `compile_typescript_svelte_control_module` or
  `compile_javascript_svelte_control_module`. Imports are grouped before standalone browser
  initialization; declaration bytes and transport behavior are unchanged. Pathless policies no
  longer use a post-render removal pass for navigation imports and URL reads.
- Svelte message-facade callers can use `compile_typescript_svelte_module` or
  `compile_javascript_svelte_module`. Pass `false` for context-only state or `true` for web
  controls. Runtime bodies and declarations remain unchanged; context imports are normalized
  to the shared emitter's layout, and JavaScript uses explicit `.js` module edges.
- Server cookie and locale-switch route integrations can use the corresponding
  `compile_{typescript,javascript}_web_{server_cookie,switch_route}_module` functions. Cookie and
  declaration bytes are unchanged; empty template-placeholder lines in switch routes are
  normalized. JavaScript retains checked locale generics and source maps. Absent switch routes
  produce no artifact, and disabled cookie capabilities produce no persistence import.
- Rust integrations using `linguini-schema` must replace direct `SchemaSymbols` and symbol-field
  access with the matching read-only accessors such as `messages()`, `parameters()`, and `span()`.
  Symbol tables can no longer be mutated after validated construction.
- Rust integrations using `linguini-config` must replace direct model-field access with read-only
  accessors such as `project()`, `paths()`, `typescript()`, and `features()`. `parse_config` is now
  the only public constructor for a complete validated configuration.
- Generated documentation now preserves consecutive lines and blank paragraphs in one safe JSDoc
  block across runtime and declaration output. Typed backend tags are generated separately from
  canonical source prose.
- Generated output is ESM-only. Remove `targets.ts.module` and CommonJS output assumptions.
- `@date` now accepts the additive `time_style` option. Existing date-only output is unchanged;
  regenerate output to use CLDR time widths or combined date-time patterns.
- Regenerate locale runtimes that use 12-hour CLDR time patterns. Day-period expressions are now
  parenthesized before concatenation, so the generated value retains its hour and minute text
  instead of collapsing to only `AM` or `PM`.
- SvelteKit web policy belongs in application TypeScript modules and hooks; migrate old
  `[web.*]` tables using [Web and SvelteKit](./web-sveltekit.md).
- Parameterless generated messages are string values. Parameterized messages accept positional
  arguments or one named object with every declared property.
- Bundler-mode `l.*` access must be statically resolvable unless each finite dynamic path is listed
  under `[targets.ts.bundler.dynamic]` with `mode = "bundle"`.
- Dynamic locale loading prepares a locale before publishing it. Direct framework-agnostic callers
  must await `prepareLinguini(locale)` before synchronous non-base access.

Import `createWebLocaleI18n` or `createWebI18n` from `@antepodeum/linguini-web` and pass the
locale-source capabilities used by the application. For example, configure
`locale: { sources: [pathLocale(), cookieLocale(), requestLanguage()] }` to resolve locale
from the path, cookie, then request language.

Configure `createHandle` and `createLoad` from `@antepodeum/linguini-sveltekit/server`
and `createReroute` from `@antepodeum/linguini-sveltekit` in the application. These hooks
own request-local locale metadata, streaming HTML, redirects, and SvelteKit cookie writes.

`compile_ecmascript_project_files(project, sources)` emits ESM JavaScript, optional declarations,
and their source maps. Source paths are relative to the output root and rebased for each map
directory. The CLI writes the artifacts through its atomic output transaction.

Locale declaration barrels now re-export their imported namespace bindings directly. This fixes
strict declaration checking that previously reported an import/local declaration collision and a
self-referential namespace type; the public export names and value types remain unchanged.

Generated schema types now include `shared.d.ts.map` and `messages.d.ts.map` companions.
TypeScript and JavaScript schema maps identify the original enum, alias, message, and group
declarations, so editor navigation can return to the Linguini source.

The compiled CLDR data API now exposes Gregorian, Buddhist, ROC, and Japanese calendar
patterns and contextual symbols through `compiled_calendar_formatting`, along with shared
day-period, week, time-zone display, and Japanese era data. Calendar data follows the same
canonical locale fallback policy as the existing formatting APIs.

Internal schema dispatch code now renders from one JS/TS template with shared type macros.
This changes its source ownership while preserving generated TypeScript, JavaScript,
declaration, and source-map bytes. Template rendering runs inside the Rust compiler during
project generation; consumers need no additional build tools.

The Rust code-generation crate is now `linguini-codegen-ecmascript`, covering both JavaScript and
TypeScript. Update Cargo dependencies and use the `linguini_codegen_ecmascript` import path. The
existing target-specific API names and generated module contracts are unchanged.

Backend-independent type models, formatter/plural requirement analysis, and transitive message
dependency selection now live in `linguini-codegen`. The ECMAScript backend depends on this
shared crate and re-exports `TypeModel`; its renderers, target bindings, and templates stay in
`linguini-codegen-ecmascript`.

Numeric, date, digit, plural-operand, and locale-provider helper bodies now render from shared
JS/TS templates during builds. This ownership change preserves their generated source and map
bytes; no generated runtime implementation files are checked into production sources.

Generated declaration imports now use explicit `.js` module paths. Strict TypeScript consumers
can resolve JavaScript output through its adjacent `.d.ts` files with `allowJs = false`,
including NodeNext projects. Bundler resolution remains supported.

`linguini build --emit-dir DIRECTORY` can additionally generate into build output directories
without editing `linguini.toml`. The option is repeatable; duplicate directories are coalesced,
and overlapping or unsafe locations fail validation before generated trees are written.

Compiled date fields `b` and `B` now use the pinned fixed/flexible day-period rules instead of
substituting AM/PM for every value. For example, English `B` at 09:30 emits “in the morning”, and
`b` can emit “noon” or “midnight”. Exact points follow the displayed time precision, with midnight
at the beginning of the day. Localized labels, missing-label fallbacks, intervals, and widths
resolve during generation; no CLDR rule tables or interpreter are added to runtime output.

Gregorian date field `y` now formats the year within its era: astronomical year zero displays
as 1 BCE, and negative years count backward within BCE. Widths of three or more digits now
zero-pad to the requested minimum; `yy` keeps its two-digit truncation. For example, `yyyy G`
formats year 1 as `0001 AD`, and year zero as `0001 BC`. Year and era formatting share one UTC
year read, and date requests containing only a padded year select the padding helper correctly.

Vite and TypeScript adapters now depend on `@antepodeum/linguini-project` for shared configuration
loading and ECMAScript layout validation. Existing valid TOML paths and adapter entry points are
preserved; malformed layout fields now fail consistently before native generation in both hosts.
No application change is required. Source checkouts resolve the shared package through local pnpm
overrides; published adapters depend on its pinned release version. Publish the shared project
package before the adapters for a new release. The module-configuration migration above removes `[web]`.

VS Code highlighting now comes entirely from the shared Rust language pipeline. The Linguini
TextMate grammars and their regex dependencies have been removed. Keep semantic highlighting
and the matching native server enabled; existing theme scope mappings still apply. Markdown
Linguini fences use the same native token classification. Quotes no longer auto-close in locale
text because they can be literal characters; explicit quote surrounding is retained.

The CLI adds `highlight <file.lgs|file.lgl>` for versioned JSON token output, also available through
the `linguini/highlight` LSP request. Site examples use this output at refresh time and check its
source hash during ordinary builds. Generated highlight HTML lives only in `.svelte-kit`.

Highlight and LSP source positions now recognize CR-only line endings as well as LF and CRLF.
Multiline token spans exclude each line terminator, and UTF-16 offsets round-trip in all three forms.

Generated messages now use number, currency, and date formatter results directly, omitting
redundant outer `String` calls. Input coercion, formatter order, exceptions, aliases, and the
public string result contract are preserved. No application changes are required.

Vite now folds missing translations into the selected locale payload at message granularity.
Sparse locales no longer trigger an additional base-locale payload request. Generated message
dependencies, including shared functions and formatter helpers, stay within their owning
application/locale payload. Loader cleanup, HMR, and preload-before-switch remain supported.

All npm package source directories now live under `packages/`. Move source-checkout paths from
`plugins/vite` and `plugins/tsc` to `packages/vite` and `packages/tsc`; update local `file:`
dependencies and scripts accordingly. Published package names and adapter entry points are
unchanged by this directory move. Runtime adapter packages are maintained in TypeScript and
publish built JavaScript and declarations.

The new `@antepodeum/linguini-web` and `@antepodeum/linguini-sveltekit` packages contain reusable
TypeScript runtime adapters. Their options are application runtime values; they are not native
code-generation inputs. Runtime locale sources are explicit capabilities (`pathLocale()`,
`cookieLocale()`, `requestLanguage()`, `localStorageLocale()`). The SvelteKit server entry
creates hooks and serialized request metadata without importing a generated message catalog.
The site and native build integration use these runtime boundaries.

## Client locale loading

Stateful Vite adapters now load the active language by default. Regenerate
the bundler manifest when upgrading the compiler and plugin. The dynamic
client uses top-level await and requires an ES2022-compatible target.
To keep all languages available synchronously, set `locale_loading = "eager"`
in `[targets.ts.bundler]`. Explicit policies still take precedence.

# Language Reference

This reference describes the frozen [Linguini language specification v0.1](./language-v0.1.md).
Any source-breaking change requires a new language version and migration entry.

The committed JSON Schema for `linguini.toml` is exported as
`linguini_config::CONFIG_SCHEMA_JSON`. CI snapshots this schema, generated declarations, CLI help,
and executable examples so public contract drift requires an explicit reviewed update.

`linguini-codegen` owns backend-independent type models, formatter and plural requirement
analysis, exact formatter requests, closure-free inline-function lowering, static decision trees,
and direct/transitive message dependency selection with source provenance. Other code
generators can consume these semantic plans without depending on an output language.
Target backends own identifier escaping, imports, signatures, templates, and runtime
representations; the common production dependency graph excludes backend and browser crates.
Plural category demand merges identical decoded literal outcomes across source locations,
while preserving selector validation and coercion. A category used only as a named or inline
function's selector needs just the distinctions made by its branches. Returning
`{Plural(count)}`, passing the category as a named argument, or reporting it in an unmatched
dispatch error keeps the full classifier.
`PluralRequirements::integer_comparison_bound()` exposes the largest integer comparison endpoint
when `n`/`i` use no modulus. ECMAScript uses number comparisons only when every endpoint is
at most `Number.MAX_SAFE_INTEGER`; larger endpoints and remainder operations retain arbitrary
precision. Accepted input lengths, visible fractions, and compact exponents remain unchanged.
`operand_comparison_bound(Operand::F)` and `operand_comparison_bound(Operand::T)` provide
independent bounds for visible and trailing-zero-trimmed fraction integers. Selected modulo
relations keep their precision requirements; one bounded operand cannot narrow another.
`operand_tail_digits` also proves a decimal suffix width independently for each storage group
when all its relations use power-of-ten moduli. ECMAScript reads only that fraction suffix,
using exact number arithmetic through fifteen digits and bounded arbitrary precision above it.
Whole-fraction nonzero checks and visible/significant digit counts retain their full meaning.
Mixed nonzero full-value or non-decimal-modulo relations prevent suffix projection for that
operand. When a whole-value test compares only against zero, the decision planner can express
it through significant fraction length (`w`) before projecting that operand's decimal moduli.
Backends consuming `PluralDecisionPlan` evaluate the guards before the categories.
`starts_with_integral_guard()` identifies a leading test for a zero fractional value.
It admits `"2.00"`. A test for zero *visible digits* distinguishes that spelling from `"2"`.
Native bundler manifests include `plural_runtimes` only when a selected message closure
uses plural classification. Projects without that demand omit this optional field.

Compiled date fields use `DateFieldKind`, shared by pattern parsing, semantic planning, native
previews, and target backends. `DatePatternPart::Field` and `DateFieldPlan` carry `kind`, and
`DatePatternPlan::fields` records typed field demand. `DateSymbolGroup` supplies the indexing
semantics for selected name tables. Backends match the field variants exhaustively; CLDR field
letters appear at parsing, serialization, and diagnostic boundaries. Rust selects and renders
concrete ECMAScript fragments for fields, literals, and plural-dependent week labels.
Composition joins their expressions without dispatching
on field-operation strings.

`date_field_symbols` resolves selected-calendar month/weekday contexts and widths, AM/PM values, and era
labels through the pinned calendar data before emission. `CalendarFormatData::symbol` provides
the shared data lookup; generated JavaScript receives only the selected literals/name tables.
`day_period_plan` resolves fixed (`b`) and flexible (`B`) day periods into disjoint intervals and
optional noon/midnight points. Missing labels fall back during generation, and adjacent equal
intervals merge. ECMAScript templates emit direct scalar comparisons and literals, reading only
needed UTC clock fields once. Exact points use the precision displayed by the pattern; quoted
field letters do not change that precision. Midnight refers to the start of the displayed day.
Gregorian `y` uses the year within its era (1 BCE is year 1), shares the original year with `G`,
and pads to the requested minimum width. Only `yy` truncates to the last two digits. Year-only
padding requests select their padding helper during generation.
`DatePatternPlan::for_request` resolves static calendar selection, patterns, and field demand
together. Its `calendar_year: CalendarYearPlan` selects linear year arithmetic, Japanese
era boundaries or the Indian national calendar. `IndianDate::from_gregorian` converts a local
Gregorian date to Saka fields before week, month and era formatting.
`date_request_calendar` provides the pinned record to other backends; missing/unsupported calendars return structured errors.
`date_request_pattern` selects/composes the requested widths or resolves an exact pinned skeleton
ID or unambiguous same-field width match, returning a structured result; `compile_date_pattern`
parses CLDR quoting and validates supported field widths before target emission. UTC zone
fields become selected localized name/GMT-zero literals or the specified ISO-zero literals;
adjacent literals merge. Unsupported fields and unclosed quotes return structured errors with
UTF-8 byte offsets. Generated formatters receive no raw pattern or zone-name catalog.
For named zones, `compiled_time_zone_names` resolves locale data and metazone periods.
`TimeZoneNames::comparison_zone` selects the locale's regional reference zone when
it differs from the requested zone. `partial_location` qualifies the generic name
with the country's name or the exemplar city in the locale's preferred order.
The shared planner reduces names to literals, offset choices, or `ZoneNameInterval`
values when the same offset has different names over time. When the generic name
depends on another location's clock, `ZoneNameSchedule` retains only changes in
the displayed text. Its optional annual rules use the weekday of March 1 to
select the transitions that apply in a given year.
See [UTS #35 v48.2 day-period rules](https://www.unicode.org/reports/tr35/tr35-78/tr35-dates.html#Day_Period_Rules).

Web and framework integrations have separate runtime owners.
`@antepodeum/linguini-web` owns reusable URL, resolver, cookie, and request operations.
`@antepodeum/linguini-sveltekit` supplies runtime hooks and request context. These TypeScript
packages are configured in application code.
Cookie serialization is an explicit `serializeLocaleCookie(web, locale, input)` import from
`@antepodeum/linguini-web`; server writes use `persistLocaleCookie(web, target, locale, input)`
from `@antepodeum/linguini-web/server`. The metadata/routing object holds normalized policy,
without owning those implementations. HTTP adapters can compose these helpers. SvelteKit binds
`event.cookies.get/set` itself, writes before `resolve`, and uses framework redirects. Its
`persistCookie` option is a boolean (default enabled when policy writes cookies), and optional
switch endpoints use `switchRoute`. Applications do not supply a persistence provider.
Framework cookie getters supplied by an adapter are authoritative, including pending updates
and deletions; the web resolver does not re-parse a stale request header in that case.
For `secure: "auto"`, cookie helpers select the per-call origin, configured environment origin,
then browser location. Explicit per-call secure flags and fixed cookie policies retain priority.
Configured environment origins must be absolute HTTP(S) strings or URL objects without
credentials. Both web constructors validate them at startup; omitting the origin preserves
request/browser defaults and per-request URL error handling.

`linguini-codegen-svelte` emits project imports and types backed by the reusable
`@antepodeum/linguini-svelte` runtime. The ECMAScript backend remains independent of framework
and web adapters. SvelteKit server hooks are configured through its npm runtime package.

`@antepodeum/linguini-project` owns frontend configuration reading and project-relative path resolution.
Its `./ecmascript` entry derives the same layout for asynchronous Vite and synchronous `tsc` hosts,
including generated/source roots, locale loading and finite dynamic uses. Frameworks
and compiler APIs remain in their adapters. The language-neutral entry has no framework imports.
It reads neutral project paths and target settings. Runtime adapter configuration is loaded by
the application and its ordinary frontend module graph.

Framework build adapters live with their owning npm packages: Svelte uses
`@antepodeum/linguini-svelte/vite`, SvelteKit uses `@antepodeum/linguini-sveltekit/vite`,
and Vue uses `@antepodeum/linguini-vue/vite`. React's TSX compiler composes the generic
`@antepodeum/linguini-vite` entry directly. The Vue and React Vite integrations select base-locale
`lgl` leaves. The runtime adapters also support a locale selected per request.

For [React](../packages/react/README.md), [Solid](../packages/solid/README.md),
[standalone Svelte](../packages/svelte/README.md#server-rendering-with-a-page-catalog)
and [Vue](../packages/vue/README.md), the provider accepts the generated entry
or a catalog created with `@antepodeum/linguini-web/catalog`. Supply one loader
per locale for the namespaces used by a page. Prepare the active locale before
rendering and again before hydration. Compiled messages can be cached across
requests. Each request owns its locale and subscriptions.

[Next.js](../packages/next/README.md), [TanStack Start](../packages/tanstack-start/README.md)
and [Nuxt](../packages/nuxt/README.md) read the locale from the route. Switching
language preserves the other route parameters, query and fragment. Scope the
catalog imports to the current page to keep unrelated messages out of its payload.

`linguini-codegen-vite::VitePlan` owns physical message/semantic leaves and manifest generation.
The host compiler supplies validated application usage and explicit runtime-helper descriptors;
Vite planning has no Svelte or SvelteKit dependency. A plan can emit into multiple output roots,
with source-map paths rebased through the shared portable-path calculation. Integration templates
use `EcmaTemplateEngine` for the same strict context and literal-escaping policy as the backend.

`ValidatedEcmaProject::try_new` checks plural data against the lowered locale's actual plural
operations. Known locales with available direction/formatter data can build numeric or literal
messages without a plural rule set, as with `ccp`. A required missing rule set produces
`MissingPluralRules` during construction, before artifact emission.

Public parameter types lower into `linguini_codegen::TypeModel`, also re-exported by
`linguini-codegen-ecmascript`. The ECMAScript backend owns identifier escaping, TypeScript and
JSDoc rendering through `render_typescript_type` and `render_jsdoc_type`, templates, and module
emission. Primitive types and enum literal unions use one canonical type-expression template
for schema declarations, schema JSDoc, locale JSDoc, and selector annotations.

`linguini_cldr::ProjectLocalePlan` owns project fallback matching and the finite pinned
locale-resolution table. It preserves declared spellings, exact-name precedence, CLDR parents,
aliases, pinned source/default-content locales, likely scripts, and the optional base fallback.
Declared tags are canonicalized once per plan. The ECMAScript backend renders these results through its locale templates; this
shared model contains no JavaScript syntax or web routing/persistence policy.
Generated `normalizeLocale(value)` returns the configured locale identity for supported aliases
and case variants, or `undefined` for unknown/non-string values. `isLocale(value)` narrows only
an exact configured identity. For example, a project declaring `ar` normalizes `ar-EG` and
`ar-001` to `ar`; neither regional tag passes `isLocale` unless explicitly declared. Normalize
external values before using them as a typed `Locale`. This is a finite pinned lookup, not a
matcher for every possible BCP 47 extension or undeclared private-use tag.
Importing only `isLocale` lets bundlers drop the alias table. Projects with one text
direction also get a constant `getTextDirection`. Treat the exported `locales` tuple
and `localeDirections` as read-only.
The existing `linguini_codegen::ProjectLocalePlan` type remains a forwarding facade with the
same methods. CLDR owns the implementation, allowing source tools to reuse it independently of
code generation.
Native build and `generate` previews share a validated project-IR loader and this locale plan.
Declared CLDR parents precede the project base. An exact declared spelling retains its own
source and parent chain when a canonical sibling is also declared; it does not inherit that
sibling's missing messages. Both commands apply the same schema, namespace, and IR checks.
Physical message compilation also prefers the declared spelling for contents, source provenance,
and helper bindings. Canonical locale metadata remains normalized.
`compose_locale_modules` applies the resolved modules from base to highest priority. It replaces
whole declarations while keeping their first position, retains every source origin, and marks
overrides. The host validates the resulting locale against its schema before artifact emission.

Native `check`, `build`, and `generate` also resolve globals inherited from that source chain.
A locale can use an inherited form, enum, variable, or function without redeclaring it. A nearer
source owns the whole declaration; missing form attributes are not merged from lower-priority
sources. Translation coverage still describes messages present in the current source file.
`override` can replace an inherited declaration. Repeating a declaration with
`override` in the same locale file is an error, even if its kind changes.
`SchemaDatabase::analyze_locale_with_fallbacks` accepts ordered fallback ASTs as signature context
while diagnosing the current source. Each fallback source must also be checked independently.
`linguini_analyzer::inherited_locale_globals` exposes that same borrowed declaration selection
with its owning parsed source. `linguini_schema::locale_navigation` indexes the current source
against those globals and retains declaration ownership separately from current-file occurrences.
The existing single-source occurrence API keeps its behavior.

Editor definitions, references, and rename use this context for inherited variables, functions,
and locale enum types. A nearer declaration owns the whole name; unrelated namespaces, duplicate
fallback sources, and overridden declarations are excluded. Rename rejects conflicting effective
global names. Function calls retain function identity inside same-named lexical bindings, while
bare references retain the binding. Unsaved current buffers and fallback configuration changes
participate in each navigation snapshot. Standalone documents infer no fallback chain.
Renaming is refused when an inherited body's reference binds to different declarations in its
consuming locales; changing that shared source would change another locale's behavior. Renaming
the container or unrelated globals remains available. `LocaleDeclaration::span()` supplies the
original declaration scope, including its body, with override wrappers unwrapped.
Typed form-property navigation remains outside this declaration-ownership improvement.
Navigation results retain source URIs, spans, and declaration flags. Parsed documents stay in
the immutable navigation snapshot; resolving many matches does not copy their source text into
each result.

`linguini_ir::qualify_locale_module_in_context` qualifies one fresh source against its composed
relative globals and schema, preserving the loader's guarded merge order and original source IDs.

The ECMAScript backend gives private locale variables and local functions a separate binding
policy from public messages and types. A function named `String`, for example, receives a readable private name
such as `__lgl_name_$String`, so its body can still use JavaScript string conversion. Ordinary
globals, standalone modules, physical semantic imports, and calls share that binding. Source
function names, public message/enum exports, argument keys, and property spellings stay intact.
A locale variable named `undefined` likewise receives a private binding, keeping numeric helper
sentinels intact in standalone output. References distinguish declared globals from lexical
inputs, so an inline binding with that source name still reads its own value.
Public message and namespace exports also keep source names such as `formatNumber`,
`normalizeMessageArgs`, `namedMessageArgs`, `String`, and `lgl`. Their local JavaScript bindings use collision-safe
names when necessary; static export aliases and explicit default-catalog fields preserve the
public API without adding runtime dispatch. Declaration imports, overloads, and default-catalog
types share the same binding model. Private functions and variables also leave inline formatter
helper names available in standalone output.
The shared argument helper uses an anonymous dictionary annotation so a source enum or alias
named `Record` keeps its public name without shadowing a TypeScript utility type used by the
helper. The annotation is erased by bundlers and adds no runtime operation.
Numeric helper typedefs likewise use reserved compiler names `__lgl_Numeric` and
`__lgl_Decimal`. Source types named `GeneratedNumeric` or `GeneratedDecimal` retain their
public names in shared declarations and standalone message signatures.
The public Rust `generate_plural_function` API shares this export model. A requested name such
as `String`, `Number`, or `throwInvalidPluralNumber` keeps its valid public export name while
its local binding leaves runtime helpers and intrinsics available. Keywords and qualified names
use the backend's normal safe-identifier mapping (for example, `a.b` becomes `__lgl_name_a$b`).
Ordinary classifier names such as `pluralRu` retain their output; category strings, input
validation, and category passthrough keep their existing contract.

The Rust SDK's `compile_message_module` specializes its private classifier to the category
distinctions used by that message and its dependencies. Consumers share one combined classifier.
Explicit `Plural(value)` results retain all categories; input validation and category-name
inputs retain their meaning. Vite page payloads combine the demand of their selected message
closures in the same way, including additional payloads loaded by lazy actions. Each locale
runtime contributes one selected classifier. Physical modules retain shared runtime imports;
the page compiler selects their private classifier while preserving formatter exports.

Programmatically constructed IR can contain type names outside native syntax's PascalCase
rules. The ECMAScript backend allocates separate type identifiers for
[predefined TypeScript names](https://github.com/microsoft/TypeScript/blob/v5.8.3/src/compiler/checker.ts#L45415)
and words that make type declarations or references ambiguous. For example, a source type
named `string` exports as `__lgl_type_string`, while the source primitive `String` still renders
as TypeScript `string`. `keyof`, `infer`, `readonly`, `unique`, and `as` also receive safe type
names. Existing JavaScript-keyword escaping stays intact, as do valid contextual names such
as `intrinsic`, `type`, and `abstract`. Source names using the reserved `__lgl_` prefix are escaped
first, keeping them distinct from compiler bindings. Definitions, imports, type references,
short aliases, JSDoc, and declarations use the same allocation; values and argument keys keep
their own naming policy. Native syntax's case rules do not change.

Native date types render as `globalThis.Date` in generated JSDoc and declarations. This keeps
`Date | number | string` input semantics and native date helper results independent of source
types named `Date`, including unqualified programmatic IR. The source enum/alias export retains
its own name and values; a source type named `globalThis` also remains independent of the native
namespace. Date values, epoch numbers, and supported date strings retain the same runtime behavior.
These qualified names affect annotations only.



`linguini_codegen::WeekDatePlan` resolves numeric `w`/`ww`/`W` fields for all supported calendars
and canonical `yw`/`MMMMW` wording families. Pinned count-specific patterns retain precedence;
missing families compose selected year/month patterns with CLDR append items and field labels.
`WeekDateKind` distinguishes week-of-year
from week-of-month evaluation independently of request spelling. Its
`IntegerPluralPlan` specializes ordered cardinal rules and projected results over the proven
integer domain 1–53, preserving overlaps while merging equal outputs and removing unreachable
patterns. `for_skeleton` also selects month-week wording over its reachable subset of 0–6,
using the compiled minimum-days rule. `DateLiteralChoice` factors literal-only differences without
changing field order or losing digit-localization proofs. Native previews and target templates share these models;
request selection is available through `week_date_request_plan`.

`linguini_cldr::CalendarFormatData::append_item` exposes pinned `DateAppendItem` records for
compiler-side date composition. Each record contains the CLDR field key, append pattern, and
the locale's field display name. These are compiler inputs; emitters resolve the selected
pattern and quote its label before producing application code.

`linguini_codegen::NumberFormatPlan` resolves the selected number pattern's affixes, grouping
thresholds, decimal scale, precision/rounding, decimal-separator visibility, scientific
symbols/carry result, and padding. `decimal_separator_always` preserves the separator when the
rounded fraction is empty; ordinary optional-fraction plans continue to omit it. The offline
pattern compiler derives this choice from trailing decimal syntax such as `0.`. Generated
functions resolve it during template rendering, while native fraction previews use the same plan.
`can_omit_integer_zero` resolves whether a fixed-fraction pattern can omit its sole integer zero:
`#.0` renders `.5`, whereas `0.0` renders `0.5`. Rounding happens first, so carry to `1.0` retains
the integer. Optional fractions, significant digits, and scientific notation retain their own
integer-display rules. Templates emit the zero test only when selected by the plan.

The offline pattern compiler also accepts ordinary leading decimals: `.00` has two required
fraction digits, while `.##` requires one and permits two. A bare `.` retains an integer digit
and a visible decimal separator. ICU-compatible leading grouping, such as `,##0`, resolves to
the selected group width during compilation. Quoted punctuation remains literal. Fraction-only
scientific mantissas such as `.00E0` are supported: `12345` renders `.12E5`. Their normalized
leading fraction position permits literal fraction rounding without significant-digit scans.

`precision()` returns a shared `NumberPrecisionPlan`: fraction rounding, significant precision,
or unlimited precision. `minimum_fraction_digits()` and `minimum_significant_digits()` resolve
the corresponding padding requirements. Scientific plans retain fixed mantissa widths and
engineering exponent steps: `000.00E0` formats `12345` as `123.45E2`, while `##0.00E0` formats
it as `12.3E3`. `#E0` and `###E0` retain unlimited precision. Rounding increments that change
the exponent round the original mantissa at its new scale.

`NumberPatternPart::max_integer_digits` is `Some(width)` for fixed-digit scientific patterns,
including optional integer placeholders; ordinary and explicit significant-digit patterns use
`None`. Ordinary decimal output retains its complete integer. Prefer `NumberFormatPlan::new`
to constructing its nested scientific plan directly.
`NumberScientificPlan::integer_digits` is zero for fraction-only mantissas. Bare `.E0` selects
unlimited precision with a visible separator; `.00E0` and `.##E0` retain their required fraction
digits and adjust the exponent after rounding carry.

Its nested affix/grouping/scientific models contain semantic values; target backends own helper
names, identifier escaping, and template projection. `NumberFormatPlan::currency(locale, &CurrencyOptions { code, accounting, display, usage })`
also resolves currency style, display symbol, separators, fraction precision, and
rounding. It selects the complete pinned `alphaNextToNumber` alternative when the symbol's
boundary facing the number is a Unicode letter. Selection happens before target rendering;
no symbol classification or pattern selection runs in the generated formatter. No ECMAScript
syntax or template engine belongs to this plan.

Formatter options are shared semantic types in `linguini_core::formatting`: `Formatter`,
`NumberStyle`, `CurrencyOptions`, `CurrencyDisplay`, `CurrencyUsage`, `DateOptions`, `DateFormat`,
`DateStyle`, and `DateCalendar`. `CurrencyCode` and `DateSkeleton` validate open source values;
`UtcOffset` validates fixed zones. Lowering resolves known source spellings once, preserving
invalid annotations separately for diagnostics. Planners and backends consume the typed
variants. Formatter/option/value completion uses this same vocabulary. Write identifier values directly,
for example `@currency(code = EUR)` or `@number(style = percent)`. Quote values containing
punctuation, such as `@date(time_zone = "+05:30")`. Currency suggestions come from
`compiled_currency_codes()`, the pinned CLDR catalogue; well-formed unknown codes retain
the documented CLDR DEFAULT behavior. Date skeleton suggestions come from the selected calendar
and document locale. Schemas use the CLDR root locale. You can also type a skeleton composed
from supported fields.

Numeric pattern affixes use `NumberAffix::Literal`, `CurrencySymbol`, `CurrencyCode`, or `Parts`.
An unquoted `¤` uses the selected display symbol, `¤¤` uses the ISO code, and
`¤¤¤¤¤` uses the locale’s narrow symbol. Quoting the signs preserves them as text.
For example, the English CAD markers resolve to `CA$`, `CAD`, and `$` with standard display.
For custom patterns, pass the symbol and code to `NumberFormatPlan::new_with_currency_code`.
A code or narrow slot requires a currency code. The marker nearest the number determines
letter-boundary pattern selection. Width three (plural display names) is still unsupported.

Native numeric previews accept the shared rounding plan's decimal increment without the former
`u16` limit. Fraction precision uses the selected quantum; significant precision uses unit
rounding. Input expansion limits remain enforced independently of the increment's width.

Schema path selection, locale-to-schema projection, root/nested namespace projection, and the
documented nested message tree also live in `linguini-codegen`. Declaration order and source
identity survive projection; target backends render the resulting messages/types themselves.

`form_dispatch_plan` and `function_dispatch_plan` lower IR branches into the common `Decision`
model. Backends project selectors and text at build time, before equivalent results are merged.
Named payloads do not add dispatch dimensions; missing dimensions preserve `undefined`, `_`, then
`other` precedence. A selected runtime dimension remains observable even when its bodies merge.
The ECMAScript backend supplies selector syntax and renders direct branches through templates.

`semantic_symbol_span` and `semantic_symbol_source_ids` provide effective declaration provenance
for individual locale symbols. Dependency slices and semantic artifacts share recursive source
collection for text, call arguments, inline inputs, nested dispatch, and form values. Source IDs
are sorted and deduplicated; replaced declarations do not contribute stale origins.

Structured imports and re-exports share one module-edge template, including aliases, namespace
imports, and declaration-only type edges. JavaScript output excludes type dependencies before
rendering; module order, literal escaping, and source-map line positions remain stable.

Rust codegen integrations can call `generate_schema_files` to obtain the schema-owned
`shared.js` checked-JavaScript runtime and `messages.js` type boundary together with their `.d.ts`
declaration companions. `EcmaGeneratedFile` records each generated path and its contents.
This API includes the entire schema. For a project with an explicit message selection,
use the project's `messages.js` and `messages.d.ts` to keep the selected namespace shape.
Runtime compilers emit JavaScript; TypeScript consumers use adjacent declarations from the same
semantic type and signature models. Separate TS implementation emitters have been removed.
Physical message compilers reuse the project emitter's constant/function templates, and module
exports and imported JSDoc typedefs share syntax templates across locale and semantic artifacts.
Rust selects the template fragment for each message expression. Consecutive literal text
segments become one escaped JavaScript string. Calls and form lookups preserve their original
order among placeholders.
Declaration signatures and JSDoc are rendered from the common message-call model through
build-time templates. The schema-owned contract and locale declarations share namespace-type
rendering with per-message and group provenance.
Schema argument helpers also derive JSDoc and declaration signatures from one shared description,
including mutable/readonly array overloads and validated-record results.
Project provider/configuration and locale-metadata signatures likewise share one description
for JSDoc and declarations. Both type surfaces expose the schema-owned, recursively readonly
message catalog, including parameterless values and nested namespaces.
Generated internal bindings retain readable source names and qualified components when safe.
Reserved compiler prefixes and ambiguous identifier spellings are encoded deterministically to
prevent collisions with source declarations. These internal names are not a public import API.
Argument-key tables use the same scoped naming rules as form bindings: for example,
`__lgl_keys_shop$label` retains the qualified source name without nested compiler prefixes.
Unnamed form selectors keep `value` when it is safe, with deterministic numeric suffixes when
branch references or the configured plural helper use that binding. Function and form selectors
share reference discovery and allocation. Explicit source parameter names remain intact unless
they would shadow a required function, formatter, or runtime helper; private bindings then use
readable numeric suffixes. Named-object keys and declaration signatures keep the source names.
Named function calls retain precedence over same-named parameters, and a call does not inherit
that parameter's implicit display formatter.

Callable enum rows may also expose attributes named `name`, `length`, `caller`, `arguments`,
or `__proto__`. These are own data properties; they do not replace the callable row's prototype
or prevent it from loading. Attribute initializers retain their source evaluation order.

Native filesystem qualification uses the same lexical rules for message, function, form, and
inline parameters. Rust project loaders use `linguini_ir::qualify_locale_module` with the
corresponding freshly lowered schema before merging namespaced locales; the schema retains
ownership of message signatures. `qualify_module` remains available for schema and self-contained
module qualification.

JavaScript output with declaration companions can be consumed by strict TypeScript projects
without `allowJs`. Declaration imports use explicit runtime `.js` paths for NodeNext and
Bundler resolution. A build that emits application code with `tsc` must also deliver the
generated JavaScript files to its runtime output directory.
The [TypeScript build adapter](./typescript.md), `@antepodeum/linguini-tsc`, integrates native
generation with regular, incremental, solution, and watch compilation. It prepares generated
declarations before checking dependent projects and delivers runtime code after successful
compilation, including message-only updates that TypeScript considers up to date.

Build integrations can pass repeatable `--emit-dir DIRECTORY` arguments to `linguini build`.
The configured source output remains available for type checking, and each additional
project-relative directory receives generated modules, declarations, and source maps from the
same validated project. Maps resolve the original Linguini files from each output depth.
Output directories must be disjoint and follow the configured output's ownership and path rules.
Builds preserve unchanged owned files and their timestamps, including declarations and the
ownership manifest. Text-only message edits therefore do not invalidate TypeScript's type inputs.
Changed and stale files still use the ownership-checked transaction and rollback; missing owned
files are restored on the next build.

`linguini build --no-bundler` emits the regular ECMAScript entry points, locale modules,
source maps and configured declarations. Use it when your app imports compiled modules
directly. It skips application scanning and removes previously generated Vite artifacts
from the full output roots. Run a normal build before using the Linguini Vite plugin.

Each top-level message namespace also has an independent loader under
`catalogs/`. For a page using `shop`, import `shop.js` from that directory
and pass its default export to [`createPageCatalog`](../packages/web/README.md#route-specific-catalogs).
The language list follows the generated project. Calling
`await catalog.prepareLinguini("fr")` imports the French shop module and
its dependencies. Direct imports of `index.js` keep their existing behavior.

`linguini build --emit-declaration-dir DIRECTORY` updates only `.d.ts` artifacts and their maps
in an additional output root. It retains existing owned runtime artifacts there, removes stale
owned declarations, and preserves unowned files. This lets a compiler integration prepare types
for referenced projects before compilation, then deliver runtime code after successful checking.
Declarations must be enabled for this option; the usual containment and ownership rules apply.

Rust integrations construct `ValidatedEcmaProject` from typed schema/locale inputs and
`EcmaProjectOptions`, then compile its artifact descriptors. The project selects pinned plural
rules from the operations used by each message closure. For a separate classifier from canonical
`linguini_cldr::PluralRules`, use `generate_plural_function`; this does not configure project
compilation.

Low-level `EcmaModule` imports and re-exports accept semantic names, without source quoting.
For example, `EcmaNamedImport::new("display-name", "label")` imports the string-named export into
`label`. The shared renderer escapes arbitrary export names and re-export aliases, including
empty names and embedded quotes or line breaks. Import-local names must be valid JavaScript
binding identifiers. JavaScript and declaration edges use the same name model; type-only edges
remain absent from JavaScript output.

Runtime artifact descriptors carry canonical `.js` module paths. Use descriptors returned by the
validated project; manually constructed records must follow the same path contract. Runtime
artifact compilers enforce this suffix. Declaration companions are generated separately from
the shared type and signature models.

Bundler integrations enumerate `locale_runtime_artifacts` from a validated project, then compile
each artifact with `compile_locale_runtime_artifact_module`. Runtime artifacts share helper-demand analysis,
canonical CLDR inputs, artifact source identities, and source-map ownership.

Integrations that need aggregate locale symbols enumerate `locale_globals_artifacts`, then compile
each artifact with `compile_locale_globals_artifact_module`. Local enums, variables, forms, functions,
runtime-helper imports, checked JSDoc, and source maps come from the same semantic models used
by physical semantic leaves. Locales without global symbols do not produce an artifact.

Locale implementation integrations enumerate `locale_artifacts`. Each effective locale produces
its selected namespace artifacts followed by one barrel artifact; metadata retains deterministic
paths and ordered fallback-composed source identities. Compile with
`compile_locale_artifact_module` to keep
message values/callables, positional and named calls, recursive namespace exports, runtime/global
imports, defaults, and source maps consistent across direct and bundler emission.
Namespace modules import only the global values directly referenced by their messages.
Re-export-only barrels and static namespaces omit global runtime imports. The shared
`direct_message_dependencies` and `direct_symbol_dependencies` planners distinguish direct
edges from transitive dependencies, follow aliases, and preserve simultaneous inline-input
scope. Alias-typed form references use the resolved form's runtime binding while declarations
retain the source alias.

Project entry integrations enumerate `project_artifacts` on a validated project. The locale
metadata artifact precedes the public index artifact. Compile either with
`compile_project_artifact_module` for
`locale.js`/`index.js` code and source maps. The index loads the base locale eagerly,
prepares other locales on demand, deduplicates concurrent loads, and permits retry after failure.
Generated-only entry maps have no source records. `generate_project_files` renders the same
artifact plan without map companions; `compile_ecmascript_project_files(project, sources)` adds
owned source maps and validates all source identities before rendering.
Mapped output includes adjacent `.d.ts.map` files for locale namespaces/barrels, project entries,
and thin Svelte bindings. Locale declaration messages, nested members, and public type aliases
retain their schema documentation and source positions. The `@antepodeum/linguini-tsc` integration
copies and rebases declaration maps along with their `.d.ts` files without requiring `allowJs`.

Web routing, locale-source capabilities, cookie/storage persistence, links, and request handling
belong to the maintained TypeScript npm adapters. Use `createWebRouting` from `@antepodeum/linguini-web`
for localized links, rerouting and controls when the locale is already known. Use
`createWebLocaleI18n` with explicit resolvers for request handling. `createWebI18n` adds
message-enabled request contexts. Browser controls and server switch handlers live in the
package's client/server entries. Accept-Language preference selection shares normalized ranges
and scalar winner state, preserving quality, specificity, exclusions, and configured locale order.
Application policy stays in TypeScript modules and hooks; it does not select message artifacts.
See [web and SvelteKit integration](./web-sveltekit.md) for the runtime configuration and imports.

Svelte-specific state, message providers, controls, effects, and loader cleanup belong to
`@antepodeum/linguini-svelte`. SvelteKit request handling and request-local locale integration
belong to `@antepodeum/linguini-sveltekit`. Their Vite entries compose the framework-independent
`@antepodeum/linguini-vite` integration.

Rust's `linguini_codegen_svelte::compile_svelte_locale_module(host)` and
`compile_svelte_module(host)` emit thin project-specific imports and type bindings. The optional
host module selects the runtime adapter import. `generate_project_files` combines these bindings
with declaration/map companions through `SvelteProjectOptions` and the source-map setting.
The runtime implementations remain in their owning npm packages.

Linguini has two file types:

- **`.lgs`** — schema. Defines message signatures, enums, and type aliases.
- **`.lgl`** — locale. Implements messages for one locale.

---

## Schema (`.lgs`)

### `enum`

Declares a set of named variants. Names are PascalCase. Variants are lowercase.

```lgs
enum Fruit  { apple, pear, orange }
enum Size   { small, big }
```

### Type aliases

Built-in primitive types are `String`, `Number`, `Decimal`, `Date`, and
`Boolean`. They are represented internally by `TypeKind`, so parser, analyzer,
IR, and codegen share one canonical type list.

Attach a formatter to a primitive type to make formatting part of the schema
contract. Locale files can then interpolate the value directly; generated code
applies the schema formatter automatically.

```lgs
type Money     = Decimal @currency(code = EUR)
type ShortDate = Date    @date(style = short)

checkout_total(amount: Money, created: ShortDate)
```

```lgl
checkout_total = Total {amount} on {created}
```

Locale authors can still override formatting at the interpolation site:

```lgl
checkout_total = Total {amount @number} on {created @date(style = long)}
```

Primitive `Number`, `Decimal`, and `Date` parameters also get schema-owned
defaults even without aliases:

```lgs
summary(count: Number, total: Decimal, created: Date)
```

```lgl
summary = {count} items, {total}, {created}
```

The compiler resolves each used formatter request against pinned CLDR data at build time.
Generated JavaScript contains specialized functions for those requests, with static symbols,
precision, grouping, affixes, and date/time widths compiled into the implementation. Calls pass
only their input value; generated code carries no CLDR pattern interpreter or runtime option
object. Unused formatter requests and helper operations are omitted. Scaling, scientific
notation, significant rounding, and significant padding are selected independently from the
compiled numeric plans. Rounding helpers embed their precision and increment, share identical
plans, and avoid revalidating those static choices at runtime. Unit rounding only constructs a
bigint when a carry is necessary. Fixed-width currency fractions skip optional-digit trimming.
Scale shifts and significant-digit widths are compiled into selected helpers. Date padding and
digit helpers are selected from the actual compiled fields. The regression corpus checks each
operation in isolation against executed generated code and an exact rational rounding oracle.
Significant rounding retains the expansion bound for precision derived from the input value;
static CLDR choices are validated during generation.
Date symbol selection distinguishes formatting `M` from standalone `L`, narrow month/weekday
names, short weekday names, and locale/width-specific AM/PM and selected-calendar era labels. Identical
name tables across selected date formatters in a locale runtime share one binding. Widths and
contexts with different values retain separate tables. These choices follow the
[pinned CLDR date-field rules](https://www.unicode.org/reports/tr35/tr35-78/tr35-dates.html#Date_Field_Symbol_Table).
Formatting `E`/named `e` weekday symbols and standalone `c` symbols retain their own contexts.
Full Finnish and Inari Sami dates therefore use their standalone weekday names.
Quarter fields `Q` and standalone `q` compile to UTC month arithmetic for numeric widths
and the selected four-name vector for abbreviated, wide, or narrow widths. Numeric widths
use the locale's selected digits; narrow names remain pinned symbols. Equal vectors share
one binding. Quarter skeletons such as `yQQQ` and `yQQQQ` need no month or weekday name data.

Date digit substitution compiles the selected symbols into one shared callback. BMP symbols use
direct string indexing; consecutive supplementary symbols use direct code-point arithmetic, and
other mappings compile to direct branches. Number and date rendering share that lookup template.
Generated calls do not parse/validate numbering-system data, allocate symbol arrays per field,
or pass an alphabet on each call. `decimal_digit_symbols` validates ten Unicode scalars before emission;
`contiguous_decimal_digit_zero` proves consecutive ranges. The shared
`can_localize_date_result` proof selects one substitution pass when every literal and possible
text label is free of ASCII digits. Patterns with literal digits or labels such as `Q1` retain
substitution on numeric fields alone, preserving the text.

Pinned `availableFormats` IDs such as `yMMMd` and `Hm` are selectable with `skeleton`.
Unambiguous same-field width adjustment, date/time composition, and fractional seconds
resolve during generation; emitted formatters contain the selected operations and literals.
`calendar` selects Gregorian (default), ISO week, Buddhist, ROC, Japanese or Indian calendar rules.
The `time_zone` option accepts UTC, fixed offsets, and IANA zone names.
See the formatter options below for matching rules and limits.
Numeric grouping uses a direct string loop compiled for the selected primary/secondary widths,
with separate output for equal widths and no group array, reversal, or join. Executed cases cover
width boundaries, padding, Unicode separators, negative zero, and the decimal input-size limit.
Known mandatory fractions concatenate directly. Non-scientific integer-only plans omit the
fraction and formatted-value bindings, retaining grouping, digit localization, signs, and padding.
Optional and significant-digit plans retain their required runtime decisions.
Number, currency, and date formatters reuse one compiled replacement function per digit
alphabet. ASCII-only output omits this helper.
Plural predicates also compile during builds: only required scalar operands are produced at their
first use, common guards are shared, and modulo results are calculated once. Comparisons use
direct conditions without per-call operand objects or range arrays. Fraction-digit counts do not
construct decimal strings or bigints. When all integer relations inspect decimal moduli, the shared
plan selects only the needed suffix digits. Suffixes up to 15 digits use exact number arithmetic;
wider suffixes and full integer/fraction values use bigint arithmetic. The largest selected modulus
is omitted because the suffix is already its remainder. Input bounds and visible-fraction semantics
are preserved, and discarded leading digits or large zero suffixes are never expanded into bigints.
Native CLDR predicates compare the integer and fractional operands directly, including integer
remainders above 2⁵³.
Russian distinguishes `"1"` (one) from `"1.0"` (other). Its compiled classifier tests whether
the expanded spelling retains fraction digits before reading its last two integer digits.
When shared planning also proves that native integers satisfy the fractional/compact guards and
only integer suffix relations remain, safe integer `number` inputs calculate that suffix directly.
They perform no string conversion or regex matching. Strings, bigints, fractional/unsafe numbers,
category names, and caller objects retain their existing validation and coercion behavior.
If the compiled decisions have no remaining guards or category tests, every finite native number
returns the known category directly, including fractions and unsafe integers. Its decimal expansion
fits the input bound. The unreachable native-number parser is omitted; other representations keep
canonical syntax validation, coercion, and the 8,192-digit limit.

The formatter list is canonical:

| Formatter   | Applies to                |
| ----------- | ------------------------- |
| `@number`   | `Number`, `Decimal`       |
| `@currency` | `Number`, `Decimal` alias |
| `@date`     | `Date`                    |

Explicit formatters also apply to function arguments and inline payload inputs:
`Echo(value @number)` and `fn(copy: value @number) { _ => {copy} }` pass a formatted
`String`. Formatting runs once, in input order, before the callee or branch executes; unused
inline payloads are still evaluated. Automatic display defaults do not format a value merely
because it is forwarded. Invalid nested formatter names, options, and input types are diagnosed
before code emission.

Native sample rendering reuses the generator's default-formatting and inline-capture lowering.
Schema display defaults survive inline bindings and captures; named function payloads retain raw
text unless their body requests formatting. Each locale is prepared once for all sample cases.
Enum aliases resolve to their underlying form implementation for property access, callable forms,
and forwarded payloads.

#### Formatter scope and fallback

The generated formatter is intentionally smaller than the full ICU/ECMA-402
surface. Current guarantees are:

- `@number` formats finite `number`, `bigint`, or decimal/exponent strings. It
  preserves decimal precision up to 8,192 expanded digits. Safe integer numbers and
  bigint inputs bypass decimal-text parsing; other inputs retain decimal/exponent
  validation and the same size limit. Negative zero remains signed. It applies the
  locale's CLDR decimal affixes, minimum/maximum fraction digits, primary and
  secondary grouping, the minimum grouping threshold, decimal separator, group separator, and the locale's
  default numeric numbering-system digits from pinned CLDR data. Negative affixes retain
  localized minus signs and bidirectional marks, including for negative zero. Grouping follows
  the [pinned CLDR threshold](https://www.unicode.org/reports/tr35/tr35-78/tr35-numbers.html#Number_Patterns):
  Spanish `1000` remains ungrouped, while `10000` becomes `10.000`. The native preview
  applies the same digit symbols to number and currency bodies, preserving literal affixes.
  When unit rounding leaves the canonical digits unchanged, it reuses that record and skips
  optional trimming. The formatter still supplies its required minimum fraction digits.
  `@number(style = percent)` instead selects the locale's pinned percent pattern. It scales
  the exact input by 100 before rounding, retaining localized percent placement, spacing, signs,
  grouping, and digits. For example, English `0.125` becomes `13%`; the input is a ratio.
  `@number(style = permille)` uses the same locale layout and precision with the pinned
  per-mille symbol and scaling by 1000. English `0.125` becomes `125‰`; French uses `125 ‰`.
  Both styles round after exact decimal scaling, so `0.0005` becomes English `1‰`.
  Whole-number patterns use the first discarded digit to decide whether to round up.
  Integer digits stay exact even for ratios above JavaScript's safe integer range.
  The numeric expansion limit also applies after scaling. `style = decimal` is equivalent
  to plain `@number` and shares its generated formatter. `@number(style = scientific)`
  selects the locale's pinned standard scientific pattern; English `1234.5` becomes `1.2345E3`.
  The usual `#E0` pattern preserves the input's mantissa precision, with localized exponent
  symbols, signs, and digits. Pinned locale differences are retained: some patterns surround
  the result with brackets, while Lao and Sinhala omit the exponent.
  `@number(style = engineering)` uses exponent groups of three: English `12345.678` becomes
  `12.345678E3`. It retains locale affixes and fraction/significant-digit requirements, adding
  a minimal exponent where the pinned scientific pattern has none. Exponent symbols, signs,
  and digits remain localized. `@number(style = compactShort)` abbreviates amounts and
  `@number(style = compactLong)` uses words where the locale supplies them. In English,
  `1250` becomes `1.3K` or `1.3 thousand`. Rounding can advance the scale, so English
  `999.5` becomes `1K` or `1 thousand`. The available scales and word forms are locale-specific.
  Use the static style names in aliases, annotations, nested call arguments, and inline bindings.
  The same styles work in previews and SSR.
- `@currency` requires an explicit three-letter ASCII `code`, matched without case sensitivity.
  Omitting it is an error; no currency is selected implicitly. Equivalent
  code spellings and explicit `accounting = false` share the default formatter. The optional static `display = code` uses the
  uppercase ISO code; `display = symbol` shares the default localized-symbol formatter.
  `display = narrowSymbol` selects the pinned narrow symbol with standard-symbol fallback:
  English CAD uses `$` instead of `CA$`. Different currencies may share that symbol. Selection,
  letter-boundary patterns, accounting, cash precision, and rounding resolve during compilation;
  no display dispatcher or symbol table is emitted. `compiled_currency_narrow_symbol` exposes
  the same locale-aware lookup to native backends.
  Equal complete numeric plans within an emitted locale share an internal implementation.
  Exported helper names and checked call types remain available; each formatter application
  retains its own input conversion and exceptions.
  For example, English `@currency(code = USD, display = code)` formats `1.005` as
  `USD 1.01`. Code display retains the currency's fraction precision and the complete
  letter-boundary pattern, including spacing and accounting negatives. It works in aliases,
  annotations, calls, inline bindings, previews, and SSR. It applies CLDR standard or
  accounting affixes, currency fraction digits, rounding increments, spacing,
  and currency-specific decimal/group separators, falling back to ordinary number symbols
  during compilation. Austrian German currency groups with `.`, and Swiss French currency
  uses `.` decimals, independently of ordinary number formatting. Display symbols also come
  from pinned CLDR data during generation, so the output does not query host
  `Intl.NumberFormat`. The native preview
  resolves symbols through that same pinned locale lookup. Letter-boundary alternatives are
  selected as complete CLDR patterns, including their grouping and negative styles. For example,
  English CHF formatting includes a non-breaking space after `CHF`, while USD keeps `$` adjacent
  to the number. Decimal/currency previews consume
  the shared `NumberFormatPlan` for affixes, grouping thresholds, fraction precision, and
  rounding increments, including the effective supplemental currency override. Invalid or
  unsupported internal plan shapes fail explicitly.
  `@currency(code = USD, style = compactShort)` uses the locale's short currency patterns.
  English `1250` becomes `$1.3K` and `999.5` rounds up to `$1K`. Compact rounding also
  applies below the first abbreviation, where the ordinary or accounting layout still
  determines sign placement. The abbreviated amounts use their own sign and spacing rules.
  Choose `display = symbol`, `narrowSymbol`, or `code`. Use the default `style = standard`
  for localized names or cash rounding.
  Static `usage = cash` selects the currency's pinned cash fraction digits and rounding
  increment. For example, English `@currency(code = CHF, usage = cash)` rounds `1.025`
  to `CHF 1.05`; code-display DKK rounds `1.25` to `DKK 1.50`, retaining its two fraction
  digits. CZK cash uses zero fraction digits. Omitted usage and `usage = standard` keep
  standard currency precision. Cash and standard requests share an implementation when their
  pinned precision and rounding are identical. Usage works through the same aliases, calls,
  previews, and SSR paths; other usage values fail validation.
  `display = name` uses the pinned currency name and its placement in the locale. The
  cardinal form follows the rounded amount and its visible fraction digits. For example,
  English formats `1` as `1.00 US dollars` for USD and `1 Japanese yen` for JPY.
  A code with no localized name prints the code. This display uses the locale's ordinary
  decimal sign and grouping pattern with currency separators and precision. It applies
  cash rounding when requested.
  In a native CLDR pattern, `¤¤¤` places the localized name directly in the pattern.
  With USD in English, `0 ¤¤¤` yields `1 US dollar` for `1`, while `0.00 ¤¤¤` yields
  `1.00 US dollars`. Quoted currency signs remain literal.
- `@date` accepts a valid `Date`, epoch-millisecond number, ISO `YYYY-MM-DD`, or
  ISO date-time string. Years may also use a sign followed by exactly six digits, such as
  `-000001` or `+010000`; `-000000` is invalid. The identified UTC instant must stay within
  JavaScript Date's ±8,640,000,000,000,000 millisecond range, including both endpoints.
  Input offsets are applied before that range check. Date-only and zone-less date-time input is interpreted
  in UTC, and output is host-time-zone independent. `style` selects a CLDR date
  width and `time_style` selects a CLDR time width; each accepts `"full"`,
  `"long"`, `"medium"`, or `"short"`. Supplying only `time_style` emits only
  the time, while supplying both combines them with the matching CLDR
  date-time pattern. Quoted literal text and literal braces in either component are preserved.
  `time_zone` selects `UTC` (default), a signed offset from `"-23:59"` through `"+23:59"`,
  or a named IANA zone such as `"America/New_York"`.
  `@date(time_zone = "+05:30", skeleton = Hm)` formats `2024-01-01T23:45Z` as `05:15`.
  `@date(time_zone = "America/New_York", skeleton = Hm)` gives `19:45` at `23:45Z` in July
  and `18:45` at the same UTC time in January.
  Standalone `X` and `x` support widths 1–5. Width 1 omits zero minutes, widths 2 and 4
  use compact offsets, and widths 3 and 5 include a colon. Uppercase uses `Z` at UTC.
  The ISO forms `Z`, `ZZ`, `ZZZ`, and `ZZZZZ` also work as standalone skeletons.
  Use `O` for a short localized GMT offset and `OOOO` or `ZZZZ` for the long form.
  In French, an offset of `-08:00` produces `UTC−8` or `UTC−08:00`, respectively.
  Use `V` for the short CLDR zone ID and `VV` for the configured name. For example,
  `US/Eastern` and `America/New_York` both produce `usnyc` with `V`. With `VV`, each
  retains its own spelling. UTC produces `utc` and `UTC`. A nonzero fixed offset such as
  `+05:30` produces `unk` and `GMT+05:30`.
  Use `VVV` for the localized city. For example, `US/Eastern` produces `New York` in
  English and `Нью-Йорк` in Russian. UTC and fixed offsets have no city and use the
  locale's unknown-location label. A zone-only formatter still validates the date input.
  Use `VVVV` for a generic location label. A territory's only or primary zone uses the
  territory name, preferring its short form when available. Other geographic zones use
  the city. In English, `Europe/Berlin` produces `Germany Time` and `America/New_York`
  produces `New York Time`. Non-geographic zones use the long localized GMT offset.
  In a clock such as `HmXXX`, the offset occupies the zone field of the matched CLDR pattern.
  At `+05:30`, 00:00 UTC becomes `05:30 [+05:30]` in `zh-TW`. The compiler compares
  matching clock fields in available formats and standard time styles. A tie between distinct
  layouts remains an unsupported skeleton.
  Use `z`, `zz`, or `zzz` for the short specific zone format and `zzzz` for the long one.
  The generic widths are `v` and `vvvv`. At `+05:30`, Japanese `Hmszzzz` gives
  `5時30分00秒 GMT+05:30`, while `Hmsvvvv` gives `5:30:00 GMT+05:30`.
  You can also show the minute (`m`), second (`s`), or both without the hour.
  For example, English `msXXX` gives `30:00 +05:30` at the same instant.
  For `ms` alone, the compiler drops whole-hour time changes. Half-hour changes
  such as daylight saving on Lord Howe Island still affect the displayed minute.
  The offset selects output fields; it does not change how input strings identify an instant.
  Date-only and zone-less inputs still identify UTC instants. `"+00:00"` and `"-00:00"` share
  default UTC output. Calendar dates, eras, week numbering, and day periods use the selected
  offset, independently of the host time zone. Named zones use the IANA rules bundled with
  the compiler, including historical changes and recurring daylight saving. Localized GMT
  labels use the locale's digits and layout. In English, `zzzz` for `America/New_York`
  gives `Eastern Standard Time` in winter and `Eastern Daylight Time` in summer.
  The generic `vvvv` gives `Eastern Time` in both seasons. A generic name can include
  a country or city when the regional reference clock disagrees at the same local
  time. For example, on 11 March 2007, Tijuana continued to use standard time
  after Los Angeles changed to daylight saving. At noon in Tijuana an English
  request gives `Pacific Time (Mexico)`.
  A missing specific name uses
  the localized GMT offset. A missing generic name falls back to the location label,
  then the GMT offset. Before 1970, only explicit zone names and these fallbacks apply.
  `XXXX`, `XXXXX`, `xxxx`, `xxxxx`, and `ZZZZZ` include seconds for
  historical offsets that have them.
  Date-only `style = medium` shares the default formatter implementation; explicit date-plus-time
  requests remain distinct from time-only requests.
  `calendar` accepts `gregory` (default), its alias `gregorian`, `iso8601`, `buddhist`, `roc`, `japanese` or `indian`.
  It selects the pinned calendar's patterns, symbols, and era arithmetic at generation time.
  For example, `@date(calendar = buddhist, skeleton = GyyyyMMdd)` formats 2024 as
  Buddhist year 2567; `@date(calendar = roc, skeleton = Gy)` changes era at 1912-01-01.
  Buddhist years retain zero and negative values with the localized minus sign; ROC years
  count positively within each era. Buddhist era labels become literals, with no year read
  when the pattern needs only the era. Explicit Gregorian/default requests share one formatter.
  The Indian national calendar starts Chaitra on March 21 in a Gregorian leap year
  and March 22 otherwise. English `@date(calendar = indian, skeleton = GyMd)` formats
  2024-03-20 as `12/30/1945 Śaka` and 2024-03-21 as `1/1/1946 Śaka`. The selected
  time zone determines the local date before conversion. Day of year, month, quarter
  and week fields use the Saka calendar. The weekday and Julian day remain unchanged.
  ISO requests reuse Gregorian display patterns, symbols, and calendar years. They select
  four-day first weeks, with Monday as the default first weekday; valid locale `fw` or `rg`
  overrides retain precedence for the first weekday. This affects week-based `Y`, `yw`, and
  `MMMMW`, including patterns such as Scottish Gaelic `yMMM` that contain `Y`. For example,
  English `@date(calendar = iso8601, skeleton = yw)` formats 2021-01-01 as
  `week 53 of 2020`. Calendar selection does not request an ISO machine-readable date string.
  For weekday names, `E`, `EE`, and `EEE` request an abbreviation. Four letters request the
  full name, five the narrow form, and six the short form. Starting at three letters,
  `e` and `c` use the same widths. The matched locale pattern chooses the grammatical
  form, so a weekday on its own can differ from the same weekday in a date.
  Numeric local weekday skeletons `e`, `ee`, `c`, and `cc` resolve the locale's pinned weekday
  pattern at build time. Its first weekday is numbered 1; valid `fw`/`rg` preferences and ISO
  rules apply. Selected format fields `e`/`ee` use one/two digits; stand-alone `c`/`cc` both use
  one digit. The locale's context remains authoritative: `skeleton = ee` formats Monday as
  `2` in English (selected `cc`) and `01` in French (selected `ee`). Default locale digits and
  the selected fixed output offset apply. No weekday-name table or week-year helper is needed
  for a numeric-only request.
  Equal complete date plans share formatter implementations within each locale, including
  year-week and month-week requests. Each call retains independent input evaluation and Date getter reads.
  Calendar selections also share bodies when their resolved fields and text are equal and no
  retained field needs distinct calendar arithmetic. Selected symbols and week rules
  remain part of the comparison.
  Mixed Gregorian/ISO requests share symbols and equal week helpers; different selected rules
  compile into separate scalar arithmetic, with no runtime calendar switch.
  Japanese dates follow the pinned era start days, including changes within a year. For example,
  `@date(calendar = japanese, skeleton = Gy)` formats 2019-04-30 as `31 Heisei` and
  2019-05-01 as `1 Reiwa` in English. Japanese non-numeric year patterns use `元` for year one;
  their algorithmic numbering ignores numeric padding widths. Numeric patterns keep ordinary
  year padding. Before the first pinned era, its signed year continues backward. Era selection
  is compiled into comparisons; generated code does not parse calendar data or use host `Intl`.
  Rendering uses pinned selected-calendar patterns plus
  context/width-specific month, weekday, and quarter names, eras, and localized fixed/flexible
  day periods. Time fields use the selected zone's offset at the input instant. Default UTC zone-bearing widths use
  pinned localized UTC names, falling back to the localized GMT-zero label when the selected name is absent.
  These labels are compiled literals. Code generation and native previews share a build-time
  `DatePatternPlan` for selected fields/symbols, equal day-period plans, and safe digit substitution.
  Missing required symbols produce structured validation errors. Target emitters retain their
  bindings and syntax; neither consumes raw CLDR pattern data at runtime. Alternatively, `skeleton = yMMMd` or `skeleton = Hm`
  selects an exact ID from that locale's pinned selected-calendar `availableFormats`. Skeleton IDs
  cannot be combined with `style` or `time_style`. A repeated year field can also select an
  otherwise identical pinned skeleton: `yyMd` and `yyyyMd` use `yMd`'s locale pattern with
  the requested year width. Other field widths, literals, grammatical contexts, and field order
  retain their pinned choices. Exact IDs retain precedence, including locale width overrides.
  Other same-field requests can select the nearest unambiguous numeric/text width match:
  `yyyyMMdd` pads numeric date fields, while `yMMMMd` selects wide month names when the
  pinned pattern uses textual months. Numeric and textual fields never convert into each other.
  Fields whose skeleton widths already match keep locale overrides, and hour/minute/second
  fields keep locale widths by default. Quoting and pattern field kinds remain intact.
  Conflicting equal-distance patterns fail instead of selecting an arbitrary result.
  This follows the [CLDR skeleton adjustment rules](https://www.unicode.org/reports/tr35/48/tr35-dates.html#Matching_Skeletons).
  Other unavailable IDs and unsupported fields fail generation before output changes.
  If no complete same-field pattern exists, date and time fields can resolve separately, then
  combine using the pinned locale's date-time pattern. For example, `yyyyMMddHHmm` combines
  numeric date and time fields. Wide month names choose the long combination (full with a
  weekday); abbreviated months choose medium; other widths choose short. Exact and complete
  width matches retain precedence, and conflicting matches still fail. Composition runs during
  generation and adds no runtime pattern lookup.
  Requests containing seconds and fractional seconds, such as `HmsSSS` or
  `yyyyMMddHHmmssSSSSS`, can use a pinned seconds pattern without a fractional field.
  Compilation adds the locale's decimal separator and requested fraction width immediately
  after seconds. Fraction output truncates milliseconds below three digits and pads with zeros
  above three digits. A standalone fraction such as `SSS` displays just the digits,
  even with a named time zone. Add a zone field such as `XXX` to display the offset.
  Minutes and fractions together imply seconds, so `HmSSS` uses the same clock
  layout as `HmsSSS` unless the locale supplies a more specific pattern.
  Use `G` for the era alone. One to three letters select the abbreviated name, four
  the wide name and five the narrow name. The same widths work for standalone
  `a` (AM/PM), `b` (AM/PM with noon and midnight) and `B` (flexible day periods).
  Standalone `a`, `b` and milliseconds since midnight (`A`) can include a zone.
  For instance, `aXXX` places the offset after the period in English and before it in Chinese.
  Clock skeletons such as `ahm`, `bhm`, and `Bhm` choose AM/PM, fixed day periods,
  or flexible day periods respectively. When a 12-hour clock pattern has an implicit AM/PM
  field, compilation can substitute the requested period at the same position. An explicit
  period on a 24-hour clock, such as `BHm`, resolves to the 24-hour pattern. Exact noon and
  midnight names are available where the locale supplies them and follow the displayed precision.
  `jm` chooses the locale's preferred clock, so 18:30 UTC becomes `6:30 PM` in English
  and `18:30` in French. `Jm` uses that hour cycle without a day-period label, and `Cm`
  uses the locale's ordered clock formats, which can select a flexible period. Unicode
  `hc` and `rg` locale preferences apply when selecting the clock.
  When no single pattern covers a request, the compiler keeps the largest matching
  layout and adds missing fields using the calendar's localized append patterns.
  For example, `yMdQw` formats January 1, 2021 as `1/1/2021 (quarter: 1) (week: 1)`
  in English. Week numbers follow the selected locale and calendar's week rules.
  Month (`M`/`L`), quarter (`Q`/`q`), and same-cycle hour fields can match equivalent
  fields in a pinned skeleton. A matching numeric or textual layout takes priority.
  When only the other kind exists, the selected pattern keeps its numeric or textual
  representation. For example, `yQQ` renders the first quarter of 2021 as `Q1 2021`
  in English and `2021年第01季度` in Chinese. Use `q` for standalone quarter names.
  `skeleton = F` formats the ordinal occurrence of the weekday in its month, from 1 to 5:
  days 1–7 produce 1, days 8–14 produce 2, and so on. This single numeric field has an
  intrinsic layout when no exact pinned skeleton exists; exact entries retain precedence.
  It uses the day of month at the selected fixed offset for every supported calendar, with
  localized digits. Only width one is supported. It differs from week-of-month `W` below
  and requires no territory week rules or cardinal data.
  `skeleton = D`, `DD`, or `DDD` formats day-of-year 1–366, with minimum digit counts of
  one, two, or three. For `2024-01-01`, English output is `1`, `01`, or `001`; leap day
  `2024-02-29` produces `60`, `60`, or `060`. These single-field requests have an intrinsic
  layout when no exact pinned skeleton exists. They use the selected fixed offset and locale
  digits for all supported calendar policies, without week rules or cardinal data. Widths
  above three are unsupported. Month and quarter fields in the same pattern reuse the month
  read for the ordinal. The widths follow the
  [pinned CLDR field table](https://www.unicode.org/reports/tr35/48/tr35-dates.html#Date_Field_Symbol_Table).
  `skeleton = A` formats the milliseconds elapsed since midnight at the selected fixed offset.
  At `00:00:01.234`, English produces `1234`. Repeating `A` sets the minimum width, so
  `AAAAAAAA` produces `00001234`. The output uses locale digits.
  `skeleton = u` formats the signed extended year. The Indian calendar uses the Saka year.
  Other supported calendars use the Gregorian year, with zero for 1 BCE. Repeating `u`
  sets the minimum digit count. For example, `uu` renders year 1 as `01` and year 2026 as
  `2026`. The locale supplies digits and the minus sign.
  `skeleton = r` formats the corresponding Gregorian year. For the Indian calendar, this is
  the year in which the Saka year ends. On 2024-03-21, `u` gives `1946` and `r` gives
  `2025` in English. For other supported calendars, the two fields share the same value.
  `skeleton = g` formats the CLDR Julian day number at the selected fixed offset. The count
  advances at local midnight and starts at `2440588` on 1970-01-01. Repeating `g` sets the
  minimum digit width. The locale supplies the digits and minus sign.
  In a combined skeleton, `g` occupies the day position. For example, English `yMg`
  formats 1970-01-01 as `1/2440588/1970`. Use either `g` or `d` in a skeleton.
  Numeric week skeletons `w` and `ww` format week-of-year 1–53; `ww` pads to two digits.
  `W` formats week-of-month 0–6, with incomplete first weeks following the selected minimum-days
  rule. These numeric requests work for all supported calendar policies, with localized digits
  and fixed offsets, and need no cardinal rules or worded-pattern data. For `2021-01-01`,
  `en-GB` produces `53` for `w` and `0` for `W`; `en` produces `1` for either, or `01` for `ww`.
  Other widths are unsupported. Exact pinned patterns retain precedence over numeric fallback.
  Use `Y` alone or in place of the calendar year in a date skeleton. For example,
  `YYYY` renders 2021-01-01 as `2020` in British English and `2021` in US English.
  Week-based year `Y` follows the locale territory's first weekday and minimum days in the
  first week, including the pinned Scottish Gaelic `yMMM` pattern. The Indian calendar uses
  Saka week years. Other calendars use signed Gregorian week years. The `y` field
  follows the selected calendar’s era rules. `YY` keeps the last two absolute digits and the sign,
  other widths set the minimum digit count. `skeleton = yw` also compiles week-of-year
  field `w` and its CLDR plural-dependent wording. For example, `2021-01-01` is week 53 of
  2020 in `en-GB`, and week 1 of 2021 in `en`. The selected
  [territory week conventions](https://www.unicode.org/reports/tr35/tr35-78/tr35-dates.html#Week_Elements)
  and the reachable wording for weeks 1–53 are compiled into arithmetic and direct text choices;
  generated code contains no CLDR pattern/category table or interpreter.
  `skeleton = MMMMW` compiles week-of-month `W` and its locale-specific month names and
  count-dependent wording through the same plan. Incomplete first weeks are week zero when
  the minimum-days rule requires it; final weeks retain the current month. Thus `2021-01-01`
  renders `week 0 of January` in `en-GB`, while `2021-05-30` renders `week 6 of May` in `en`.
  Generation prunes unreachable zero/six outcomes for the selected convention.
  The Indian calendar also needs the year to find the month. Both week families require
  pinned calendar and territory week data. Cardinal rules are needed only when
  count-dependent patterns differ.
  When a locale has no cardinal record, equal compiled variants produce one unconditional
  pattern; differing wording or missing fallback data still fails generation. These families
  also support Buddhist, ROC, Japanese and Indian calendars. When no pinned family exists, Rust
  composes the selected year/era or wide month pattern with the locale's append-item label.
  For example, Buddhist `yw` formats `2021-01-01` as `2564 BE (week: 1)` in English.
  Its `y` is the calendar year, whereas pinned Gregorian patterns may use week-year `Y`.
  Month-week fallback uses the selected standalone month context, and Japanese year one
  retains `元` where its pattern requires it. This bounded composition emits direct text and
  field operations; generated code contains no append patterns or field-name lookup.
  Explicit plural
  operations retain their existing cardinal-data requirement.
  Week preferences follow the pinned CLDR 48
  [first-day precedence](https://github.com/unicode-org/cldr/blob/release-48/docs/ldml/tr35-dates.md#first-day-overrides):
  valid `fw`, valid `rg`, ISO calendar preference, explicit region, valid `sd`, likely region,
  then the world default. A region override such as `en-US-u-rg-gbzzzz` uses GB's first weekday
  and minimum days. A subdivision such as `en-u-sd-gbeng` supplies GB only when no explicit
  region or valid region override exists. `rg` accepts a regular subdivision or a regular
  region plus `zzzz`; `sd` accepts a complete regular or deprecated subdivision code. The shared
  canonicalizer first applies the pinned subdivision aliases: `rg-fi01` becomes `rg-axzzzz`, and `sd-fra`
  becomes `sd-frges`. Unrecognized values, grouping regions, and malformed types are ignored;
  private use and other extensions cannot supply preferences. Thus `en-u-sd-gbgbn` uses GB's
  convention even though this obsolete code has no replacement alias; `en-u-rg-gbgbn` ignores
  the invalid region override. Without a matching likely region, resolution uses world rules.
  `ca-iso8601` sets minimum days to four and defaults to Monday; valid `rg` or `fw` can
  change that first weekday. `fw` accepts `sun`, `mon`, `tue`, `wed`, `thu`, `fri`, or `sat`
  and preserves the effective minimum-days rule. Thus `2021-01-03` is week 1 of 2021 in
  `en-GB-u-fw-sun`, versus week 53 of 2020 in `en-GB`. These preferences become constants
  during compilation; generated JavaScript carries no validity tables or locale parser.
  Native `generate` date samples include
  `YYYY-MM-DD` at UTC midnight, a zone-less noon, and a date-time with an explicit offset.
  They reuse the same request, pattern, symbol, day-period, and week-rule planners. The preview
  parser normalizes explicit offsets to UTC, preserves millisecond precision, and handles
  `24:00` and calendar/year rollover. Date-only and zone-less samples remain host-zone independent.
  Invalid calendar/time/offset fields are rejected; numeric strings are not epoch values.
  Native previews also preserve numeric epoch inputs through functions, callable forms, and
  inline bindings, including fractional-millisecond truncation and negative epochs. A number
  such as `0` denotes the Unix epoch; the string `"0"` remains invalid. Date samples append
  numeric `0` and `-1` after the ISO cases. For date formatting, a JavaScript `Date`
  and its numeric timestamp produce the same preview. An unformatted function payload
  uses the host's ordinary string conversion, which for a JavaScript `Date` depends on the
  host time zone.

```lgl
created_at = {created @date(style = long, time_style = short)}
```

Locale lookup first canonicalizes the BCP 47 tag, then walks the pinned CLDR
component fallback chain. Generation fails when a used formatter has no
compiled number, currency, or date data before reaching the allowed locale
fallback; it does not silently substitute host-locale formatting. Malformed or
over-limit decimal strings and invalid dates fail with `RangeError` instead of
rendering an environment-dependent result. JavaScript `NaN` and infinities are
left as their ordinary string spellings.

### Messages

A message is a named entry the app can call. Parameters are typed.

```lgs
delivery(fruit: Fruit, size: Size, count: Number)
greeting(name: String)
```

One or more consecutive `///` comments attach to the declaration immediately
below them. A blank line or ordinary `//` comment detaches the documentation and
is rejected instead of silently moving prose to another symbol. Schema docs are
canonical API prose: they appear in LSP hover for both schema symbols and their
locale implementations, and codegen emits them as escaped JSDoc on generated
groups, values, and both callable overloads. Generated `.d.ts` output preserves
the same documentation. Consecutive comment lines remain one documentation block;
empty `///` lines preserve paragraph breaks, and embedded `*/` text is escaped safely. Codegen adds
typed `@param` and `@returns` tags from the schema signature without treating generated tags as
source prose.

```lgs
/// Shown on the delivery confirmation card.
delivery(fruit: Fruit, size: Size, count: Number)
```

Schema hovers show the first example input used by `linguini generate` for each primitive
type. Text and ISO date examples appear in quotes. Enum examples use the first declared variant.
A plural branch hover lists up to twelve integers from 0 through 200 that select that branch
in the document’s locale. For example, Russian `one` and `_` branches send `1` to `one`
and `0`, `2`, and `5` to `_`. An explicit category takes precedence over either fallback.

Generated parameterized messages have two equivalent call forms. The positional
form preserves the schema parameter order. The named-object form uses the same
parameter names, allows properties in any order, and requires exactly the declared
properties:

```ts
l.delivery("apple", "big", 2);
l.delivery({ count: 2, fruit: "apple", size: "big" });
```

This is a generated API overload only; it does not add a second message syntax or
duplicate the message implementation.

### Parameterless messages

A bare identifier inside a namespace block is a message with no parameters.
Empty parentheses are not an alternate spelling: write `label`, not `label()`.
Generated parameterless leaves are string values and cannot be called.
Svelte/Vue interpolation and attribute expressions are analyzed separately, so a neighboring
event handler does not turn a value reference into a call.

```lgs
email_input {
  label
  placeholder
  aria
}
```

### Namespaces and qualified paths

Linguini has two kinds of namespace segment:

1. A **filesystem namespace** comes from a schema path relative to
   `paths.schema`. It includes the schema file stem. The matching locale
   namespace comes from the locale file's parent path relative to
   `paths.locale`; the locale file stem is a locale tag, not a namespace
   segment.
2. A **source group** is a recursive `{ ... }` block. It extends message paths
   inside one schema or locale file.

`project.name` is not a namespace segment. It never prefixes schema identities
or the generated `l` object.

Given these files:

```text
linguini/schema/shop/checkout.lgs
linguini/locale/shop/checkout/en.lgl
```

both files have filesystem namespace `shop.checkout`. The schema and locale can
then declare the same recursive group tree:

```lgs
receipt {
  header {
    title
    order_number(value: String)
  }
}
```

```lgl
receipt {
  header {
    title = Receipt
    order_number = Order {value}
  }
}
```

The canonical message identities are
`shop.checkout.receipt.header.title` and
`shop.checkout.receipt.header.order_number`. Generated application access uses
the same segments:

```ts
l.shop.checkout.receipt.header.title;
l.shop.checkout.receipt.header.order_number("A-104");
```

Canonical paths are used by diagnostics, generated APIs, and fully qualified
configuration entries such as `targets.ts.messages`. They are not source-level
imports. Linguini source currently has no `import` or `export` syntax; symbols
declared in a file are resolved in that file's filesystem namespace.

The filesystem namespace scopes every declaration lowered from a file:
schema messages, enums, and type aliases, plus locale messages, enums,
variables, forms, and functions. Source groups contain only messages and child
groups, so group segments extend message identities only.

#### Path derivation

| Path below its configured root | Derived value |
| --- | --- |
| schema `main.lgs` | namespace `main` |
| schema `shop/cart.lgs` | namespace `shop.cart` |
| locale `main/en.lgl` | namespace `main`, locale `en` |
| locale `shop/cart/pt-BR.lgl` | namespace `shop.cart`, locale `pt-BR` |

Configured roots are project-relative and use `/`. Empty and `.` path
components are normalized away; absolute paths, backslashes, `..`, overlapping
source/output roots, source-tree symlinks, and non-UTF-8 namespace components
are rejected.

Filesystem components are joined with `.`. A literal dot therefore creates the
same canonical namespace as a directory boundary:
`shop.checkout.lgs` and `shop/checkout.lgs` both derive
`shop.checkout` and cannot coexist. Namespace collisions are checked
case-insensitively for portable output, while a schema and its locale directory
must use the same exact spelling. Prefer `lowercase_snake_case` filesystem
components for readable generated properties. Locale file stems must be valid
BCP 47 tags and use the canonical spelling configured in `project.locales`.
The lexer recognizes the same hyphenated tags, including grandfathered tags
such as `i-klingon`, and preserves their spelling. A bare name like `en`
remains an identifier in source code.

#### Group and declaration collisions

Groups are recursive. Schema groups may be empty to reserve a namespace; locale
groups must contain a message or child group. The language-wide brace nesting
limit is 64.
An empty reservation creates no runtime value, declaration leaf, or separate namespace module.

Sibling messages and child groups share one member namespace. Reusing a member
name for two messages, two groups, or one message and one group is invalid:

```lgs fragment=invalid-duplicate-group-member
account {
  profile
  profile { title }
}
```

Canonical identities must also remain unique after filesystem and group
segments are combined. For example, these two schema declarations both produce
`shop.checkout.title` and therefore collide:

```text
schema/shop.lgs              contains: checkout { title }
schema/shop/checkout.lgs     contains: title
```

The same source-local declaration name may be reused in distinct namespaces
when the final canonical paths differ, such as `shop.title` and `admin.title`.
Renaming or moving a schema file changes every canonical identity owned by that
file; move its locale directory and update generated API/configuration paths in
the same migration.

---

## Locale (`.lgl`)

A locale file implements all messages declared in the schema with the same
filesystem namespace. Its nested group tree reproduces the schema's canonical
message paths.

### Simple messages

```lgl
greeting = Hello, {name}!
sign_out  = Sign out
```

### Interpolation

Reference a parameter by name inside `{ }`:

```lgl
greeting = Hello, {name}!
price    = Total: {amount} {currency}
```

### Text, quotes, and escapes

After `=` or a branch's `=>`, the first non-whitespace characters select the text
mode. If the value starts without a quote or multiline delimiter, it is unquoted
text through the line break. Quotes later in that text are ordinary characters,
including an unmatched quote; backslashes do not introduce escapes:

```lgl
said = He said "hello".
screen = The screen is 6"
path = C:\new\test
greeting = Hello {name}, "friend".
```

Unquoted text trims its outer whitespace. Interior whitespace, quotes, `//`,
`=`, and `=>` are text. `{expression}` still interpolates a value, and structural
closing braces still end a containing declaration/inline branch. Write comments
before a declaration rather than after its unquoted value.

Start with `"` to write an explicitly quoted string. Delimiting quotes are
removed, whitespace inside them is preserved, and escapes are decoded. String
fragments can be joined with placeholders outside the quotes:

```lgl
escaped = "\"hello\"\n\t\u{1F34E}"
preserved = "  keep these spaces  "
greeting = "Hello "{name}"!"
literal_braces = "{name} is literal here"
```

| Escape in a quoted string | Result |
| --- | --- |
| `\"` | Double quote |
| `\\` | Backslash |
| `\n`, `\r`, `\t` | Line feed, carriage return, tab |
| `\0` | NUL |
| `\u{HEX}` | Unicode scalar with one to six hexadecimal digits |

Unknown escapes, surrogate/out-of-range Unicode values, and unterminated quoted
strings are errors. A quoted string cannot cross a source line break; use a
multiline block for that. Braces inside a quoted string are literal, so
`"Hello {name}"` does not interpolate `name`. The same string escapes apply to
quoted annotation arguments.

### Multiline text and literal braces

Inline message text ends at the line break. Use `"""` for a multiline block
whose common source indentation should be removed, like `trimIndent`:

```lgl
receipt = """
  Order {order_id}
    {item_count} items
  Thank you.
"""
```

Dedented blocks remove an opening whitespace-only line, a closing
whitespace-only line, and the exact common horizontal-whitespace prefix of every
non-empty content line. They normalize `CRLF` and bare `CR` line endings to
`LF`; whitespace remaining after the common prefix, including trailing spaces,
is message data.

Use `raw"""` when every whitespace and line-ending byte between the delimiters
is data. Raw blocks do not remove structural edge lines, dedent, or normalize
line endings. Both block modes still parse `{expression}` placeholders.

```lgl
wire = raw"""
  first line
    second line
  """
```

This raw value starts with a newline and retains the two spaces before its
closing delimiter. Replacing `raw"""` with `"""` produces
`first line\n  second line`, with no edge newline. Dedenting removes an exact
common whitespace prefix; tabs are never expanded into spaces. A placeholder
counts as content when determining indentation, before its runtime value is
inserted.

Both block modes preserve ordinary `"`/`""` quotes and backslashes literally:
`\n` inside a block is a backslash followed by `n`. The next `"""` closes the
block. To include that exact delimiter in the output, reference a quoted local
value:

```lgl
let triple_quotes = "\"\"\""
explanation = """
  Delimiter: {triple_quotes}
"""
```

In ordinary inline message text and both multiline modes, write `{{` for a
literal `{` and `}}` for a literal `}`. A single `{` begins a placeholder.
Inside an inline-function branch, a closing brace is structural; use a
quoted-start branch such as `_ => "result }"`, or a multiline block with `}}`,
when the branch's output needs a literal closing brace. Multiline blocks work
in messages, local values, form attributes, and function branches.

### Local variables

Use `let` in locale files for reusable local text fragments. Local variables are
not part of the schema API and can be referenced from messages, forms, and
functions in the same locale module.

```lgl
let cart_label = Cart

cart_summary = {cart_label}: {count} {item.nom(count)}
```

### `Plural` — built-in

`Plural` is always available. CLDR plural rules may return
`zero | one | two | few | many | other`, depending on the active locale.
Any `Number` passed to a typed `Plural` parameter converts automatically using
CLDR plural rules for the active locale. In a value-based inline selector, use
`Plural(value)` to request that conversion explicitly; a value already typed as
`Plural` can be selected directly. Intrinsic names are case-sensitive.
Classified values can also be forwarded into `Plural` parameters of named functions and
named/unnamed forms, including through inline bindings. They remain category values: passing
one to a numeric parameter or classifying it again with `Plural(...)` is a source type error.

Categories are locale rules, not universal meanings. For Russian cardinal
plurals, integer examples include `1` and `21` in `one`; `2`, `3`, `4`, and `22`
in `few`; and `0`, `5`–`20`, and `25` in `many`. A decimal such as `1.5` is
`other`. The `other` arm (or `_`) is still required as the fallback even when an
example deals only with integers.

---

### `impl` — words with grammar

`impl` declares the linguistic implementation of an enum. Each block corresponds
to one variant and may contain typed fields, `form` declarations, and static
string blocks.

An enum defined in the locale can have one `impl` in the same file. The
declaration and implementation may appear in either order. Other top-level
declarations must have distinct names.

A text field named after an enum or an alias of that enum takes a literal
variant. For example, `Gender = neuter` requires `neuter` in `Gender`. When
adding a missing variant, review any category values copied from its neighbor.

```lgl
enum Gender { masculine, feminine, neuter, other }

impl Fruit {
  apple {
    Gender = neuter
    emoji  = 🍎

    form nom(Plural) {
      one => яблоко
      few => яблока
      _   => яблок
    }

    form gen(Plural) {
      one => яблока
      _   => яблок
    }

    display {
      short = ябл.
      long  = спелое яблоко
    }
  }

  pear {
    Gender = feminine

    form nom(Plural) {
      one => груша
      few => груши
      _   => груш
    }
  }
}
```

**Enum-valued properties** use `TypeName = value`. When the PascalCase key
resolves to an enum or a chain of enum aliases, locale-expression analysis treats property
access as the underlying enum type. For example, with `type Tone = Gender`, `fruit.Tone`
can be passed to a function expecting `Gender` or another alias of that enum. This also
applies to inherited forms and captured inline bindings. The current analyzer does not yet
validate the property's text value
against the enum variants.

```lgl fragment=property-declarations
Gender = neuter   // property access is inferred as Gender
emoji  = 🍎       // plain string property
```

**Accessing fields and forms in templates:**

```lgl fragment=expressions
fruit.Gender      // inferred enum-valued property access
fruit.nom(count)  // form call — count auto-converts to Plural
```

An `impl` variant can also contain unnamed `one => ...` / `_ => ...` branches.
Call that form as `fruit(count)`; every variant must provide an unnamed form, and the call
requires one numeric or `Plural` argument. Enum aliases and calls inside named/inline functions
resolve the same receiver type. A named locale function keeps precedence when its name matches
a value binding. Missing forms, wrong arity, and nonnumeric arguments remain errors.

An `impl` branch-map attribute always uses `form name(Type)`. The `form`
keyword and its single dispatch type are required; implicit plural maps and
bare `name(Type)` spellings are invalid.

Coverage includes every key in a comma-separated arm. Enum maps can list all
variants or use a final `_`. Plural maps require `other` or `_`. A map that
formats a named primitive value such as `form label(when: Date)` uses `_`.
The missing-variant quick fix copies field names and form signatures from a
neighboring variant and leaves the new translations as `TODO`.

---

### `form` — grammatical agreement

`form` matches on enum variants and returns a string. It cannot take `String`
parameters — use `fn` for that.

Parameters are types only, no names. Each nesting level dispatches on one
parameter top-down. `_` matches all remaining variants at the current level.

```lgl
form Delivered(Plural, Gender) {
  one {
    masculine => Доставлен
    feminine  => Доставлена
    neuter    => Доставлено
    _         => Доставлено
  }
  _ => Доставлены
}
```

Multiple parameters, deeper nesting:

```lgl
form SizeAdj(Size, Plural, Gender) {
  small {
    one {
      masculine => маленький
      feminine  => маленькая
      neuter    => маленькое
      _         => маленький
    }
    _ => маленьких
  }
  big {
    one {
      masculine => большой
      feminine  => большая
      neuter    => большое
      _         => большой
    }
    _ => больших
  }
}
```

**Ordering:** parameters should go from the enum with fewest variants to the most.
This keeps the top levels of the dispatch tree narrow (`param_order` lint).

**Branch coverage:** `linguini check` and `linguini build` require every enum
dispatch level they can resolve to cover each variant explicitly or include
`_`. A `Plural` level must contain `other` or `_`; `other` is the fallback for
CLDR categories without an exact arm. Unknown enum variants and plural category
names are blocking diagnostics. This is scoped analyzer coverage, not a
whole-program exhaustiveness proof.

---

### `fn` — forms with string interpolation

`fn` works like `form`, then adds named payload parameters that can be
interpolated or passed to other locale callables. Leading unnamed enum or
`Plural` parameters are dispatch inputs; other primitive types are rejected as
dispatch dimensions. Named parameters form one trailing payload group and
never add dispatch levels, regardless of their type. A function with only payload parameters
uses one `_` body and no nested dispatch, for example `fn Echo(value: String) { _ => {value} }`.
The same body rule applies to an empty input list such as `fn Ready() { _ => ready }`.

```lgl
fn delivery_note(Plural, Gender, item: String) {
  one {
    feminine  => Доставлена {item}
    _         => Доставлен {item}
  }
  _ => Доставлены {item}
}

delivery = {delivery_note(count, gender, item)}
```

Use `form` when output depends only on grammatical categories.
Use `fn` when output interpolates or formats a named payload value.

### Inline functions

An inline `fn` is the ordinary locale `fn` without a name. It reuses the same
branch grammar, evaluates immediately, and returns selected text. Its input
list contains expressions rather than type declarations:

- leading unnamed expressions are selectors and define dispatch order;
- trailing `name: expression` entries are local payload bindings and never
  dispatch.

```lgs
enum Gender { masculine, feminine, other }
greeting(name: String, gender: Gender, count: Number)
```

```lgl
greeting = {fn(gender, Plural(count)) {
  masculine {
    one => Dear {name}: one item
    other => Dear {name}: many items
  }
  feminine {
    one => Hello {name}: one item
    other => Hello {name}: many items
  }
  _ {
    one => Hi {name}: one item
    other => Hi {name}: many items
  }
}}
```

Selector types are inferred from their expressions. Here `gender` dispatches as
`Gender`, while `Plural(count)` explicitly converts a numeric value using the
active locale's CLDR rules. If a surrounding locale-function payload already
has type `Plural`, write it directly; inline dispatch still accepts either a
numeric operand or a pre-classified plural category.

Repeated `Plural(count)` expressions in the same message share one classification of
a numeric string, number, or bigint. This also applies to `{One(count)}|{Few(count)}`
when both functions take a single unnamed `Plural` selector. The result is local to
the current call. Passing `count` to a display formatter still uses the original value.
If the first call dispatches immediately on `count`, later unnamed selectors can
reuse its category, including callable form attributes. Property arguments are read
in source order. Named payloads continue to receive the original argument.

Bindings can hold call results, for example
`fn(gender, Plural(count), greet: Greeting(gender, count))`. Binding names are
available in every branch, but bindings are simultaneous: each right-hand
expression sees the surrounding callable scope, not earlier bindings in the
same list. All selectors must precede the first binding. A selector after a
binding is invalid.

Surrounding message or function parameters form the inline lexical closure.
Locale variables, forms, and functions remain ordinary lexical symbols and can
be referenced or called in input expressions and branch text. They are not
turned into ad-hoc selectors. A selector or binding can be omitted when its
value is not needed; unlisted surrounding parameters remain available through
the lexical closure.

Inline functions are expressions, not declarations or JavaScript function
values. Their result type is `String`; enum selector levels must be exhaustive
or contain a final `_`, while `Plural` levels require `other` or `_`. Branch
arms use the same newline and block boundaries as a named locale function;
commas in branch text are ordinary output. Put a literal closing brace in a
quoted fragment (for example, `"result }"`). `{{` still emits a literal opening
brace, consistently with ordinary message text. `fn()` and binding-only inline
functions are valid; with zero selectors, their body has only the structural
`_` branch.

---

### Wildcard `_`

`_` matches all remaining variants of the current parameter. Must be last.

```lgl
form F(Gender) {
  feminine => она
  _        => он
}
```

---

## Formatting source files

`linguini format` formats `.lgs` and `.lgl` files. Use `--check` to report
changes without writing them. The formatter preserves the first newline style
and leaves invalid source untouched.

Rust callers can set `linguini_format::FormatOptions`. The defaults use two
spaces per level and a preferred width of 100 display columns. Set
`max_line_width` to `0` to disable wrapping. Comments, message text, strings,
and individual tokens can exceed the preferred width.

Set `sort_enum_variants` to `true` to sort schema and locale enum variants
alphabetically. Enums with comments inside the declaration keep their order
so the comments stay with their variants. Sorting is off by default.

## Errors and warnings

### Errors (block codegen)

- Missing branch in a resolved enum or `Plural` dispatch
- Type mismatch in a locale function/form call when both types resolve
- Unresolved reference in interpolation
- Missing message implementation in locale
- `impl` variant not declared in its enum
- Unknown formatter annotation

### Warnings

- Style and reachability lints listed below
- Schema messages with no reference found by the configured application scan

### Machine-readable diagnostics

`check` and `build` keep terminal-oriented output by default. CI and editor integrations can
select JSON or SARIF 2.1.0 explicitly:

```bash
linguini check --format json
linguini check --format sarif > linguini.sarif
linguini build --format json
```

JSON diagnostics include stable codes, categories, severities, project-relative paths, byte and
line/column ranges, related locations, notes, and quick fixes. SARIF replacement fixes use standard
`artifactChanges` and `replacements`; command-style Linguini fixes are also retained in result
properties. Machine-readable diagnostics are written to stdout even when diagnostics make the
command exit unsuccessfully, so redirected output remains a complete JSON document.

`linguini.reference_cycle` lists the declarations in a cycle. Each related
location identifies an actual reference, including references in fallback
locales. A call to one form property only depends on that property.

Display ranges are bounded by UTF-8 character boundaries. An edit with an
invalid range or an unavailable target document is omitted.

---

## Lints (`linguini check`)

Lints are named diagnostics reported by `linguini check`. Six are warnings;
`incomplete_impl` is a blocking error. Inline lint suppression syntax is not
part of the current language.

| Lint                 | Severity | Description                                      |
| -------------------- | -------- | ------------------------------------------------ |
| `param_order`        | warning  | Order `form` params from fewest variants to most |
| `unreachable_arm`    | warning  | Arm after `_` at the same level                  |
| `collapsible_arms`   | warning  | Multiple arms with identical output              |
| `fn_without_strings` | warning  | `fn` with no named payload params — use `form` |
| `incomplete_impl`    | error    | `impl` missing variants declared in enum         |
| `redundant_wildcard` | warning  | All variants covered, `_` is unreachable         |
| `unused_message`     | warning  | Configured scan finds no reference to message     |

---

## Config (`linguini.toml`)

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
gitignore   = true                      # emit generated .gitignore

[targets.ts.bundler]
sources = ["src"]
# locale_loading = "dynamic"           # eager is the default
```

Use the `@antepodeum/linguini-sveltekit/vite` adapter for SvelteKit project bindings.
Configure web resolution and routing through the npm runtime adapters in application code;
see [Web and SvelteKit](./web-sveltekit.md).

Generated named/inline function calls, callable form branches, plural intrinsic calls, and
formatter results already produce strings, so interpolation does not wrap them in `String` again.
Shared `StringResultFacts` also proves simple references to generated locale text variables,
including imported variables and nonliteral aliases. Facts are taken from the complete locale
scope before physical artifact projection; local parameter bindings mask those names.
Raw user inputs retain runtime coercion, including inputs whose public schema type is `String`.
Form objects and nested dispatch bodies use multiline indentation in generated source.

Standalone message compilation selects only the form attributes it uses and their dependencies.
Project and physical bundler artifacts also omit pure attributes unused by the selected messages
and retained locale globals. This is automatic; `tree_shaking` controls message selection.
Reading `fruit.Gender` alone therefore does not require the unused `nom`/`gen` functions or
their plural classifier, including when another page uses those attributes.
Variant lookup and row objects remain intact; callable rows and eager initializers are preserved.
Physical form modules expose named attributes as separate ESM exports. Attributes used by
exactly the same messages share one set of variant rows. The compiler checks each locale
separately, including dependencies reached through functions and fallback translations.
If a French message uses only `fruit.label`, its page can omit `fruit.color` even when
English messages always use the two together.
When a page needs several independent attributes of the same form, the Vite adapter
combines just those attributes into one row per variant in that page's locale payload.

Message argument keys are initialized once per module. Ordinary message functions read
positional arguments directly and reuse the validated named record, avoiding rest/result-array
construction. Nested arrow messages retain the shared array adapter. Both paths validate named
own keys before reading values in schema parameter order, including unused parameters. Inherited
properties do not satisfy required named parameters. Positional/named overloads stay unchanged;
`normalizeMessageArgs` still provides its mutable/readonly array API to direct SDK consumers.

Generated message access is nested by canonical path. Parameterless leaves are
values (`l.main.title`); parameterized leaves remain callable with their schema
signature (`l.main.greeting("Artemy")`). The Svelte/Vite transform rewrites
static `l` paths to imports of the exact per-message modules used by the source.
Static property or method access after a known message leaf preserves the JavaScript
operation: `l.main.title.length`, `l.main["title"].toUpperCase()`, and
`l.main.items.call(undefined, 3)` still import only their message leaf. Prefix spans come
from native token analysis, preserving quoted members, comments, and UTF-8 source maps.
Unresolved named namespace imports that resolve to the generated entry are diagnosed
instead of retaining a catalog barrel. Imports resolving to unrelated modules are unaffected.
A parameterized leaf can also be captured as a function, for example
`const format = l.main.items; format(2)`. Capturing it does not invoke it;
stateful bindings select the current locale when the captured function is called.

Bundler dynamic access is strict by default. To permit a finite computed access,
use the bounded escape below; `allow` entries are exact canonical message paths,
not globs or namespace wildcards:

```toml fragment=dynamic-policy
[targets.ts.bundler.dynamic]
mode = "bundle"
allow = ["main.title", "admin.notice"]
```

Stateful dynamic locale registries require top-level await. When an adapter selects a
`localeHelper` and `locale_loading = "dynamic"`, the Vite plugin defaults an unset
`build.target` to `es2022` on all supported Vite versions (5–8). Explicit application
targets are preserved and must support top-level await. Eager loading and the default
framework-neutral `lgl` binding retain Vite’s default target. That binding selects the
base locale statically and imports only the referenced compiled message leaves; it
requires no locale helper, lookup, wrapper, or loader. Finite computed access retains
a bounded dispatch object for its explicitly allowed messages.

Generated JavaScript and its declaration companion describe one implementation. Dispatch and
message-argument normalization check own branches before `_` and `other` fallbacks;
named arguments reject unknown own keys, including symbols.
Static form/function dispatch merges equal results and uses a single conditional for one
accepted key. Failed matches report the observed key without evaluating its selector again. Generated shared
modules contain argument normalization; the obsolete `selectBranch` implementation/export is
removed. Literal message text cannot select a dispatch runtime dependency.
Numeric, currency, date, and digit formatting use canonical runtime templates;
each locale artifact includes only its required helpers and pinned CLDR data.
Project locale resolution and lazy message providers likewise use shared semantic plans,
checked JSDoc, declaration types, and native ESM import paths.
Plural operand extraction uses the same model, retaining decimal precision and CLDR
compact-exponent semantics without separate TypeScript and JavaScript implementations.

`locale_loading = "dynamic"` loads client locale modules on demand and waits
for the selected locale chunk before switching locales. SSR keeps synchronous,
static locale imports. Omit the field for eager loading.

In standalone Svelte, unmounting the last component in a group releases its
locale loader. In a production build, a literal `import("./Greeting.svelte")`
inside a Svelte component waits for the imported component's messages in the
active language, including on return visits. If you cache the component yourself
and mount it without calling `import()` again, use a template expression or
`$derived` for text that must follow the locale. These reads show empty text
while a missing translation chunk loads. A plain `const` captures the value
at initialization.

The generated runtime index imports only the base locale statically. Direct
synchronous use of `createLinguini()` for another locale requires an earlier
`await prepareLinguini(locale)`; otherwise it fails with a preparation error.

A parameterized root message named `then` is rejected by the ECMAScript project validator:
JavaScript would treat the catalog as a thenable and invoke that message during Promise
resolution. Use a namespace such as `status.then`. Parameterless text values, namespaces named
`then`, and excluded messages are permitted. This follows JavaScript's
[dynamic import and thenable semantics](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Operators/import#module_namespace_object).

Svelte and SvelteKit integrations perform this preparation for their normal
switch and request flows. Pending loads are deduplicated, and non-base locale
loaders use bundler-visible dynamic `import()` edges.

Web routing, locale-source selection, and persistence belong to `@antepodeum/linguini-web` and
`@antepodeum/linguini-sveltekit` runtime adapters, configured in application TypeScript and hooks.
Native codegen emits messages, selected CLDR operations, declarations/maps, and thin Svelte
project bindings. It emits no web or SvelteKit runtime implementation. Neutral TOML rejects
`[web]` and `targets.ts.framework`. See [Web and SvelteKit](./web-sveltekit.md).

### Opt-in unused-message analysis

Application usage is a project-level input, so unused-message analysis is off
until its source boundary is configured explicitly:

```toml fragment=unused-message-policy
[analysis.unused_messages]
sources = ["src", "tests/ui"]
exclude = ["src/generated", "src/vendor"]
ignore  = ["admin.runtime_selected", "experiments"]
```

`linguini check` and the pre-write phase of `linguini build` recursively scan
configured `.js`, `.jsx`, `.mjs`, `.cjs`, `.ts`, `.tsx`, `.mts`, `.cts`,
`.svelte`, `.vue`, and `.astro` files. A configured source may also be one
supported file.
Excludes match an exact project-relative path and every child below it. The
configured TypeScript output directory is excluded automatically. A source
root fully covered by an exclude is invalid. Missing or unreadable sources and
non-excluded symbolic links fail the command instead of producing an unsafe
unused result.

The scanner understands `l`, `lgl`, `messages`, their named-import aliases,
member access such as `linguini.l`, the generated `createLinguini`,
`createLinguiniProvider`, and `configureLinguini` factories, static bracket
access, and template interpolations. Computed access records the narrowest
known prefix; passing a message group or the whole message root as a value
conservatively marks that subtree or project as dynamically used. Add canonical
message paths or group prefixes to `ignore` for dynamic resolution the scanner
cannot see. This is a bounded lexical project scan, not a whole-program
JavaScript type or data-flow proof.

Web and SvelteKit request behavior is implemented in the npm runtime adapters. Their runtime
sources and declarations are TypeScript, with package tests for URL/cookie policy, request
isolation, streaming HTML, typed consumers, and real Svelte rune compilation.

`compile_ecmascript_project_files(project, sources)` enumerates the language-owned JavaScript
artifacts and optional declarations through the common artifact plan. The CLI explicitly composes
thin Svelte import/type bindings from their owner. It emits an owned map beside
every implementation; declarations follow the validated declaration setting. Source paths are
relative to the output root and are rebased to each map directory. Missing/duplicate source
identities and output collisions fail before filesystem writes. The established
`generate_project_files` API renders source-only output from that same artifact plan.
The CLI now consumes mapped project artifacts through its existing atomic ownership transaction.
JavaScript namespace typedefs retain the full message API even when declarations are disabled.
The integrated fixture is `tests/fixtures/golden/snapshots/js-complete-project`.

Packaged-documentation verification stages Cargo-listed source files and the full workspace
path-dependency closure, including development manifests. Its isolated lock prunes unrelated
workspace packages offline and rejects external versions absent from the original locked
resolution; subsequent example builds remain locked. Unpublished test helpers use path-only
development dependencies so Cargo omits them from published manifests.

Locale declaration barrels now re-export their imported namespace bindings directly. This fixes
strict declaration checking that previously reported an import/local declaration collision and a
self-referential namespace type; the public export names and value types remain unchanged.

### Editor and build-time highlighting

Use the LSP diagnostic `code` to identify a problem independently of its wording.
Parse errors use `linguini.syntax`. Semantic diagnostics carry the analyzer's code,
such as `linguini.incomplete_match` for missing branches.

The `linguini-lsp` crate separates protocol handlers and compiler semantics from host services.
To add all missing messages to an open locale, clients that support
`workspace.applyEdit` and `workspace.workspaceEdit.documentChanges` can invoke
`linguini.addMissingLocaleMessages` through `workspace/executeCommand`. Pass a single
argument containing the document's `uri` and `version`. The server checks the version,
computes insertions in the existing groups and returns the client's `workspace/applyEdit`
result. Check `applied` before reporting success.

Native stdio uses filesystem discovery and Tokio scheduling. Embedders can supply saved files
through `MemoryWorkspace`, then call its `service` method with an `LspScheduler`. Both hosts use
the same configuration parser, namespace checks, source identities, index budgets, document
version guards, and language features. Open buffers still use standard LSP synchronization;
after updating saved files, send `workspace/didChangeWatchedFiles` to refresh the index.
`MemoryWorkspace::source_roots` parses configured roots before an embedding host reads sources,
including custom source paths inside otherwise ignored build directories. Host workspace URIs
must be mapped consistently to absolute local `file:` URIs for files and protocol messages.
Native filesystem contexts normalize canonical paths through the same file-URI representation,
so Windows drive/UNC paths match open buffers despite canonical verbatim prefixes. Unsaved
buffers retain their source identities and replace saved source text during workspace analysis.
The config crate's `schema_files_from_paths` and `locale_files_from_paths` share native discovery's
namespace derivation, ordering, locale validation, and collision checks without reading files.
Filesystem metadata, link checks, and reading remain the filesystem host's responsibility.
`MemoryWorkspace::source_plan` retains valid projects alongside configuration errors so one
invalid config cannot hide other workspace projects. The `linguini-lsp-wasm` crate supplies a
worker transport around this same service. The editor reads saved files through `workspace.fs`,
maps file/remote/virtual roots consistently, and leaves parsing and language features in Rust.
Native and universal VSIX packages include the worker; `linguini.server.runtime` selects auto,
native, or WASM. Auto uses WASM in browser/virtual workspaces and when an automatic desktop
native candidate is unusable. Explicit/workspace native launchers retain the protocol handshake.
Bindings and WASM binaries are generated during builds and remain outside Git.

Linguini files are highlighted by the recoverable Rust lexer and the shared schema/locale
semantic walk. `linguini-schema::highlight_tokens` classifies those tokens and occurrences;
LSP converts their source spans to UTF-16 positions. VS Code uses these semantic tokens,
including lexical colors while a declaration is incomplete. There is no separate TextMate
language grammar. Highlighting requires the matching server and semantic highlighting enabled.
Markdown Linguini fences forward their content to the same highlighter and map positions back
to the Markdown document.

`linguini highlight example.lgl` (or `.lgs`) emits versioned JSON with a token legend and
zero-based UTF-16 `line`, `start`, and `length` values and named token `type` fields. The
`linguini/highlight` LSP request accepts `language` (`lgs`, `lgl`, or the full language ID) and
`source` strings and returns the same response. LF, CRLF, and CR line endings use the same
coordinates. Both paths enforce document safety limits.

Site builds run the native highlighter and render escaped HTML into the ignored `.svelte-kit`
directory. Neither native token output nor generated message bundles are committed.
`pnpm --dir site highlight:build` generates current tokens and rendered examples together.
Shiki handles the Svelte example only.

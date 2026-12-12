# Linguini language specification v0.1

Status: frozen preview language contract. Version: `0.1`.

This document fixes the source-language boundary implemented by the `0.1.x` toolchain. The
detailed examples and behavioral explanations in [Language Reference](./reference.md) are
normative where they describe this version. A source-breaking grammar or semantic change requires
a new language version and a migration entry; adding diagnostics that reject a previously invalid
program does not.

## Source units

Linguini source is UTF-8. A schema unit has the `.lgs` extension. A locale unit has the `.lgl`
extension. Comments start with `//`; consecutive `///` comments attach documentation to the next
declaration only when no blank line or ordinary comment intervenes.

The maximum brace nesting depth is 64. Identifiers, delimiters, and keywords use the grammar
implemented by `linguini-syntax`; source spans are UTF-8 byte ranges with a source identity.
Malformed input may produce a recovered tree for diagnostics, but recovered declarations are not
valid program input.

## Schema grammar

A schema file is a sequence of these declarations:

- `enum Name { variant, ... }` declares a finite enum. Enum names are PascalCase and variants are
  lowercase identifiers.
- `type Name = Target` declares an alias. It may carry one formatter annotation.
- `message` or `message(name: Type, ...)` declares a message signature. Parameterless messages use
  a bare name; empty parentheses are invalid.
- `group { ... }` recursively contains messages and groups. Schema groups may be empty.

Primitive types are exactly `String`, `Number`, `Decimal`, `Date`, and `Boolean`. `Plural` is a
selector type produced from numeric values, not a host-language primitive. Formatter annotations
are `@number`, `@currency(code = EUR)`, and `@date(...)`. Option values use bare
identifiers: `style = percent`, `display = code`, `accounting = true`, `calendar = buddhist`,
and `skeleton = yMMMd`. Values containing punctuation use quoted strings, such as
`time_zone = "+05:30"`; quoted identifier values remain accepted. Currency codes are required
and have no implicit default. Editor suggestions for codes come from the pinned CLDR catalogue;
other closed options share the compiler's typed value domains. Number formatting accepts the
static `style` option: `decimal`, `percent`, `permille`, `scientific`, or `engineering`.
Omitting it selects decimal. Percent input
is a ratio scaled by 100 using the locale's pinned percent pattern before rounding. Per-mille
style reuses that layout and precision with the pinned per-mille symbol and scaling by 1000:
English `0.125` becomes `125‰`. Scientific
style uses the locale's pinned standard scientific pattern and exponent symbols. Engineering
style groups exponents in multiples of three, retaining locale affixes and digit requirements;
it supplies a minimal exponent when the pinned scientific pattern omits one. Date formatting
accepts
`style` and/or `time_style` values of `full`, `long`, `medium`, or `short`, or an exclusive
`skeleton = yMMMd` selecting an exact pinned Gregorian `availableFormats` ID. Repeating its
year field also selects a width variant, such as `yyMMMd` or `yyyyMMMd`. Other unambiguous
same-field numeric/text width matches include `yyyyMMdd` and `yMMMMd`; matching fields retain
locale pattern overrides, and hour/minute/second widths retain their locale defaults. Numeric
and textual fields never convert into each other. When no complete pattern matches, date and
time fields can resolve separately and combine using the pinned locale's date-time width.
Use `SSS` for the three millisecond digits alone. Fractions truncate or zero-pad to
the requested width. A clock with minutes and fractions includes seconds, so both
`HmSSS` and `HmsSSS` display seconds followed by the locale decimal separator and
three fractional digits.
Single-field skeletons `D`, `DD`, and `DDD` format day-of-year 1–366 with the requested
minimum digit count. `F` formats the weekday's occurrence within its month, from 1 to 5.
These numeric fields use locale digits and the selected time zone in every supported
calendar policy. Exact pinned skeletons retain precedence over their intrinsic layouts.
`time_zone` selects `UTC` (default), a signed `HH:MM` offset within −23:59…+23:59, or a
quoted IANA name such as `"America/New_York"`. Named zones use the offset in effect at the
input instant, including historical and daylight-saving changes. The selected zone applies
to calendar dates, eras, weeks, and day periods. Date-only and zone-less inputs identify UTC
instants, and a zone written in an input string takes precedence in identifying that instant.
A standalone ISO offset skeleton accepts one to five `X` or `x` characters. For example,
`@date(skeleton = XXX, time_zone = "+05:30")` returns `+05:30`. Uppercase `X` uses `Z`
at UTC. Lowercase `x` prints a numeric zero offset. These ISO fields always use ASCII digits.
Use `O` or `OOOO` for short or long localized GMT offsets. For example,
`@date(skeleton = HmO, time_zone = "+05:30")` includes the clock and the localized offset.
For named zones, `z` and `zzzz` select short and long seasonal names.
Use `v` or `vvvv` for a generic name such as `Eastern Time`. When regional clocks
disagree, the name can include a country or city, as in `Pacific Time (Mexico)`.
Clock skeletons can include an ISO offset, for example `HmXXX`. The locale’s clock pattern
controls where the offset appears. Matching uses the selected calendar’s available formats
and clock styles, including their hour cycle and field widths.
Exact and complete same-field matches retain precedence. Conflicting equally close patterns,
other missing fields, and unsupported fields fail generation.
Currency formatting accepts `display` values of `symbol`, `code`, or `narrowSymbol`, and
`accounting` values of `true` or `false`, alongside its three-letter `code`. Omitted display selects the localized symbol;
code display uses uppercase ISO text with the selected locale's currency pattern and precision.
Narrow display selects the pinned narrow symbol, falling back to the standard symbol when no
narrow alternative exists. For example, English CAD uses `$` instead of `CA$`.
Type restrictions and the remaining skeleton-matching limits are documented in the reference.

Sibling message and group names share one namespace. Duplicate declarations, duplicate enum
variants, duplicate parameters, alias cycles, unknown types, and message/group collisions are
invalid.

## Locale grammar

A locale file is a sequence of these declarations:

- `enum Name { variant, ... }` declares locale-owned selector metadata.
- `override` before a declaration explicitly replaces an inherited declaration of the same kind.
- `let name = pattern` declares a reusable string value.
- `form Name(Type, ...) { branches }` declares a typed selector function without named string
  inputs.
- `fn Name(Type, name: Type, ...) { branches }` declares a typed function. Unnamed leading inputs
  dispatch; named trailing inputs are lexical string/value bindings. With no dispatch inputs,
  one `_` branch supplies the body; empty input lists follow the same rule. Other keys and
  nested dispatch are invalid in that case.
- `impl Enum { variant { ... } }` associates properties and forms with enum variants.
- `message = pattern` implements a schema message.
- `group { ... }` recursively contains message implementations and groups. Locale groups may not
  be empty.

Branch keys are enum variants, CLDR plural categories, or `_`. A wildcard is last and covers all
remaining values. Nested branch blocks represent the next dispatch input. Multi-key form branches
are preserved as independent selectors.

Patterns contain text and `{expression}` placeholders. Expressions distinguish references from
calls, support qualified paths, formatter annotations, and the inline `fn(inputs) { branches }`
expression. Inline inputs are selector expressions followed by optional named bindings. Inline
functions form lexical closures over surrounding parameters and bindings.

Inline text ends at its structural line boundary. `"""..."""` is a dedented semantic block;
`raw"""..."""` preserves content bytes. `{{` emits a literal opening brace. Quoted fragments can
contain structural delimiters as text. The first non-whitespace characters after `=` or `=>`
select the mode: an unquoted start keeps later quotes and backslashes literal until the line or
structural boundary. A quoted start enables decoded string fragments with the escapes listed in
the reference; placeholders are outside those fragments. Multiline blocks retain literal
backslashes and single/double quotes, interpolate placeholders, and close at the next triple
quote. Dedented blocks normalize line endings and remove structural edge lines/common indentation;
raw blocks preserve whitespace and line endings.

## Names and resolution

The schema file path relative to `paths.schema`, including its stem, forms the filesystem
namespace. A locale file's parent path relative to `paths.locale` forms the same namespace; its
stem is the locale tag. Recursive source groups extend message paths. `project.name` never prefixes
language symbols.

The filesystem namespace scopes every declaration kind. Canonical dotted paths identify messages,
enums, aliases, variables, forms, and functions across analysis, IR, diagnostics, LSP operations,
and code generation. Linguini v0.1 has no source-level import or export declaration.

## Static semantics

Valid projects satisfy all of these rules before code generation:

- every locale implements required schema messages in its matching namespace;
- every reference resolves to the correct declaration kind;
- calls satisfy arity and all resolvable argument types;
- enum and plural selector trees are exhaustive;
- wildcard and duplicate arms are reachable and unambiguous;
- implementations name declared enum variants and required forms;
- formatter names, arguments, and input types are valid;
- variable and helper dependency graphs are acyclic.

The named diagnostics are `param_order`, `unreachable_arm`, `collapsible_arms`,
`fn_without_strings`, `incomplete_impl`, `redundant_wildcard`, and `unused_message`.
`incomplete_impl` is an error; the others are warnings. There is no inline suppression syntax in
v0.1.

## Generated host contract

The v0.1 JavaScript boundary is ESM-only. CommonJS and a module-format configuration switch are not
part of this language version. Parameterless messages are string values. Parameterized messages
have positional and named-object TypeScript/JSDoc call forms backed by one generated implementation.
Generated declarations, runtime modules, and the bundler namespace transform use the same schema
types and canonical paths.

Language semantics end at validated IR. Framework adapters, locale persistence, routing, package
layout, and output-file ownership are integration contracts documented separately.

## Conformance

`tests/fixtures/golden/syntax/all.lgs` and `all.lgl` are the positive grammar corpus for this
version. `tests/fixtures/invalid` is the negative recovery corpus. Parser tests execute both, and
the documentation conformance gates execute every registered Linguini block in the reference and
guides. The formatter additionally proves semantic preservation and idempotence over the supported
syntax.

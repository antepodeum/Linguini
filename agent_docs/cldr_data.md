# CLDR data architecture

`linguini-cldr` consumes the versioned Rust tables under `src/data/generated`.
`linguini-cldr-macros` is an offline maintainer tool, rather than a procedural macro or
consumer build dependency. Regeneration is explicit; ordinary builds use the existing tables.

The source is CLDR JSON 48.2.0, commit
`bb334e8d6250c9363e957e131bf7e6d08ec72f91`. The generator verifies the checkout identity,
package versions, locale coverage, and consumed-input SHA-256 before writing output. The
manifest records the source identity, input profile, artifact hash, and coverage. Generation
and `--check` use the same deterministic path without fetching upstream data.

Numeric patterns compile in `linguini-cldr-macros/src/formatting.rs`. Subpattern scanning keeps
escaped padding characters opaque; padding is valid only at the four affix/number boundaries.
Rounding digits contribute to mandatory widths as ordinary zero placeholders do. Padding uses
the shared `linguini_cldr::NumberPadding` model consumed by the common number-format plan.
Significant precision starts at the first `@`; earlier hashes only position grouping. Required
digits must precede optional digits in fractions and follow them in fixed integer patterns.
Significant digits form one contiguous required run. Empty interior/trailing integer groups, grouped scientific
mantissas, and mixed significant/fixed decimal syntax are rejected by the offline compiler.
The skeleton scanner reserves `+` for an exponent sign only immediately after `E`; a later plus
belongs to the localized affix. A final empty negative subpattern preserves implicit negation.
Affix quoting is checked before symbol substitution, preventing numeric metacharacters outside
the skeleton from silently becoming literals. Leading decimal/grouping forms compile into
numeric metadata; fraction-only scientific mantissas use zero integer width and literal fraction
precision. Padding escapes remain opaque to these checks.
Affix lexing and symbol substitution live in `formatting/affix.rs`. Literal text and currency
slots use the shared `NumberAffixPart` model with owned text during compilation and borrowed
text in the checked tables. Compact `NumberAffix` values distinguish literals, single slots,
and composite fragments. The common number plan resolves only explicit slots to currency text;
quoted currency marks remain opaque literals. ISO-code `¤¤` markers use `CurrencyCode` slots,
resolved independently of localized symbols through `NumberFormatPlan::new_with_currency_code`.
Missing code context fails during planning. Other currency display widths fail explicitly until
their semantics are implemented.

Profile v8 added decimal-separator visibility in the shared numeric pattern metadata. A
trailing decimal in the mantissa sets `decimal_separator_always`; quoted punctuation and optional
fraction placeholders do not. The common number plan carries the choice into native previews
and build-time template selection. Profile v8 sets all 3,438 pattern parts to `false`; that addition
otherwise preserved the previous compiler artifact. Profile v9 adds typed affixes. Flattening
all 6,876 affixes back to text reproduces the v8 artifact byte for byte; all other metadata is
unchanged. Pinned literal fragments contain no currency marks, preserving existing substitutions.
Profile v10 retains full standard/accounting `alphaNextToNumber` alternatives as optional static
pattern references. Borrowing avoids enlarging copied locale records with two more complete
patterns. `linguini-codegen/src/numbers/currency.rs` selects the whole pattern using Unicode
16.0 General Category L at the symbol boundary facing the number, matching the pinned input
profile. It owns style fallback, code normalization, symbol lookup, separators, precision, and
rounding for both native previews and ECMAScript rendering. Classification tables remain in the
compiler; application output contains only the selected numeric implementation and literals.
Profile v11 gives each number/currency/date/calendar record an explicit scoped static owner.
Private lookup functions return a static reference; public lookup functions copy the selected
record after locale fallback, retaining their existing owned return types. Explicit ownership
also supports calendar rows that refer to shared static symbol groups. This avoids constructing
large records in every unoptimized match arm. A 256 KiB thread exercises the formatting lookup
families across the supported locale candidates. Compiler-table storage stays separate from
application output; the borrowing change preserves every previous record value.

Profile v12 adds optional scientific integer-width metadata. Fixed-digit scientific patterns
retain their integer placeholders as `max_integer_digits: Some(width)`; ordinary and explicit
significant-digit patterns use `None`. Leading hashes in those other patterns remain unrestricted
by scientific width limits. Removing the 5,265 added fields reproduces the v11 artifact byte for
byte; source inputs and all previous metadata are unchanged. Shared scientific plans resolve
fixed widths, engineering exponent steps, effective precision, and carried-mantissa proofs.
Both ECMAScript templates and native numeric previews consume that plan. Application output
receives the selected operations and constants rather than pattern metadata or a CLDR parser.

Profile v13 adds the standard scientific pattern for every one of the 766 number records.
The same offline parser compiles `#E0`, bracketed forms, and the exponent-free Lao/Sinhala
patterns from their default numbering system. Removing the 766 new fields reproduces the
v12 artifact byte for byte; source identities, input hashes, and coverage counts are unchanged.
`NumberFormatPlan::number` selects decimal, percent, or scientific patterns for both generated
code and native previews. Explicit decimal requests share the implicit default. Only selected
plan operations and literal symbols reach application output.

The calendar profile covers Gregorian, Buddhist, ROC, and Japanese data: 3,060 locale/calendar
pairs, contextual symbols, eras, skeletons, day periods, week rules, and GMT formats. Equal
symbol tables share storage. Hawaiian retains its explicit unsupported Roman-month exclusion.

The shared date planner selects Gregorian, Buddhist, or ROC request records before emission.
`CalendarYearPlan` supplies a constant year offset and single/two-era semantics to both native
previews and ECMAScript templates. Buddhist `G` folds into adjacent literals. Calendar IDs,
pattern matching, and symbol lookup remain compiler operations; generated output contains
only selected arithmetic, scalar comparisons, and literals. Japanese data remains available
to the compiler but application requests are not yet supported.

Supplemental day-period lookup uses structural locale parents through the explicit `DayPeriods`
component. Main-locale parent overrides and non-default-script roots do not apply: `zh-Hant`
and `zh-TW` inherit Chinese rules, while retaining their own localized calendar symbols.
The pinned rules/tables and their hashes are unchanged; compilation resolves the corrected rule
selection before emitting scalar comparisons and labels.

Week preference validity comes from the pinned territory/subdivision containment and alias
metadata. The regular sets contain 257 regions and 5,027 subdivisions, excluding grouping
regions and obsolete aliases. They are checked for exact agreement with the bundled CLDR 48.2
validity file, which also supplies 626 deprecated subdivisions and 257 unknown subdivision IDs.
The common extension-alias table applies 147 subdivision replacements to `rg` and `sd` before
validity checks. `sd` accepts regular/deprecated IDs; `rg` accepts regular/unknown IDs.

The bundled source is `linguini-cldr-macros/data/subdivision.xml`, copied unchanged from CLDR
`release-48-2`, commit `11299982335beb974c1c63c45265184e759c0f41`. Its provenance, byte count,
and verified SHA-256 are recorded under `inputs.bundled_sources` in the generated manifest.
The existing input-tree counts and hash describe the CLDR JSON checkout. XML parsing belongs
only to the offline maintainer tool; `linguini-cldr` retains no normal dependencies.

The maintainer generator owns table construction in `src/week.rs`, validity parsing in
`src/validity.rs`, and alias lowering in `src/locale.rs`. The shared resolver is `linguini-cldr/src/locale/week.rs`; native previews and
code generators use its effective first weekday and minimum days. `linguini-codegen` owns
week arithmetic and finite wording plans. Application JavaScript receives specialized
arithmetic and text choices, without these validity tables or a CLDR interpreter.

//! Build-time rendering of shared ECMAScript source templates.

use std::sync::OnceLock;

use crate::EcmaTemplateEngine;
use minijinja::Value;

// A registration key also identifies its embedded file.
macro_rules! templates {
    ($($path:literal),+ $(,)?) => {
        [$(($path, include_str!(concat!("../templates/", $path, ".jinja")))),+]
    };
}

macro_rules! fragments {
    ($(#[$attr:meta])* $name:ident, $directory:literal, { $($variant:ident => $file:literal),+ $(,)? }) => {
        $(#[$attr])*
        pub(crate) enum $name { $($variant),+ }

        impl $name {
            const SOURCES: &'static [(&'static str, &'static str)] = &[$((
                concat!($directory, "/", $file),
                include_str!(concat!("../templates/", $directory, "/", $file, ".jinja")),
            )),+];

            pub(crate) fn render(self, values: Value) -> String {
                render(match self {
                    $(Self::$variant => concat!($directory, "/", $file)),+
                }, values)
            }
        }
    };
}

// Keep related syntax in one template while exposing each fragment with a Rust signature.
macro_rules! template_macros {
    ($module:ident, $template:literal, { $($name:ident($($arg:ident: $ty:ty),*)),+ $(,)? }) => {
        pub(crate) mod $module {
            $(pub(crate) fn $name($($arg: $ty),*) -> String {
                super::environment().render_macro($template, stringify!($name), &[$($arg.into()),*])
            })+
        }
    };
}

template_macros!(edge, "module/edge", {
    side_effect(specifier: &str), default_import(local: &str, specifier: &str),
    namespace_import(local: &str, specifier: &str),
    named_import(names: minijinja::Value, specifier: &str, type_only: bool),
    named_export(names: minijinja::Value, specifier: &str, type_only: bool),
    export_all(specifier: &str, type_only: bool),
});

template_macros!(host, "types/host", {
    numeric_input(), date_input(), string_union(variants: minijinja::Value),
});

template_macros!(signature, "types/signature", {
    positional(parameters: minijinja::Value), named(parameters: minijinja::Value),
    tuple(parameters: minijinja::Value), named_argument(parameters: minijinja::Value),
    rest(name: &str), callable_declaration(parameters: minijinja::Value),
    callable_jsdoc(parameters: minijinja::Value),
});

template_macros!(integer, "formatters/number_integer", {
    digits(source: &str, width: u8), optional(source: &str), scaled(helper: &str, width: u8),
});

template_macros!(fraction, "formatters/number_fraction", {
    unlimited(), fixed_significant(zero: &str, maximum: u16, engineering: bool),
    fixed_fraction(width: u8, pad: bool), trim(input: &str, reuse_input: bool),
    trim_after(minimum: u8, input: &str, reuse_input: bool),
});

template_macros!(plural_reuse, "expressions/plural_reuse", {
    read(name: &str, expression: &str), selector(name: &str, parameter: &str, classifier: &str),
    bindings(parameter: &str, reusable: &str, category: &str),
    first(category: &str, call: &str), later(reusable: &str, category: &str, call: &str),
});

template_macros!(whole_tail, "plural/operands/whole_integer_tail", {
    one(assign: bool), two(assign: bool), many(assign: bool, width: usize),
});

template_macros!(rounding, "number_rounding", {
    scale(factor: u16, shift: u8), scale_and_round(name: &str, shift: u8),
    unit(name: &str, width: u16, normalized: bool),
    multiple(name: &str, width: u8, increment: &str, half: &str, half_fraction: bool),
    significant(name: &str, digits: u16, integer_width: Option<u8>),
});

template_macros!(doc_tag, "types/doc_tag", {
    overload(), param(name: &str, ty: &str), returns(ty: &str), typedef(name: &str, ty: &str),
});

fragments!(DateFragment, "formatters/date_fields", {
    AmPm => "am_pm",
    Day => "day",
    DayOfYear => "day_of_year",
    DayOfYearBody => "day_of_year_body",
    Era => "era",
    EraNames => "era_names",
    ExtendedYear => "extended_year",
    IndianBody => "indian_body",
    FractionalSecond => "fractional_second",
    JulianDay => "julian_day",
    MillisecondOfDay => "millisecond_of_day",
    Hour11 => "hour_11",
    Hour12 => "hour_12",
    Hour23 => "hour_23",
    Hour24 => "hour_24",
    LiteralChoice => "literal_choice",
    OffsetLiteral => "offset_literal",
    ZoneName => "zone_name",
    ZoneSchedule => "zone_schedule",
    LocalizeDigits => "localize_digits",
    LocalWeekday => "local_weekday",
    Minute => "minute",
    Month => "month",
    MonthName => "month_name",
    PeriodBinding => "period_binding",
    Quarter => "quarter",
    QuarterName => "quarter_name",
    Second => "second",
    Week => "week",
    WeekYear => "week_year",
    WeekdayInMonth => "weekday_in_month",
    WeekdayName => "weekday_name",
    Year => "year",
});

// Declaration order places each plural binding after its dependencies.
fragments!(#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
    PluralOperandFragment, "plural/operands", {
    Digits => "digits",
    Integer => "integer",
    IntegerTail => "integer_tail",
    Fraction => "fraction",
    TrimmedFraction => "trimmed_fraction",
    IntegerValue => "integer_value",
    VisibleFractionDigits => "visible_fraction_digits",
    SignificantFractionDigits => "significant_fraction_digits",
    FractionValue => "fraction_value",
    FractionTail => "fraction_tail",
    SignificantFractionValue => "significant_fraction_value",
    HasFractionFromValue => "has_fraction_from_value",
    HasFractionFromTrimmed => "has_fraction_from_trimmed",
    HasFractionFromFraction => "has_fraction_from_fraction",
    HasFractionFromDigits => "has_fraction_from_digits",
    CompactExponent => "compact_exponent",
});

fragments!(PluralPredicateFragment, "plural/predicates", {
    Equal => "equal",
    Interval => "interval",
    FractionalInterval => "fractional_interval",
    Fraction => "fraction",
    All => "all",
    Any => "any",
    Group => "group",
    Negate => "negate",
});

fragments!(DispatchFragment, "dispatch", {
    Bind => "bind",
    Evaluate => "evaluate",
    Return => "return",
    Guard => "guard",
    If => "if",
    Switch => "switch",
    Missing => "missing",
});

fragments!(ExpressionFragment, "expressions", {
    Object => "object",
    Concat => "concat",
    StringCoercion => "string",
    LiteralAttribute => "literal_attribute",
    Call => "call",
    FormLookup => "form_lookup",
    DefineProperties => "define_properties",
});

fn environment() -> &'static EcmaTemplateEngine {
    static ENVIRONMENT: OnceLock<EcmaTemplateEngine> = OnceLock::new();
    ENVIRONMENT.get_or_init(|| {
        let sources = templates![
            "module/edge",
            "expressions/plural_reuse",
            "types/host",
            "types/documentation",
            "types/object",
            "types/doc_tag",
            "types/signature",
            "declarations/constant",
            "declarations/function",
            "declarations/callable",
            "declarations/alias",
            "declarations/default",
            "declarations/property",
            "module/exports",
            "module/value_export",
            "module/import_typedefs",
            "index_declarations",
            "module/constant",
            "module/form",
            "module/message",
            "module/message_property",
            "module/object",
            "module/locale_default",
            "module/normalization",
            "functions",
            "property",
            "formatters/date",
            "formatters/date_offset",
            "formatters/date_zone",
            "formatters/date_zone_history",
            "formatters/date_zone_schedule",
            "formatters/date_zone_fields",
            "formatters/date_access",
            "formatters/date_fields/numeric",
            "formatters/types",
            "formatter_call",
            "formatters/number",
            "formatters/currency_unit",
            "formatters/compact_rounding",
            "formatters/compact_forms",
            "formatters/compact_suffixes",
            "formatters/selected_affix",
            "formatters/number_integer",
            "formatters/number_fraction",
            "formatters/number_padding",
            "dispatch_function",
            "selector",
            "local_function",
            "plural",
            "plural/moduli",
            "project/locale",
            "project/locale_declarations",
            "project/index",
            "project/catalog",
            "project/catalog_declarations",
            "project/static_catalog",
            "project/static_catalog_declarations",
            "number_rounding",
            "plural/operands/whole_integer_tail",
            "number_helpers",
            "digit_lookup",
            "digit_helpers",
            "formatters/date_body",
            "formatters/japanese_year",
            "formatters/japanese_helpers",
            "formatters/calendar_year",
            "formatters/week_date",
            "formatters/week_number",
            "week_year_helpers",
            "date_helpers",
            "plural_input",
            "project/signatures",
            "project/jsdoc",
            "project/declaration",
            "provider_runtime",
            "shared_signatures",
            "shared",
            "shared_declarations",
        ];
        EcmaTemplateEngine::new(
            sources
                .into_iter()
                .chain(PluralOperandFragment::SOURCES.iter().copied())
                .chain(PluralPredicateFragment::SOURCES.iter().copied())
                .chain(DateFragment::SOURCES.iter().copied())
                .chain(DispatchFragment::SOURCES.iter().copied())
                .chain(ExpressionFragment::SOURCES.iter().copied()),
        )
    })
}

pub(crate) fn render(name: &str, values: Value) -> String {
    environment().render(name, values)
}

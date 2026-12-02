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

macro_rules! date_fragments {
    ($($variant:ident => $file:literal),+ $(,)?) => {
        pub(crate) enum DateFragment { $($variant),+ }

        impl DateFragment {
            const SOURCES: &'static [(&'static str, &'static str)] = &[$((
                concat!("formatters/date_fields/", $file),
                include_str!(concat!("../templates/formatters/date_fields/", $file, ".jinja")),
            )),+];

            pub(crate) fn render(self, values: Value) -> String {
                render(match self {
                    $(Self::$variant => concat!("formatters/date_fields/", $file)),+
                }, values)
            }
        }
    };
}

date_fragments! {
    AmPm => "am_pm",
    Day => "day",
    DayOfYear => "day_of_year",
    DayOfYearBody => "day_of_year_body",
    Era => "era",
    EraNames => "era_names",
    FractionalSecond => "fractional_second",
    Hour11 => "hour_11",
    Hour12 => "hour_12",
    Hour23 => "hour_23",
    Hour24 => "hour_24",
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
}

fn environment() -> &'static EcmaTemplateEngine {
    static ENVIRONMENT: OnceLock<EcmaTemplateEngine> = OnceLock::new();
    ENVIRONMENT.get_or_init(|| {
        let sources = templates![
            "module/edge",
            "types/expression",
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
            "expression",
            "property",
            "formatters/date",
            "formatters/date_offset",
            "formatters/date_access",
            "formatters/date_parts",
            "formatters/date_fields/numeric",
            "formatters/types",
            "formatter_call",
            "formatters/number",
            "formatters/number_fraction",
            "formatters/number_padding",
            "dispatch",
            "dispatch_function",
            "selector",
            "local_function",
            "plural",
            "plural_predicates",
            "project/locale",
            "project/locale_declarations",
            "project/index",
            "number_rounding",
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
            "plural_operands",
            "project/signatures",
            "provider_runtime",
            "shared_signatures",
            "shared",
            "shared_declarations",
        ];
        EcmaTemplateEngine::new(
            sources
                .into_iter()
                .chain(DateFragment::SOURCES.iter().copied()),
        )
    })
}

pub(crate) fn render(name: &str, values: Value) -> String {
    environment().render(name, values)
}

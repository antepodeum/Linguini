//! Select and render a concrete field fragment from shared date semantics.

use linguini_codegen::{DateFieldKind, DateFieldPlan};
use minijinja::{context, Value};

pub(super) fn render(field: &DateFieldPlan, values: Value, clock: &Value) -> String {
    let template = match field.kind {
        DateFieldKind::Year => "formatters/date_fields/year",
        DateFieldKind::WeekYear => "formatters/date_fields/week_year",
        DateFieldKind::Month | DateFieldKind::StandaloneMonth => "formatters/date_fields/month",
        DateFieldKind::Quarter | DateFieldKind::StandaloneQuarter => {
            "formatters/date_fields/quarter"
        }
        DateFieldKind::Weekday => "formatters/date_fields/weekday_name",
        DateFieldKind::LocalWeekday | DateFieldKind::StandaloneWeekday if field.width <= 2 => {
            "formatters/date_fields/local_weekday"
        }
        DateFieldKind::LocalWeekday | DateFieldKind::StandaloneWeekday => {
            "formatters/date_fields/weekday_name"
        }
        DateFieldKind::Day => "formatters/date_fields/day",
        DateFieldKind::WeekdayInMonth => "formatters/date_fields/weekday_in_month",
        DateFieldKind::WeekOfYear | DateFieldKind::WeekOfMonth => "formatters/date_fields/week",
        DateFieldKind::Hour23 => "formatters/date_fields/hour_23",
        DateFieldKind::Hour12 => "formatters/date_fields/hour_12",
        DateFieldKind::Hour11 => "formatters/date_fields/hour_11",
        DateFieldKind::Hour24 => "formatters/date_fields/hour_24",
        DateFieldKind::Minute => "formatters/date_fields/minute",
        DateFieldKind::Second => "formatters/date_fields/second",
        DateFieldKind::FractionalSecond => "formatters/date_fields/fractional_second",
        DateFieldKind::DayPeriod
        | DateFieldKind::FixedDayPeriod
        | DateFieldKind::FlexibleDayPeriod
            if field.period.is_some() =>
        {
            "formatters/date_fields/period_binding"
        }
        DateFieldKind::DayPeriod
        | DateFieldKind::FixedDayPeriod
        | DateFieldKind::FlexibleDayPeriod => "formatters/date_fields/am_pm",
        DateFieldKind::Era if field.symbols.names.is_some() => "formatters/date_fields/era_names",
        DateFieldKind::Era => "formatters/date_fields/era",
    };
    // Field fragments produce expressions; their file-ending whitespace is not source content.
    crate::templates::render(template, context! { part => values, clock })
        .trim()
        .to_owned()
}

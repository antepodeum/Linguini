//! Select and render a concrete field fragment from shared date semantics.

use crate::templates::DateFragment;
use linguini_codegen::{DateFieldKind, DateFieldPlan};
use minijinja::{context, Value};

#[derive(Clone)]
pub(super) struct DateExpression {
    pub(super) source: String,
    pub(super) localize_digits: bool,
}

impl DateExpression {
    pub(super) fn plain(source: String) -> Self {
        Self {
            source,
            localize_digits: false,
        }
    }
}

pub(super) fn compose(parts: &[DateExpression], localize_whole: bool) -> String {
    use std::borrow::Cow;
    let localize_whole = localize_whole && parts.len() > 1;
    let values: Vec<_> = parts
        .iter()
        .map(|part| {
            if part.localize_digits && !localize_whole {
                Cow::Owned(
                    DateFragment::LocalizeDigits
                        .render(context! { value => &part.source, group => false }),
                )
            } else {
                Cow::Borrowed(part.source.as_str())
            }
        })
        .collect();
    let value = match values.as_slice() {
        [] => crate::ecmascript::string_literal(""),
        [value] => value.to_string(),
        _ => crate::templates::ExpressionFragment::Concat.render(context! { values }),
    };
    if localize_whole {
        DateFragment::LocalizeDigits.render(context! { value, group => true })
    } else {
        value
    }
}

pub(super) fn render(field: &DateFieldPlan, values: Value, clock: &Value) -> String {
    let template = match field.kind {
        DateFieldKind::Year => DateFragment::Year,
        DateFieldKind::ExtendedYear | DateFieldKind::RelatedYear => DateFragment::ExtendedYear,
        DateFieldKind::JulianDay => DateFragment::JulianDay,
        DateFieldKind::WeekYear => DateFragment::WeekYear,
        DateFieldKind::Month | DateFieldKind::StandaloneMonth if field.symbols.names.is_some() => {
            DateFragment::MonthName
        }
        DateFieldKind::Month | DateFieldKind::StandaloneMonth => DateFragment::Month,
        DateFieldKind::Quarter | DateFieldKind::StandaloneQuarter
            if field.symbols.names.is_some() =>
        {
            DateFragment::QuarterName
        }
        DateFieldKind::Quarter | DateFieldKind::StandaloneQuarter => DateFragment::Quarter,
        DateFieldKind::Weekday => DateFragment::WeekdayName,
        DateFieldKind::LocalWeekday | DateFieldKind::StandaloneWeekday if field.width <= 2 => {
            DateFragment::LocalWeekday
        }
        DateFieldKind::LocalWeekday | DateFieldKind::StandaloneWeekday => DateFragment::WeekdayName,
        DateFieldKind::DayOfYear => DateFragment::DayOfYear,
        DateFieldKind::Day => DateFragment::Day,
        DateFieldKind::WeekdayInMonth => DateFragment::WeekdayInMonth,
        DateFieldKind::WeekOfYear | DateFieldKind::WeekOfMonth => DateFragment::Week,
        DateFieldKind::Hour23 => DateFragment::Hour23,
        DateFieldKind::Hour12 => DateFragment::Hour12,
        DateFieldKind::Hour11 => DateFragment::Hour11,
        DateFieldKind::Hour24 => DateFragment::Hour24,
        DateFieldKind::Minute => DateFragment::Minute,
        DateFieldKind::Second => DateFragment::Second,
        DateFieldKind::FractionalSecond => DateFragment::FractionalSecond,
        DateFieldKind::MillisecondOfDay => DateFragment::MillisecondOfDay,
        DateFieldKind::DayPeriod
        | DateFieldKind::FixedDayPeriod
        | DateFieldKind::FlexibleDayPeriod
            if field.period.is_some() =>
        {
            DateFragment::PeriodBinding
        }
        DateFieldKind::DayPeriod
        | DateFieldKind::FixedDayPeriod
        | DateFieldKind::FlexibleDayPeriod => DateFragment::AmPm,
        DateFieldKind::Era if field.symbols.names.is_some() => DateFragment::EraNames,
        DateFieldKind::Era => DateFragment::Era,
    };
    // Field fragments produce expressions; their file-ending whitespace is not source content.
    template
        .render(context! { part => values, clock })
        .trim()
        .to_owned()
}

/// Reuse civil fields prepared by the surrounding calendar or week calculation.
pub(super) fn ordinal_setup(plan: &linguini_codegen::DatePatternPlan, japanese: bool) -> String {
    use DateFieldKind as Field;
    let has = |kind| plan.fields.contains(&kind);
    if !has(Field::DayOfYear) {
        return String::new();
    }
    let shifted = plan.utc_offset.minutes() != 0;
    let week_year = has(Field::WeekYear) || has(Field::WeekOfYear);
    let year_and_era = has(Field::Year)
        && has(Field::Era)
        && matches!(
            plan.calendar_year,
            linguini_codegen::CalendarYearPlan::Linear { offset: 0, .. }
        );
    DateFragment::DayOfYearBody.render(context! {
        cached_month => shifted || japanese || week_year || has(Field::WeekOfMonth),
        cached_day => shifted || japanese,
        cached_year => shifted || japanese || week_year || year_and_era || has(Field::ExtendedYear) || has(Field::RelatedYear),
    })
}

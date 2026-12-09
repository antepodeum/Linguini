//! Attach one missing calendar field to a resolved component pattern.

use super::{direct_component_pattern, fields, visit_fields, MatchFailure};
use crate::DateFieldKind;
use linguini_cldr::{CalendarFormatData, DateAppendField};
use std::collections::BTreeSet;

pub(super) fn pattern(
    calendar: &CalendarFormatData,
    skeleton: &str,
) -> Result<String, MatchFailure> {
    let fields = fields(skeleton).ok_or(MatchFailure::Missing)?;
    if fields.len() < 2 {
        return Err(MatchFailure::Missing);
    }

    // Date and clock components are matched separately. Reject requests that ask
    // for the same calendar field twice, such as a formatting and stand-alone month.
    let mut groups = BTreeSet::new();
    let mut fields = fields
        .into_iter()
        .map(|(symbol, width)| {
            let kind = DateFieldKind::from_symbol(symbol)?;
            let field = append_field(kind)?;
            (kind.supports_width(width, true) && groups.insert(field))
                .then_some((field, symbol, width))
        })
        .collect::<Option<Vec<_>>>()
        .ok_or(MatchFailure::Missing)?;
    if fields.iter().any(|(field, ..)| is_clock(*field))
        && fields.iter().any(|(field, ..)| !is_clock(*field))
    {
        return Err(MatchFailure::Missing);
    }
    // Prefer a base containing the larger calendar units when several subsets match.
    fields.sort_by_key(|(field, ..)| std::cmp::Reverse(field_order(*field)));
    for (field, symbol, width) in fields {
        let base: String = skeleton.chars().filter(|&value| value != symbol).collect();
        let base = match direct_component_pattern(calendar, &base) {
            Ok(base) => base,
            Err(MatchFailure::Missing) => continue,
            Err(error) => return Err(error),
        };
        let already_has_field = visit_fields(&base, |_, symbol, _| {
            (DateFieldKind::from_symbol(symbol).and_then(append_field) != Some(field)).then_some(())
        })
        .is_none();
        if already_has_field {
            continue;
        }
        let component = symbol.to_string().repeat(width);
        let extra = direct_component_pattern(calendar, &component).unwrap_or(component);
        if let Some(result) = super::super::append::compose(calendar, field, &base, &extra) {
            return Ok(result);
        }
    }
    Err(MatchFailure::Missing)
}

fn append_field(kind: DateFieldKind) -> Option<DateAppendField> {
    use DateFieldKind as Kind;
    Some(match kind {
        Kind::Era => DateAppendField::Era,
        Kind::Year | Kind::ExtendedYear | Kind::RelatedYear | Kind::WeekYear => {
            DateAppendField::Year
        }
        Kind::Quarter | Kind::StandaloneQuarter => DateAppendField::Quarter,
        Kind::Month | Kind::StandaloneMonth => DateAppendField::Month,
        Kind::WeekOfYear => DateAppendField::Week,
        Kind::LocalWeekday | Kind::StandaloneWeekday | Kind::Weekday => DateAppendField::DayOfWeek,
        Kind::Day => DateAppendField::Day,
        Kind::Hour23 | Kind::Hour12 | Kind::Hour11 | Kind::Hour24 => DateAppendField::Hour,
        Kind::Minute => DateAppendField::Minute,
        Kind::Second => DateAppendField::Second,
        Kind::DayOfYear
        | Kind::WeekdayInMonth
        | Kind::JulianDay
        | Kind::WeekOfMonth
        | Kind::FractionalSecond
        | Kind::MillisecondOfDay
        | Kind::DayPeriod
        | Kind::FixedDayPeriod
        | Kind::FlexibleDayPeriod => return None,
    })
}

fn is_clock(field: DateAppendField) -> bool {
    matches!(
        field,
        DateAppendField::Hour
            | DateAppendField::Minute
            | DateAppendField::Second
            | DateAppendField::TimeZone
    )
}

fn field_order(field: DateAppendField) -> u8 {
    match field {
        DateAppendField::Era => 0,
        DateAppendField::Year => 1,
        DateAppendField::Quarter => 2,
        DateAppendField::Month => 3,
        DateAppendField::Week => 4,
        DateAppendField::DayOfWeek => 5,
        DateAppendField::Day => 6,
        DateAppendField::Hour => 7,
        DateAppendField::Minute => 8,
        DateAppendField::Second => 9,
        DateAppendField::TimeZone => 10,
    }
}

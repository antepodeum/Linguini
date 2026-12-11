//! Attach missing calendar fields to the largest matching component pattern.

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
    // At most seven date or three clock groups. Omit as few fields as possible,
    // preferring to keep the larger units in the locale's own pattern on ties.
    fields.sort_by_key(|(field, ..)| std::cmp::Reverse(field_order(*field)));
    let all = (1usize << fields.len()) - 1;
    let mut omissions = (1..all).collect::<Vec<_>>();
    omissions.sort_by_key(|mask| mask.count_ones());
    for mask in omissions {
        let missing = fields
            .iter()
            .enumerate()
            .rev()
            .filter_map(|(index, field)| (mask & (1 << index) != 0).then_some(*field));
        let base: String = skeleton
            .chars()
            .filter(|&value| !missing.clone().any(|(_, symbol, _)| value == symbol))
            .collect();
        let base = match direct_component_pattern(calendar, &base) {
            Ok(base) => base,
            Err(MatchFailure::Missing) => continue,
            Err(error) => return Err(error),
        };
        if let Some(result) = append_missing(calendar, base, missing)? {
            return Ok(result);
        }
    }
    Err(MatchFailure::Missing)
}

fn append_missing(
    calendar: &CalendarFormatData,
    mut base: String,
    missing: impl Iterator<Item = (DateAppendField, char, usize)>,
) -> Result<Option<String>, MatchFailure> {
    for (field, symbol, width) in missing {
        // Some calendars include the era in their year pattern.
        let already_present = visit_fields(&base, |_, symbol, _| {
            (DateFieldKind::from_symbol(symbol).and_then(append_field) != Some(field)).then_some(())
        })
        .is_none();
        if already_present {
            return Ok(None);
        }
        let component = symbol.to_string().repeat(width);
        let extra = match direct_component_pattern(calendar, &component) {
            Ok(pattern) => pattern,
            Err(MatchFailure::Missing) => component,
            Err(error) => return Err(error),
        };
        let Some(composed) = super::super::append::compose(calendar, field, &base, &extra) else {
            return Ok(None);
        };
        base = composed;
    }
    Ok(Some(base))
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

#[cfg(test)]
mod tests {
    use super::super::pattern;

    #[test]
    fn appended_fields_keep_the_largest_layout_and_follow_calendar_order() {
        let mut calendar = linguini_cldr::compiled_calendar_formatting("en", "gregory").unwrap();
        calendar.skeletons = &[("yMd", "M/d/y"), ("yQ", "Q y"), ("Hm", "HH:mm")];
        for skeleton in ["yMdQw", "wQdMy"] {
            assert_eq!(
                pattern(&calendar, skeleton).as_deref(),
                Some("M/d/y ('quarter': Q) ('week': w)")
            );
        }
        assert_eq!(
            pattern(&calendar, "yMdQwHm").as_deref(),
            Some("M/d/y ('quarter': Q) ('week': w), HH:mm")
        );
        for invalid in ["yMdLQw", "yMdQqw", "yMdQwww", "yMdQwD", "yMdQwY"] {
            assert!(pattern(&calendar, invalid).is_none(), "{invalid}");
        }
        calendar.skeletons = &[("yMdQw", "'exact' y M d Q w"), ("yMd", "M/d/y")];
        assert_eq!(
            pattern(&calendar, "yMdQw").as_deref(),
            Some("'exact' y M d Q w")
        );
    }
}

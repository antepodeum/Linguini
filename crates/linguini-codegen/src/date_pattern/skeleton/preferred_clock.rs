//! Resolve LDML input-only clock skeletons before lowering date pattern fields.

use super::{fields, rewrite_fields};
use linguini_cldr::{
    compiled_hour_preferences, CalendarFormatData, HourCycle, HourFormat, HourPeriod,
};

pub(super) fn pattern(
    calendar: &CalendarFormatData,
    skeleton: &str,
    locale: &str,
) -> Option<String> {
    let input = fields(skeleton)?;
    let mut choices = input
        .iter()
        .filter(|&(&field, _)| matches!(field, 'j' | 'J' | 'C'));
    let (&symbol, &width) = choices.next()?;
    if choices.next().is_some()
        || input
            .keys()
            .any(|field| matches!(field, 'h' | 'K' | 'H' | 'k' | 'a' | 'b' | 'B'))
        || width > if symbol == 'J' { 2 } else { 6 }
    {
        return None;
    }

    let preference = compiled_hour_preferences(locale)?;
    let placeholder = symbol.to_string().repeat(width);
    let hour_width = if matches!(width, 2 | 4 | 6) { 2 } else { 1 };
    let period_width = match width {
        1 | 2 => 1,
        3 | 4 => 4,
        _ => 5,
    };
    let lookup = |cycle: HourCycle, period: Option<HourPeriod>| {
        let field = cycle.field();
        let get_pattern = |hour| {
            let mut slot = String::new();
            if let Some(period) = period {
                if period != HourPeriod::AmPm || period_width != 1 {
                    slot.extend(std::iter::repeat_n(period.field(), period_width));
                }
            }
            slot.extend(std::iter::repeat_n(hour, hour_width));
            let request = skeleton.replace(&placeholder, &slot);
            super::pattern(calendar, &request)
        };
        let default_field = if cycle.is_twelve_hour() { 'h' } else { 'H' };
        get_pattern(field).or_else(|| {
            (field != default_field)
                .then(|| get_pattern(default_field))
                .flatten()
        })
    };

    let (selected, cycle) = match symbol {
        // A 24-hour layout contains only clock fields. Its widths and separators also
        // serve the preferred clock when an application omits the day period.
        'J' => (lookup(HourCycle::H23, None)?, preference.preferred),
        'j' => {
            let cycle = preference.preferred;
            (
                lookup(cycle, cycle.is_twelve_hour().then_some(HourPeriod::AmPm))?,
                cycle,
            )
        }
        'C' => preference
            .allowed
            .iter()
            .find_map(|&HourFormat { cycle, period }| {
                let cycle = if cycle.is_twelve_hour() == preference.preferred.is_twelve_hour() {
                    preference.preferred
                } else {
                    cycle
                };
                Some((lookup(cycle, period)?, cycle))
            })?,
        _ => unreachable!("selected clock input field"),
    };
    let mut found = false;
    let pattern = rewrite_fields(&selected, |output, field, width| {
        let field = if matches!(field, 'h' | 'K' | 'H' | 'k') {
            found = true;
            cycle.field()
        } else {
            field
        };
        output.extend(std::iter::repeat_n(field, width));
        Some(())
    })?;
    found.then_some(pattern)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preferred_cycles_rewrite_hours_without_touching_literal_fields() {
        let mut calendar = linguini_cldr::compiled_calendar_formatting("en", "gregory").unwrap();
        calendar.skeletons = &[("Hm", "HH:mm 'h a'"), ("hm", "h:mm a 'H'")];
        for (locale, skeleton, expected) in [
            ("en", "jm", "h:mm a 'H'"),
            ("en", "Jm", "hh:mm 'h a'"),
            ("en-u-hc-h11", "jm", "K:mm a 'H'"),
            ("en-u-hc-h24", "jm", "kk:mm 'h a'"),
            ("en-u-hc-h24", "Cm", "h:mm a 'H'"),
        ] {
            assert_eq!(
                pattern(&calendar, skeleton, locale).as_deref(),
                Some(expected)
            );
        }
        for skeleton in ["hj", "JBm", "jCm", "JJJm", "jjjjjjjm"] {
            assert!(pattern(&calendar, skeleton, "en").is_none(), "{skeleton}");
        }
    }
}

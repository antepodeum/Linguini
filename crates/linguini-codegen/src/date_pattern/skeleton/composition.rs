//! Compose resolved date/time parts using the requested date's CLDR width class.

use linguini_cldr::CalendarFormatData;

pub(super) fn pattern(calendar: &CalendarFormatData, skeleton: &str) -> Option<String> {
    let fields = super::fields(skeleton)?;
    let mut date = String::new();
    let mut time = String::new();
    for symbol in skeleton.chars() {
        match symbol {
            'G' | 'y' | 'Y' | 'u' | 'U' | 'r' | 'Q' | 'q' | 'M' | 'L' | 'w' | 'W' | 'd' | 'D'
            | 'F' | 'g' | 'E' | 'e' | 'c' => date.push(symbol),
            'a' | 'b' | 'B' | 'h' | 'H' | 'K' | 'k' | 'j' | 'J' | 'C' | 'm' | 's' | 'S' | 'A'
            | 'z' | 'Z' | 'O' | 'v' | 'V' | 'X' | 'x' => time.push(symbol),
            _ => return None,
        }
    }
    if date.is_empty() || time.is_empty() {
        return None;
    }
    let date = super::component_pattern(calendar, &date).ok()?;
    let time = super::component_pattern(calendar, &time).ok()?;
    let month = fields.get(&'M').or_else(|| fields.get(&'L')).copied();
    let weekday = ['E', 'e', 'c']
        .iter()
        .any(|field| fields.contains_key(field));
    let composition = match (month, weekday) {
        (Some(4), true) => calendar.date_time_formats.full,
        (Some(4), false) => calendar.date_time_formats.long,
        (Some(3), _) => calendar.date_time_formats.medium,
        _ => calendar.date_time_formats.short,
    };
    Some(super::super::compose_date_time_pattern(
        composition,
        &date,
        &time,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn composed_skeletons_choose_date_width_and_preserve_exact_precedence() {
        let mut calendar = linguini_cldr::compiled_calendar_formatting("en", "gregory").unwrap();
        calendar.date_time_formats = linguini_cldr::FormatWidths {
            full: "{1} 'FULL' {0}",
            long: "{1} 'LONG' {0}",
            medium: "{1} 'MEDIUM' {0}",
            short: "{1} 'SHORT' {0}",
        };
        calendar.skeletons = &[
            ("yMd", "M/d/y"),
            ("yMMMd", "MMM d, y"),
            ("yMMMEd", "E, MMM d, y"),
            ("Hm", "HH:mm"),
            ("yMdHm", "'EXACT' y-M-d H:m"),
        ];
        assert_eq!(
            super::super::pattern(&calendar, "yMdHm").as_deref(),
            Some("'EXACT' y-M-d H:m")
        );
        assert_eq!(
            super::super::pattern(&calendar, "yyyyMMddHHmm").as_deref(),
            Some("'EXACT' yyyy-MM-dd H:m")
        );
        calendar.skeletons = &[
            ("yMd", "M/d/y"),
            ("yMMMd", "MMM d, y"),
            ("yMMMEd", "E, MMM d, y"),
            ("Hm", "HH:mm"),
        ];
        for (requested, expected) in [
            ("yyyyMMddHHmm", "MM/dd/yyyy 'SHORT' HH:mm"),
            ("yMMMMdHHmm", "MMMM d, y 'LONG' HH:mm"),
            ("yMMMMEEEEdHHmm", "EEEE, MMMM d, y 'FULL' HH:mm"),
            ("yMMMdHHmm", "MMM d, y 'MEDIUM' HH:mm"),
            ("yMMMMMdHHmm", "MMMMM d, y 'SHORT' HH:mm"),
        ] {
            assert_eq!(
                super::super::pattern(&calendar, requested).as_deref(),
                Some(expected),
                "{requested}"
            );
        }
        for invalid in ["yMdDHm", "yMdPV", "yyyyMMdd", "HHmm"] {
            assert!(pattern(&calendar, invalid).is_none(), "{invalid}");
        }
    }

    #[test]
    fn composition_keeps_inserted_markers_opaque_and_honors_time_first_order() {
        let mut calendar = linguini_cldr::compiled_calendar_formatting("en", "gregory").unwrap();
        calendar.date_time_formats.short = "{0} ' / ' {1}";
        calendar.skeletons = &[("y", "'date{0}' y"), ("H", "'time{1}' H")];
        assert_eq!(
            pattern(&calendar, "yH").as_deref(),
            Some("'time{1}' H ' / ' 'date{0}' y")
        );
    }

    #[test]
    fn splitting_does_not_bypass_a_conflicting_complete_match() {
        let mut calendar = linguini_cldr::compiled_calendar_formatting("en", "gregory").unwrap();
        calendar.skeletons = &[
            ("yMMMMdHm", "d MMMM y HH:mm"),
            ("yMMMddHm", "MMM dd, y HH:mm"),
            ("yMMMd", "MMM d, y"),
            ("Hm", "HH:mm"),
        ];
        assert!(pattern(&calendar, "yMMMMddHm").is_some());
        assert!(super::super::pattern(&calendar, "yMMMMddHm").is_none());
    }
}

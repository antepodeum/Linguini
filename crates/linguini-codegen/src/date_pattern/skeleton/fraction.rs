//! Add requested fractional seconds to a matched seconds pattern during compilation.

use linguini_cldr::{compiled_number_formatting, CalendarFormatData};

use super::MatchFailure;

pub(super) fn pattern(
    calendar: &CalendarFormatData,
    skeleton: &str,
) -> Result<String, MatchFailure> {
    let fields = super::fields(skeleton).ok_or(MatchFailure::Missing)?;
    let &width = fields.get(&'S').ok_or(MatchFailure::Missing)?;
    if !fields.contains_key(&'s') {
        // Minutes and fractions together imply seconds. Match again with
        // seconds present so a pinned fractional layout still takes priority.
        let minute = skeleton.rfind('m').ok_or(MatchFailure::Missing)?;
        let mut clock = skeleton.to_owned();
        clock.insert(minute + 1, 's');
        return super::component_pattern(calendar, &clock);
    }
    let base: String = skeleton.chars().filter(|&field| field != 'S').collect();
    let pattern = super::component_pattern(calendar, &base)?;
    let decimal = compiled_number_formatting(calendar.locale)
        .ok_or(MatchFailure::Missing)?
        .decimal_symbol;
    append(&pattern, width, decimal).ok_or(MatchFailure::Missing)
}

fn append(pattern: &str, width: usize, decimal: &str) -> Option<String> {
    let decimal = decimal.replace('\'', "''");
    let decimal = if decimal.chars().any(|symbol| symbol.is_ascii_alphabetic()) {
        format!("'{decimal}'")
    } else {
        decimal
    };
    let mut inserted = false;
    let output = super::rewrite_fields(pattern, |output, symbol, field_width| {
        // A pinned override already containing fractions needs a complete match.
        if symbol == 'S' {
            return None;
        }
        output.extend(std::iter::repeat_n(symbol, field_width));
        if symbol == 's' {
            output.push_str(&decimal);
            output.extend(std::iter::repeat_n('S', width));
            inserted = true;
        }
        Some(())
    })?;
    inserted.then_some(output)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::DateFieldKind as Field;
    use crate::{compile_date_pattern, DatePatternPart};

    #[test]
    fn fractions_keep_seconds_width_quotes_and_locale_decimal_literals() {
        for (locale, requested, expected) in [
            ("en", "HHmmssSSS", "H:mm:ss.SSS"),
            ("en", "HHmmSSS", "H:mm:ss.SSS"),
            ("ru", "HmsS", "H:mm:ss,S"),
            ("ar-EG", "HmsSSSSS", "H:mm:ss٫SSSSS"),
        ] {
            let mut calendar =
                linguini_cldr::compiled_calendar_formatting(locale, "gregory").unwrap();
            calendar.skeletons = &[("Hms", "H:mm:ss")];
            assert_eq!(
                super::super::pattern(&calendar, requested).as_deref(),
                Some(expected)
            );
        }
        for decimal in [".", ",", "٫", "a'b", "'", "''", "'a'"] {
            let adjusted = append("'s S' ss' end'", 3, decimal).unwrap();
            assert_eq!(
                compile_date_pattern("en", &adjusted).unwrap(),
                vec![
                    DatePatternPart::Literal("s S ".into()),
                    DatePatternPart::Field {
                        kind: Field::Second,
                        width: 2
                    },
                    DatePatternPart::Literal(decimal.into()),
                    DatePatternPart::Field {
                        kind: Field::FractionalSecond,
                        width: 3
                    },
                    DatePatternPart::Literal(" end".into()),
                ],
                "{decimal}/{adjusted}"
            );
        }
        for invalid in ["'s'", "ss'", "ss.SSS"] {
            assert!(append(invalid, 3, ".").is_none());
        }
    }

    #[test]
    fn fractions_preserve_complete_precedence_and_do_not_hide_ambiguous_matches() {
        let mut calendar = linguini_cldr::compiled_calendar_formatting("en", "gregory").unwrap();
        calendar.skeletons = &[("Hms", "HH:mm:ss"), ("HmsSSS", "'exact' HH:mm:ss.SSS")];
        for requested in ["HmsSSS", "HmSSS"] {
            assert_eq!(
                super::super::pattern(&calendar, requested).as_deref(),
                Some("'exact' HH:mm:ss.SSS")
            );
        }
        calendar.skeletons = &[("Hms", "H:mm:ss"), ("HHmms", "HH mm ss")];
        assert!(super::super::pattern(&calendar, "HHmsSSS").is_none());
        assert!(super::super::pattern(&calendar, "HHmSSS").is_none());
        assert_eq!(
            super::super::pattern(&calendar, "HmSSS").as_deref(),
            Some("H:mm:ss.SSS")
        );
        assert_eq!(
            super::super::pattern(&calendar, "SSS").as_deref(),
            Some("SSS")
        );
        for invalid in ["HSSS", "SSSvv", "HmsPS", "HmsSSsS"] {
            assert!(
                super::super::pattern(&calendar, invalid).is_none(),
                "{invalid}"
            );
        }
    }
}

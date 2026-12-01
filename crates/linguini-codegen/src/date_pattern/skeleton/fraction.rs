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
        return Err(MatchFailure::Missing);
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
    let mut output = String::with_capacity(pattern.len() + decimal.len() + width);
    let mut chars = pattern.chars().peekable();
    let mut quoted = false;
    let mut inserted = false;
    while let Some(symbol) = chars.next() {
        output.push(symbol);
        if symbol == '\'' {
            if chars.peek() == Some(&'\'') {
                output.push(chars.next().expect("peeked apostrophe"));
            } else {
                quoted = !quoted;
            }
        } else if !quoted && symbol == 'S' {
            // A pinned override already containing fractions needs a complete match.
            return None;
        } else if !quoted && symbol == 's' {
            while chars.peek() == Some(&'s') {
                output.push(chars.next().expect("peeked seconds field"));
            }
            output.push_str(&decimal);
            output.extend(std::iter::repeat_n('S', width));
            inserted = true;
        }
    }
    (inserted && !quoted).then_some(output)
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
        assert_eq!(
            super::super::pattern(&calendar, "HmsSSS").as_deref(),
            Some("'exact' HH:mm:ss.SSS")
        );
        calendar.skeletons = &[("Hms", "H:mm:ss"), ("HHmms", "HH mm ss")];
        assert!(super::super::pattern(&calendar, "HHmsSSS").is_none());
        for invalid in ["HmSSS", "SSS", "HmsPS", "HmsSSsS"] {
            assert!(
                super::super::pattern(&calendar, invalid).is_none(),
                "{invalid}"
            );
        }
    }
}

//! LDML skeleton width matching and date/time composition, resolved entirely at build time.
//!
//! Other field lengths keep their locale overrides when their skeleton lengths already
//! match. See UTS #35 48.2, Dates, Matching Skeletons:
//! https://www.unicode.org/reports/tr35/48/tr35-dates.html#Matching_Skeletons

use linguini_cldr::CalendarFormatData;
use std::collections::BTreeMap;

mod composition;
mod fraction;

type Fields = BTreeMap<char, usize>;

pub(super) fn pattern(calendar: &CalendarFormatData, skeleton: &str) -> Option<String> {
    match component_pattern(calendar, skeleton) {
        Ok(pattern) => Some(pattern),
        Err(MatchFailure::Missing) => composition::pattern(calendar, skeleton),
        Err(MatchFailure::Ambiguous) => None,
    }
}

enum MatchFailure {
    Missing,
    Ambiguous,
}

fn component_pattern(
    calendar: &CalendarFormatData,
    skeleton: &str,
) -> Result<String, MatchFailure> {
    if let Some((_, pattern)) = calendar
        .skeletons
        .iter()
        .find(|(name, _)| *name == skeleton)
    {
        return Ok((*pattern).to_owned());
    }
    // These standalone fields need no locale-dependent layout.
    if matches!(skeleton, "F" | "D" | "DD" | "DDD") || super::zone::is_iso_skeleton(skeleton) {
        return Ok(skeleton.to_owned());
    }
    match width_pattern(calendar, skeleton) {
        Err(MatchFailure::Missing) => fraction::pattern(calendar, skeleton),
        other => other,
    }
}

fn width_pattern(calendar: &CalendarFormatData, skeleton: &str) -> Result<String, MatchFailure> {
    let requested = fields(skeleton).ok_or(MatchFailure::Missing)?;
    let mut best: Option<(usize, String)> = None;
    let mut ambiguous = false;
    for &(candidate, pattern) in calendar.skeletons {
        let Some(candidate) = fields(candidate) else {
            continue;
        };
        let Some(distance) = distance(&requested, &candidate) else {
            continue;
        };
        if best.as_ref().is_some_and(|(cost, _)| distance > *cost) {
            continue;
        }
        let Some(adjusted) = adjust(pattern, &requested, &candidate) else {
            continue;
        };
        match &best {
            Some((cost, previous)) if *cost == distance => ambiguous |= previous != &adjusted,
            _ => {
                best = Some((distance, adjusted));
                ambiguous = false;
            }
        }
    }
    if ambiguous {
        Err(MatchFailure::Ambiguous)
    } else {
        best.map(|(_, pattern)| pattern)
            .ok_or(MatchFailure::Missing)
    }
}

fn fields(skeleton: &str) -> Option<Fields> {
    let mut result = Fields::new();
    let mut chars = skeleton.chars().peekable();
    while let Some(symbol) = chars.next() {
        if !symbol.is_ascii_alphabetic() || result.contains_key(&symbol) {
            return None;
        }
        let mut width = 1;
        while chars.peek() == Some(&symbol) {
            chars.next();
            width += 1;
        }
        result.insert(symbol, width);
    }
    (!result.is_empty()).then_some(result)
}

#[derive(PartialEq, Eq)]
enum WidthClass {
    Numeric,
    Text,
    Fixed(usize),
}

fn width_class(symbol: char, width: usize) -> WidthClass {
    match symbol {
        'y' | 'Y' | 'S' => WidthClass::Numeric,
        'D' if width <= 3 => WidthClass::Numeric,
        'd' | 'H' | 'h' | 'K' | 'k' | 'm' | 's' | 'e' | 'c' if width <= 2 => WidthClass::Numeric,
        'M' | 'L' | 'Q' | 'q' if width <= 2 => WidthClass::Numeric,
        'M' | 'L' | 'Q' | 'q' | 'G' | 'a' | 'b' | 'B' if width <= 5 => WidthClass::Text,
        'E' if width <= 6 => WidthClass::Text,
        'e' | 'c' if (3..=6).contains(&width) => WidthClass::Text,
        _ => WidthClass::Fixed(width),
    }
}

fn distance(requested: &Fields, candidate: &Fields) -> Option<usize> {
    if requested.len() != candidate.len() {
        return None;
    }
    requested
        .iter()
        .try_fold(0usize, |distance, (&symbol, &width)| {
            let key = if matches!(symbol, 'e' | 'c') && width <= 2 {
                source_field(symbol, candidate)?
            } else {
                symbol
            };
            let &other = candidate.get(&key)?;
            let numeric_weekday = matches!(symbol, 'e' | 'c') && width <= 2;
            (numeric_weekday || width_class(symbol, width) == width_class(key, other))
                .then_some(distance.saturating_add(width.abs_diff(other)))
        })
}

fn source_field(symbol: char, fields: &Fields) -> Option<char> {
    if fields.contains_key(&symbol) {
        return Some(symbol);
    }
    let aliases: &[char] = match symbol {
        'y' | 'Y' => &['y', 'Y'],
        'M' | 'L' => &['M', 'L'],
        'Q' | 'q' => &['Q', 'q'],
        'E' | 'e' | 'c' => &['E', 'e', 'c'],
        _ => return None,
    };
    let mut found = aliases
        .iter()
        .copied()
        .filter(|key| fields.contains_key(key));
    let first = found.next()?;
    found.next().is_none().then_some(first)
}

/// Preserve the pinned pattern's quoting, literal bytes, field order, and field kinds.
/// Matching skeleton widths and locale clock widths retain their pattern overrides.
fn adjust(pattern: &str, requested: &Fields, candidate: &Fields) -> Option<String> {
    let mut output = String::with_capacity(pattern.len());
    let mut chars = pattern.chars().peekable();
    let mut quoted = false;
    while let Some(mut symbol) = chars.next() {
        if symbol == '\'' {
            output.push(symbol);
            if chars.peek() == Some(&'\'') {
                output.push(chars.next().expect("peeked apostrophe"));
            } else {
                quoted = !quoted;
            }
        } else if !quoted && symbol.is_ascii_alphabetic() {
            let mut width = 1;
            while chars.peek() == Some(&symbol) {
                chars.next();
                width += 1;
            }
            if !matches!(symbol, 'H' | 'h' | 'K' | 'k' | 'm' | 's') {
                if let Some(key) = source_field(symbol, candidate) {
                    let original = candidate[&key];
                    let requested_key = source_field(key, requested)?;
                    let desired = requested[&requested_key];
                    if matches!(requested_key, 'e' | 'c') && desired <= 2 {
                        width = desired;
                        if symbol == 'E' {
                            symbol = 'e';
                        }
                    } else if desired != original
                        && width_class(symbol, width) == width_class(key, original)
                    {
                        width = desired;
                    }
                }
            }
            output.extend(std::iter::repeat_n(symbol, width));
        } else {
            output.push(symbol);
        }
    }
    (!quoted).then_some(output)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::DateFieldKind as Field;
    use crate::{compile_date_pattern, date_request_pattern, DatePatternPart, FormatterRequest};

    #[test]
    fn adjustment_preserves_overrides_classes_clock_widths_and_quoted_fields() {
        for (source, requested, pattern, expected) in [
            ("yMMMd", "yyyyMMMMdd", "d MMM y", "dd MMMM yyyy"),
            ("yMMM", "yMMMM", "y年M月", "y年M月"),
            ("yM", "yMM", "y年MMM月", "y年MMM月"),
            ("yMd", "yyyyMd", "dd/MM/y", "dd/MM/yyyy"),
            ("Hm", "HHmm", "H:m", "H:m"),
            ("yMMM", "yyyyMMMM", "LLL Y", "LLLL YYYY"),
            ("yQQQ", "yQQQQQ", "qqq y", "qqqqq y"),
            ("yMMMEd", "yMMMMEEEEd", "EEE, d MMM y", "EEEE, d MMMM y"),
            ("E", "e", "ccc", "c"),
            ("E", "ee", "ccc", "cc"),
            ("E", "ee", "EEE", "ee"),
            ("E", "cc", "EEE", "ee"),
            ("yMEd", "yMMddee", "EEE, d/M/y", "ee, dd/MM/y"),
            (
                "yMd",
                "yyyyMMdd",
                "'d/M/y' d/M/y ''",
                "'d/M/y' dd/MM/yyyy ''",
            ),
        ] {
            assert_eq!(
                adjust(
                    pattern,
                    &fields(requested).unwrap(),
                    &fields(source).unwrap()
                )
                .as_deref(),
                Some(expected),
                "{source}/{requested}"
            );
        }
        for invalid in ["", "yMdy", "yM-d", "yМd"] {
            assert!(fields(invalid).is_none());
        }
        assert!(distance(&fields("yMd").unwrap(), &fields("yMMMd").unwrap()).is_none());
        assert!(distance(&fields("yMdH").unwrap(), &fields("yMd").unwrap()).is_none());
    }

    #[test]
    fn matching_prefers_nearest_widths_and_rejects_conflicting_ties() {
        let mut calendar = linguini_cldr::compiled_calendar_formatting("en", "gregory").unwrap();
        calendar.skeletons = &[("yMMMd", "MMM d, y"), ("yMMMMd", "d MMMM y")];
        assert_eq!(pattern(&calendar, "yMMMMMd").as_deref(), Some("d MMMMM y"));
        calendar.skeletons = &[("yMMMMd", "d MMMM y"), ("yMMMdd", "MMM dd, y")];
        assert!(pattern(&calendar, "yMMMMdd").is_none());
        calendar.skeletons = &[("yMMMMd", "d MMMM y"), ("yMMMdd", "dd MMM y")];
        assert_eq!(pattern(&calendar, "yMMMMdd").as_deref(), Some("dd MMMM y"));
        assert_eq!(pattern(&calendar, "dMMMMMy").as_deref(), Some("d MMMMM y"));
    }

    #[test]
    fn pinned_year_width_variants_keep_every_other_field_literal_and_locale_override() {
        let mut locales = std::collections::BTreeSet::new();
        let mut checked = 0;
        for locale in linguini_cldr::locale_resolution_candidates() {
            let Some(dates) = linguini_cldr::compiled_date_formatting(locale) else {
                continue;
            };
            if !locales.insert(dates.locale) {
                continue;
            }
            let calendar =
                linguini_cldr::compiled_calendar_formatting(dates.locale, "gregory").unwrap();
            for &(skeleton, original) in calendar.skeletons {
                if !skeleton.bytes().all(|byte| byte.is_ascii_alphabetic())
                    || !skeleton.contains('y')
                {
                    continue;
                }
                let parts = compile_date_pattern(dates.locale, original).unwrap();
                for width in [2, 4, 6] {
                    let skeleton = skeleton.replace('y', &"y".repeat(width));
                    let request = FormatterRequest::new(&linguini_ir::IrFormatter::new(
                        linguini_ir::IrFormatterKind::Date,
                        vec![linguini_ir::IrFormatterArgument {
                            name: "skeleton".into(),
                            value: skeleton.clone(),
                        }],
                    ));
                    let adjusted = date_request_pattern(&dates, &request)
                        .unwrap_or_else(|error| panic!("{}/{skeleton}: {error}", dates.locale));
                    let expected = parts
                        .iter()
                        .cloned()
                        .map(|part| match part {
                            DatePatternPart::Field {
                                kind: Field::Year, ..
                            } => DatePatternPart::Field {
                                kind: Field::Year,
                                width,
                            },
                            DatePatternPart::Field {
                                kind: Field::WeekYear,
                                ..
                            } => DatePatternPart::Field {
                                kind: Field::WeekYear,
                                width,
                            },
                            part => part,
                        })
                        .collect::<Vec<_>>();
                    assert_eq!(
                        compile_date_pattern(dates.locale, &adjusted).unwrap(),
                        expected,
                        "{}/{skeleton}",
                        dates.locale
                    );
                    checked += 1;
                }
            }
        }
        assert_eq!(locales.len(), 765);
        assert!(
            checked > 15_000,
            "insufficient pinned width coverage: {checked}"
        );
    }

    #[test]
    fn adjustment_preserves_quoted_years_apostrophes_and_other_width_overrides() {
        for (pattern, expected) in [
            ("dd/MM/y", "dd/MM/yyyy"),
            ("E, d MMM y\u{202f}'г'.", "E, d MMM yyyy\u{202f}'г'."),
            ("LLL Y", "LLL YYYY"),
            ("'year''s y' yy", "'year''s y' yyyy"),
            ("''y''", "''yyyy''"),
        ] {
            assert_eq!(
                adjust(
                    pattern,
                    &BTreeMap::from([('y', 4)]),
                    &BTreeMap::from([('y', 1)])
                )
                .as_deref(),
                Some(expected)
            );
        }
        assert_eq!(
            adjust("'y'", &BTreeMap::new(), &BTreeMap::new()).as_deref(),
            Some("'y'")
        );
        assert!(adjust(
            "y 'open",
            &BTreeMap::from([('y', 2)]),
            &BTreeMap::from([('y', 1)])
        )
        .is_none());
    }
}

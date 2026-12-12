//! LDML skeleton width matching and date/time composition, resolved entirely at build time.
//!
//! Other field lengths keep their locale overrides when their skeleton lengths already
//! match. See UTS #35 48.2, Dates, Matching Skeletons:
//! https://www.unicode.org/reports/tr35/48/tr35-dates.html#Matching_Skeletons

use linguini_cldr::CalendarFormatData;
use std::collections::{BTreeMap, BTreeSet};

mod append_field;
mod composition;
mod day_period;
mod fraction;
mod preferred_clock;
mod zoned_clock;

type Fields = BTreeMap<char, usize>;

pub(super) fn pattern_for_locale(
    calendar: &CalendarFormatData,
    skeleton: &str,
    locale: &str,
) -> Option<String> {
    if skeleton.contains(['j', 'J', 'C']) {
        return preferred_clock::pattern(calendar, skeleton, locale);
    }
    pattern(calendar, skeleton)
}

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

#[derive(Default)]
struct Candidates<Cost> {
    best: Option<(Cost, String)>,
    ambiguous: bool,
}

impl<Cost: Ord> Candidates<Cost> {
    fn consider(&mut self, cost: Cost, adjust: impl FnOnce() -> Option<String>) {
        if self
            .best
            .as_ref()
            .is_some_and(|(previous, _)| cost > *previous)
        {
            return;
        }
        let Some(pattern) = adjust() else {
            return;
        };
        match &self.best {
            Some((previous, existing)) if *previous == cost => {
                self.ambiguous |= *existing != pattern
            }
            _ => {
                self.best = Some((cost, pattern));
                self.ambiguous = false;
            }
        }
    }

    fn finish(self) -> Result<String, MatchFailure> {
        if self.ambiguous {
            Err(MatchFailure::Ambiguous)
        } else {
            self.best
                .map(|(_, pattern)| pattern)
                .ok_or(MatchFailure::Missing)
        }
    }
}

fn component_pattern(
    calendar: &CalendarFormatData,
    skeleton: &str,
) -> Result<String, MatchFailure> {
    match direct_component_pattern(calendar, skeleton) {
        Err(MatchFailure::Missing) => append_field::pattern(calendar, skeleton),
        result => result,
    }
}

fn direct_component_pattern(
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
    // A lone minute or second uses the unpadded field even for a two-letter request.
    if matches!(skeleton, "mm" | "ss") {
        return direct_component_pattern(calendar, &skeleton[..1]);
    }
    // These standalone fields need no locale-dependent layout.
    if linguini_core::formatting::DateSkeleton::is_standalone(skeleton) {
        return Ok(skeleton.to_owned());
    }
    let matchers: [fn(&CalendarFormatData, &str) -> _; 4] = [
        width_pattern,
        fraction::pattern,
        zoned_clock::pattern,
        day_period::pattern,
    ];
    for matcher in matchers {
        let result = matcher(calendar, skeleton);
        if !matches!(result, Err(MatchFailure::Missing)) {
            return result;
        }
    }
    Err(MatchFailure::Missing)
}

fn width_pattern(calendar: &CalendarFormatData, skeleton: &str) -> Result<String, MatchFailure> {
    let requested = fields(skeleton).ok_or(MatchFailure::Missing)?;
    let mut candidates = Candidates::default();
    for &(candidate, pattern) in calendar.skeletons {
        let Some(candidate) = fields(candidate) else {
            continue;
        };
        let Some(distance) = distance(&requested, &candidate) else {
            continue;
        };
        candidates.consider(distance, || adjust(pattern, &requested, &candidate));
    }
    candidates.finish()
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
        'y' | 'Y' | 'g' | 'S' => WidthClass::Numeric,
        'D' if width <= 3 => WidthClass::Numeric,
        'd' | 'H' | 'h' | 'K' | 'k' | 'm' | 's' | 'e' | 'c' if width <= 2 => WidthClass::Numeric,
        'M' | 'L' | 'Q' | 'q' if width <= 2 => WidthClass::Numeric,
        'M' | 'L' | 'Q' | 'q' | 'G' | 'a' | 'b' | 'B' if width <= 5 => WidthClass::Text,
        'E' if width <= 6 => WidthClass::Text,
        'e' | 'c' if (3..=6).contains(&width) => WidthClass::Text,
        _ => WidthClass::Fixed(width),
    }
}

// Compare representation first. Even a very long requested year cannot make
// a textual month beat a numeric one when the request specifies a number.
#[derive(Default, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Distance {
    class_changes: usize,
    width_cost: usize,
}

// Compare different quarter contexts using ICU DateTimePatternGenerator's
// subtypes. Standalone text is closer to a wide formatting pattern than an
// abbreviated one. Within a context we retain the pinned nearest-width policy.
// https://github.com/unicode-org/icu/blob/release-78.3/icu4c/source/i18n/dtptngen.cpp#L147
fn quarter_subtype(symbol: char, width: usize) -> Option<i32> {
    const NUMERIC: i32 = 0x100;
    const TEXT: i32 = -0x100;
    let context = if symbol == 'q' { 16 } else { 0 };
    Some(match width {
        1 | 2 => NUMERIC + context + width as i32,
        3 => TEXT - context - 3,
        4 => TEXT - context - 4,
        5 => TEXT - context - 1,
        _ => return None,
    })
}

fn distance(requested: &Fields, candidate: &Fields) -> Option<Distance> {
    if requested.len() != candidate.len() {
        return None;
    }
    let mut matched = BTreeSet::new();
    let mut distance = Distance::default();
    for (&symbol, &width) in requested {
        // A week year and a Julian day can borrow ordinary calendar positions.
        // Never substitute their arithmetic into an ordinary date request.
        let key = if matches!(symbol, 'y' | 'd') {
            symbol
        } else {
            source_field(symbol, candidate)?
        };
        let &other = candidate.get(&key)?;
        if !matched.insert(key) {
            return None;
        }
        let numeric_weekday = matches!(symbol, 'e' | 'c') && width <= 2;
        let classes = (width_class(symbol, width), width_class(key, other));
        match classes {
            (left, right) if left == right || numeric_weekday => {}
            (WidthClass::Numeric, WidthClass::Text) | (WidthClass::Text, WidthClass::Numeric)
                if matches!(symbol, 'M' | 'L' | 'Q' | 'q') =>
            {
                distance.class_changes += 1
            }
            _ => return None,
        }
        distance.width_cost += if symbol == key || numeric_weekday {
            width.abs_diff(other)
        } else if matches!(symbol, 'Q' | 'q') {
            quarter_subtype(symbol, width)?.abs_diff(quarter_subtype(key, other)?) as usize
        } else {
            // Same-symbol matches take priority over a contextual alias.
            8 + usize::from(width != other) + width.abs_diff(other)
        };
    }
    Some(distance)
}

fn source_field(symbol: char, fields: &Fields) -> Option<char> {
    if fields.contains_key(&symbol) {
        return Some(symbol);
    }
    let aliases: &[char] = match symbol {
        'y' | 'Y' => &['y', 'Y'],
        'd' | 'g' => &['d', 'g'],
        'M' | 'L' => &['M', 'L'],
        'Q' | 'q' => &['Q', 'q'],
        'E' | 'e' | 'c' => &['E', 'e', 'c'],
        'h' | 'K' => &['h', 'K'],
        'H' | 'k' => &['H', 'k'],
        _ => return None,
    };
    let mut found = aliases
        .iter()
        .copied()
        .filter(|key| fields.contains_key(key));
    let first = found.next()?;
    found.next().is_none().then_some(first)
}

/// Preserve the pinned pattern's quoting, literal bytes, field order and numeric/text layout.
/// Matching skeleton widths and locale clock widths retain their pattern overrides.
fn adjust(pattern: &str, requested: &Fields, candidate: &Fields) -> Option<String> {
    rewrite_fields(pattern, |output, mut symbol, mut width| {
        if !matches!(symbol, 'H' | 'h' | 'K' | 'k' | 'm' | 's') {
            if let Some(key) = source_field(symbol, candidate) {
                let original = candidate[&key];
                let requested_key = source_field(key, requested)?;
                let desired = requested[&requested_key];
                if requested_key == 'Y' {
                    // A week year can borrow the calendar year layout, never its arithmetic.
                    symbol = 'Y';
                    width = desired;
                } else if matches!(requested_key, 'e' | 'c') && desired <= 2 {
                    width = desired;
                    if symbol == 'E' {
                        symbol = 'e';
                    }
                } else if desired != original
                    && width_class(symbol, width) == width_class(requested_key, desired)
                {
                    // E and EE abbreviate a name. The same widths on e/c mean a number.
                    width = if requested_key == 'E' && matches!(symbol, 'e' | 'c') {
                        desired.max(3)
                    } else {
                        desired
                    };
                }
                if matches!(requested_key, 'Q' | 'q' | 'g') && requested_key != key {
                    symbol = requested_key;
                }
            }
        }
        output.extend(std::iter::repeat_n(symbol, width));
        Some(())
    })
}

/// Rewrite field runs, preserving quoted literals and doubled apostrophes byte for byte.
fn rewrite_fields(
    pattern: &str,
    mut field: impl FnMut(&mut String, char, usize) -> Option<()>,
) -> Option<String> {
    let mut output = String::with_capacity(pattern.len());
    let mut copied = 0;
    visit_fields(pattern, |offset, symbol, width| {
        output.push_str(&pattern[copied..offset]);
        field(&mut output, symbol, width)?;
        copied = offset + width;
        Some(())
    })?;
    output.push_str(&pattern[copied..]);
    Some(output)
}

fn visit_fields(
    pattern: &str,
    mut visit: impl FnMut(usize, char, usize) -> Option<()>,
) -> Option<()> {
    let mut quoted = false;
    let mut chars = pattern.char_indices().peekable();
    while let Some((offset, symbol)) = chars.next() {
        if symbol == '\'' {
            // Adjacent apostrophes toggle twice, so escaped quotes preserve the field context.
            quoted = !quoted;
        } else if !quoted && symbol.is_ascii_alphabetic() {
            let mut width = 1;
            while chars.peek().is_some_and(|(_, next)| *next == symbol) {
                chars.next();
                width += 1;
            }
            visit(offset, symbol, width)?;
        }
    }
    (!quoted).then_some(())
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
            ("yMd", "yMg", "dd/MM/y 'd'", "gg/MM/y 'd'"),
            ("yMd", "YMMgggggggg", "y/M/d", "Y/MM/gggggggg"),
            ("Hm", "HHmm", "H:m", "H:m"),
            ("yMMM", "yyyyMMMM", "LLL Y", "LLLL YYYY"),
            ("yQQQ", "yQQQQQ", "qqq y", "qqqqq y"),
            ("yMMMEd", "yMMMMEEEEd", "EEE, d MMM y", "EEEE, d MMMM y"),
            ("E", "e", "ccc", "c"),
            ("E", "ee", "ccc", "cc"),
            ("E", "ee", "EEE", "ee"),
            ("E", "cc", "EEE", "ee"),
            ("E", "EE", "ccc", "ccc"),
            ("E", "eeee", "ccc", "cccc"),
            ("E", "cccc", "EEE", "EEEE"),
            ("yMEd", "yMdeeee", "ccc, dd.MM.y", "cccc, dd.MM.y"),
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
        assert_eq!(
            distance(&fields("yMd").unwrap(), &fields("yMMMd").unwrap())
                .unwrap()
                .class_changes,
            1
        );
        assert!(distance(&fields("yMdH").unwrap(), &fields("yMd").unwrap()).is_none());
        assert!(distance(&fields("yMd").unwrap(), &fields("yMg").unwrap()).is_none());
        assert!(distance(&fields("cccc").unwrap(), &fields("ee").unwrap()).is_none());
        assert!(distance(&fields("eeeeeee").unwrap(), &fields("E").unwrap()).is_none());
    }

    #[test]
    fn closest_layout_preserves_numeric_and_text_fields_and_prefers_same_class() {
        let mut calendar = linguini_cldr::compiled_calendar_formatting("en", "gregory").unwrap();
        calendar.skeletons = &[("yQQQ", "QQQ y"), ("yQQQQ", "y QQQQ"), ("yMMMd", "d MMM y")];
        assert_eq!(pattern(&calendar, "yQ").as_deref(), Some("QQQ y"));
        assert_eq!(pattern(&calendar, "yyyyqq").as_deref(), Some("qqq yyyy"));
        assert_eq!(pattern(&calendar, "yQQQQQ").as_deref(), Some("y QQQQQ"));
        assert_eq!(pattern(&calendar, "yqqq").as_deref(), Some("y qqq"));
        assert_eq!(pattern(&calendar, "yMMd").as_deref(), Some("d MMM y"));
        assert!(pattern(&calendar, "yQQQQQQ").is_none());
        calendar.skeletons = &[("yQQQ", "y年第Q季度"), ("yMd", "M/d/y")];
        assert_eq!(pattern(&calendar, "yQQ").as_deref(), Some("y年第QQ季度"));
        assert_eq!(pattern(&calendar, "yMMMMd").as_deref(), Some("M/d/y"));
        calendar.skeletons = &[("yQQQ", "QQQ y"), ("yq", "y/q")];
        assert_eq!(pattern(&calendar, "yQQ").as_deref(), Some("y/QQ"));
    }

    #[test]
    fn matching_prefers_nearest_widths_and_rejects_conflicting_ties() {
        let mut calendar = linguini_cldr::compiled_calendar_formatting("en", "gregory").unwrap();
        assert!(pattern(&calendar, "yMdg").is_none());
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
                for year in ["yy", "yyyy", "yyyyyy", "Y", "YY", "YYYY"] {
                    let width = year.len();
                    let skeleton = skeleton.replace('y', year);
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
                                kind: if year.starts_with('Y') {
                                    Field::WeekYear
                                } else {
                                    Field::Year
                                },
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
            checked > 30_000,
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

//! The year-width subset of LDML skeleton adjustment, resolved entirely at build time.
//!
//! Other field lengths keep their locale overrides when their skeleton lengths already
//! match. See UTS #35 48.2, Dates, Matching Skeletons:
//! https://www.unicode.org/reports/tr35/48/tr35-dates.html#Matching_Skeletons

use linguini_cldr::CalendarFormatData;

pub(super) fn pattern(calendar: &CalendarFormatData, skeleton: &str) -> Option<String> {
    if !skeleton.bytes().all(|byte| byte.is_ascii_alphabetic()) {
        return None;
    }
    let start = skeleton.find('y')?;
    let width = skeleton[start..]
        .bytes()
        .take_while(|byte| *byte == b'y')
        .count();
    let end = start + width;
    if width <= 1 || skeleton[end..].contains('y') {
        return None;
    }
    let base = format!("{}y{}", &skeleton[..start], &skeleton[end..]);
    let (_, pattern) = calendar.skeletons.iter().find(|(name, _)| *name == base)?;
    adjust_year_width(pattern, width)
}

/// Preserve the pinned pattern's quoting, literal bytes, field order, and field kinds.
/// A locale may use week year `Y` for a `y` skeleton; retain that semantic choice.
fn adjust_year_width(pattern: &str, width: usize) -> Option<String> {
    let mut output = String::with_capacity(pattern.len());
    let mut chars = pattern.chars().peekable();
    let mut quoted = false;
    let mut changed = false;
    while let Some(symbol) = chars.next() {
        if symbol == '\'' {
            output.push(symbol);
            if chars.peek() == Some(&'\'') {
                output.push(chars.next().expect("peeked apostrophe"));
            } else {
                quoted = !quoted;
            }
        } else if !quoted && matches!(symbol, 'y' | 'Y') {
            while chars.peek() == Some(&symbol) {
                chars.next();
            }
            output.extend(std::iter::repeat_n(symbol, width));
            changed = true;
        } else {
            output.push(symbol);
        }
    }
    (changed && !quoted).then_some(output)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{compile_date_pattern, date_request_pattern, DatePatternPart, FormatterRequest};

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
                    let request = FormatterRequest::new(&linguini_ir::IrFormatter {
                        kind: linguini_ir::IrFormatterKind::Date,
                        arguments: vec![linguini_ir::IrFormatterArgument {
                            name: "skeleton".into(),
                            value: skeleton.clone(),
                        }],
                    });
                    let adjusted = date_request_pattern(&dates, &request)
                        .unwrap_or_else(|error| panic!("{}/{skeleton}: {error}", dates.locale));
                    let expected = parts
                        .iter()
                        .cloned()
                        .map(|part| match part {
                            DatePatternPart::Field { symbol: 'y', .. } => {
                                DatePatternPart::Field { symbol: 'y', width }
                            }
                            DatePatternPart::Field { symbol: 'Y', .. } => {
                                DatePatternPart::Field { symbol: 'Y', width }
                            }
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
        assert_eq!(locales.len(), 508);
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
            assert_eq!(adjust_year_width(pattern, 4).as_deref(), Some(expected));
        }
        assert!(adjust_year_width("'y'", 2).is_none());
        assert!(adjust_year_width("y 'open", 2).is_none());
    }
}

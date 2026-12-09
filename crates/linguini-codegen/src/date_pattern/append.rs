//! Compose selected calendar append patterns and field labels.

use linguini_cldr::{CalendarFormatData, DateAppendField};

pub(crate) fn week_pattern(calendar: &CalendarFormatData, skeleton: &str) -> Option<String> {
    let (field, base, extra) = match skeleton {
        "yw" => (
            DateAppendField::Week,
            super::skeleton::pattern(calendar, "y")?,
            "w".to_owned(),
        ),
        "MMMMW" => (
            DateAppendField::Month,
            "W".to_owned(),
            super::skeleton::pattern(calendar, "MMMM")?,
        ),
        _ => return None,
    };
    compose(calendar, field, &base, &extra)
}

pub(super) fn compose(
    calendar: &CalendarFormatData,
    field: DateAppendField,
    base: &str,
    extra: &str,
) -> Option<String> {
    let item = calendar.append_item(field)?;
    // Field display names are literal LDML text, including apostrophes and braces.
    let label = literal_pattern(item.name);
    Some(super::compose_pattern(item.pattern, &[base, extra, &label]))
}

fn literal_pattern(value: &str) -> String {
    let escaped = value.replace('\'', "''");
    // Empty text and apostrophe-only runs are already escaped. Wrapping them
    // would turn the delimiters into one additional literal apostrophe.
    if value.bytes().all(|byte| byte == b'\'') {
        escaped
    } else {
        format!("'{escaped}'")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn field_labels_preserve_empty_text_apostrophes_unicode_and_braces() {
        for label in ["", "'", "''", "a'b", "'a", "a'", "週'", "{0}year"] {
            let parts = super::super::compile_date_pattern("en", &literal_pattern(label)).unwrap();
            let text = parts
                .iter()
                .map(|part| match part {
                    crate::DatePatternPart::Literal(text) => text.as_str(),
                    _ => panic!("a field label cannot introduce a field"),
                })
                .collect::<String>();
            assert_eq!(text, label);
        }
    }

    #[test]
    fn append_patterns_use_selected_contexts_and_keep_inserted_labels_opaque() {
        let mut calendar = linguini_cldr::compiled_calendar_formatting("en", "buddhist").unwrap();
        assert_eq!(week_pattern(&calendar, "yw").unwrap(), "y G ('week': w)");
        assert_eq!(
            week_pattern(&calendar, "MMMMW").unwrap(),
            "W ('month': LLLL)"
        );
        calendar.append_items = &[linguini_cldr::DateAppendItem {
            field: DateAppendField::Week,
            pattern: "{1} / {2} / {0}",
            name: "week ' {1}",
        }];
        let pattern = week_pattern(&calendar, "yw").unwrap();
        assert_eq!(pattern, "w / 'week '' {1}' / y G");
        let parsed =
            super::super::compile_week_pattern("en", &pattern, Default::default()).unwrap();
        assert!(parsed.iter().any(|part| matches!(part, crate::DatePatternPart::Literal(text) if text.contains("week ' {1}"))));
        assert!(week_pattern(&calendar, "MMMMW").is_none());
        calendar.skeletons = &[];
        assert!(week_pattern(&calendar, "yw").is_none());
    }
}

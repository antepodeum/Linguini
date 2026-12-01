use super::*;
use crate::FormatterKind;

#[test]
fn shared_option_domains_round_trip_through_typed_semantics() {
    for kind in FormatterKind::all() {
        for option in FormatterOption::for_kind(kind) {
            assert_eq!(FormatterOption::parse(kind, option.name()), Some(*option));
            for value in option.values() {
                let mut arguments = vec![(option.name(), *value)];
                if *kind == FormatterKind::Currency {
                    arguments.push(("code", "cHf"));
                }
                let formatter = Formatter::parse(kind, arguments)
                    .unwrap_or_else(|error| panic!("{kind:?}/{option:?}/{value}: {error:?}"));
                assert_eq!(formatter.kind(), *kind);
                let serialized = formatter.arguments();
                assert_eq!(
                    Formatter::parse(
                        kind,
                        serialized
                            .iter()
                            .map(|(name, value)| (name.as_str(), value.as_str()))
                    ),
                    Ok(formatter)
                );
            }
        }
    }
    assert_eq!(
        DateCalendar::parse("gregorian"),
        Some(DateCalendar::Gregorian)
    );
    assert_eq!(CurrencyCode::parse("cHf").unwrap().as_str(), "CHF");
}

#[test]
fn invalid_options_never_become_semantic_defaults() {
    for kind in FormatterKind::all() {
        for option in FormatterOption::for_kind(kind) {
            let mut arguments = vec![(option.name(), "$invalid")];
            if *kind == FormatterKind::Currency && *option != FormatterOption::CurrencyCode {
                arguments.push(("code", "EUR"));
            }
            let errors = Formatter::parse(kind, arguments).unwrap_err();
            assert!(
                errors
                    .iter()
                    .any(|error| error.code == "IR031" && error.message.contains(option.name())),
                "{errors:?}"
            );
        }
    }
    let errors = Formatter::parse(&FormatterKind::Currency, []).unwrap_err();
    assert_eq!(
        errors[0].message,
        "currency formatter requires option `code`"
    );
    for arguments in [
        vec![("style", "full"), ("skeleton", "yMd")],
        vec![("time_style", "short"), ("skeleton", "Hm")],
    ] {
        assert!(Formatter::parse(&FormatterKind::Date, arguments)
            .unwrap_err()
            .iter()
            .any(|error| error.message.contains("cannot be combined")));
    }
    let errors = Formatter::parse(
        &FormatterKind::Number,
        [
            ("style", "percent"),
            ("style", "decimal"),
            ("calendar", "gregory"),
        ],
    )
    .unwrap_err();
    assert_eq!(
        errors.iter().map(|error| error.code).collect::<Vec<_>>(),
        ["IR029", "IR030"]
    );
    assert_eq!(
        Formatter::parse(&FormatterKind::Unknown("custom".into()), []).unwrap_err()[0].code,
        "IR028"
    );
}

#[test]
fn date_selection_preserves_time_only_and_composed_widths() {
    for (arguments, expected) in [
        (vec![], DateFormat::Date(DateStyle::Medium)),
        (
            vec![("time_style", "short")],
            DateFormat::Time(DateStyle::Short),
        ),
        (
            vec![("style", "long"), ("time_style", "full")],
            DateFormat::DateTime {
                date: DateStyle::Long,
                time: DateStyle::Full,
            },
        ),
        (
            vec![("skeleton", "yMMMd")],
            DateFormat::Skeleton(DateSkeleton::parse("yMMMd").unwrap()),
        ),
    ] {
        let Formatter::Date(options) = Formatter::parse(&FormatterKind::Date, arguments).unwrap()
        else {
            panic!("date options")
        };
        assert_eq!(options.format, expected);
    }
    for code in ["", "US", "USDD", "US1", "ÜSD", " USD", "USD "] {
        assert!(CurrencyCode::parse(code).is_none(), "{code:?}");
    }
    for skeleton in ["", "y Md", "y-M-d", "yMd1", "гггг"] {
        assert!(DateSkeleton::parse(skeleton).is_none(), "{skeleton:?}");
    }
}

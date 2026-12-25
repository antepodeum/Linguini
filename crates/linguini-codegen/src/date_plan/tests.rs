use super::*;

#[test]
fn indian_calendar_selection_retains_only_live_civil_arithmetic() {
    use linguini_core::formatting::{DateCalendar, DateOptions, Formatter};
    let request = crate::FormatterRequest::new(&linguini_ir::IrFormatter::from_options(
        Formatter::Date(DateOptions {
            calendar: DateCalendar::Indian,
            ..Default::default()
        }),
    ));
    assert!(matches!(crate::date_request_calendar("haw", &request),
        Err(DatePatternError::UnsupportedCalendar { locale, calendar }) if locale == "haw" && calendar == "indian"));
    let calendar = crate::date_request_calendar("en", &request).unwrap();
    assert_eq!(calendar.calendar, "indian");
    for pattern in ["y", "u", "r", "Y", "F", "D", "MM-dd", "qqq"] {
        let plan = DatePatternPlan::new("en", pattern, &calendar).unwrap();
        assert_eq!(
            plan.calendar_year,
            crate::CalendarYearPlan::Indian,
            "{pattern}"
        );
    }
    let gregory = linguini_cldr::compiled_calendar_formatting("en", "gregory").unwrap();
    for (pattern, equivalent) in [("G", "'Śaka'"), ("HH:mm", "HH:mm"), ("g", "g"), ("e", "e")] {
        assert_eq!(
            DatePatternPlan::new("en", pattern, &calendar).unwrap(),
            DatePatternPlan::new("en", equivalent, &gregory).unwrap(),
            "{pattern}"
        );
    }
}

#[test]
fn named_zone_data_is_omitted_when_selected_fields_are_invariant() {
    let calendar = linguini_cldr::compiled_calendar_formatting("en", "gregory").unwrap();
    let zone = DateZone::parse("America/New_York").unwrap();
    let plan = DatePatternPlan::with_zone("en", "SSS", &calendar, zone, false).unwrap();
    assert!(plan.zone_offsets.is_none());
    assert_eq!(plan, DatePatternPlan::new("en", "SSS", &calendar).unwrap());
    let ids = DatePatternPlan::with_zone(
        "en",
        "'V:' V 'VV:' VV 'VVV:' VVV 'VVVV:' VVVV",
        &calendar,
        zone,
        false,
    )
    .unwrap();
    assert!(ids.zone_offsets.is_none());
    assert_eq!(
        ids.parts,
        [DateFormatPart::Literal(
            "V: usnyc VV: America/New_York VVV: New York VVVV: New York Time".into()
        )]
    );
}

#[test]
fn generic_locations_use_pinned_short_territories_and_gmt_zero_labels() {
    let calendar = linguini_cldr::compiled_calendar_formatting("en", "gregory").unwrap();
    for (name, expected) in [
        ("UTC", "GMT"),
        ("Etc/GMT", "GMT"),
        ("Europe/London", "UK Time"),
        ("Asia/Hong_Kong", "Hong Kong Time"),
    ] {
        let zone = DateZone::parse(name).unwrap();
        let plan = DatePatternPlan::with_zone("en", "VVVV", &calendar, zone, false).unwrap();
        assert_eq!(
            plan.parts,
            [DateFormatPart::Literal(expected.into())],
            "{name}"
        );
        assert!(plan.zone_offsets.is_none());
    }
}

#[test]
fn unused_year_policies_do_not_distinguish_resolved_field_plans() {
    let gregory = linguini_cldr::compiled_calendar_formatting("en-GB", "gregory").unwrap();
    for name in ["iso8601", "buddhist", "roc", "japanese"] {
        let mut calendar = linguini_cldr::compiled_calendar_formatting(
            "en-GB",
            if name == "iso8601" { "gregory" } else { name },
        )
        .unwrap();
        calendar.calendar = name;
        for pattern in ["HH:mm:ss", "F", "D", "DD", "DDD", "MM-dd", "ee", "Y"] {
            for zone in ["UTC", "+05:30", "-08:00"] {
                let offset = linguini_core::UtcOffset::parse(zone).unwrap();
                assert_eq!(
                    DatePatternPlan::with_utc_offset("en-GB", pattern, &calendar, offset).unwrap(),
                    DatePatternPlan::with_utc_offset("en-GB", pattern, &gregory, offset).unwrap(),
                    "{name}/{pattern}/{zone}"
                );
            }
        }
        for pattern in ["y", "G"] {
            if name != "iso8601" {
                assert_ne!(
                    DatePatternPlan::new("en-GB", pattern, &calendar).unwrap(),
                    DatePatternPlan::new("en-GB", pattern, &gregory).unwrap(),
                    "{name}/{pattern}"
                );
            }
        }
    }
    let buddhist = linguini_cldr::compiled_calendar_formatting("en-GB", "buddhist").unwrap();
    assert_eq!(
        DatePatternPlan::new("en-GB", "G", &buddhist).unwrap(),
        DatePatternPlan::new("en-GB", "'BE'", &gregory).unwrap(),
        "folded eras retain their selected text without an unused year policy"
    );
}

#[test]
fn day_of_year_selects_only_ordinal_fields_and_retains_fixed_offsets() {
    for locale in ["en", "ar-EG", "ccp"] {
        let mut calendar = linguini_cldr::compiled_calendar_formatting(locale, "gregory").unwrap();
        // Intrinsic ordinal layouts do not require a CLDR availableFormats entry.
        calendar.skeletons = &[];
        let dates = linguini_cldr::compiled_date_formatting(locale).unwrap();
        let select = |calendar: &linguini_cldr::CalendarFormatData, skeleton: &str| {
            let request = crate::FormatterRequest::new(&linguini_ir::IrFormatter::new(
                linguini_ir::IrFormatterKind::Date,
                vec![linguini_ir::IrFormatterArgument {
                    name: "skeleton".into(),
                    value: skeleton.into(),
                }],
            ));
            crate::date_pattern::pattern_for_calendar(&dates, &request, calendar, dates.locale)
        };
        for skeleton in ["D", "DD", "DDD"] {
            assert_eq!(select(&calendar, skeleton).unwrap(), skeleton);
            for zone in ["UTC", "+05:30", "-08:00"] {
                let offset = linguini_core::UtcOffset::parse(zone).unwrap();
                let plan =
                    DatePatternPlan::with_utc_offset(locale, skeleton, &calendar, offset).unwrap();
                assert_eq!(plan.fields, BTreeSet::from([Field::DayOfYear]));
                assert_eq!(plan.utc_offset, offset);
                assert!(plan.week.is_none());
                assert!(plan.periods.is_empty());
                let DateFormatPart::Field(field) = &plan.parts[0] else {
                    panic!("ordinal field")
                };
                assert_eq!(field.width, skeleton.len());
                assert_eq!(field.symbols, crate::DateFieldSymbols::default());
            }
        }
        assert!(DatePatternPlan::new(locale, "DDDD", &calendar).is_err());
        assert!(select(&calendar, "DDDD").is_err());
        calendar.skeletons = &[("DDD", "DDD 'ordinal'")];
        assert_eq!(select(&calendar, "DDD").unwrap(), "DDD 'ordinal'");
    }
}

#[test]
fn iso_calendar_plans_select_week_rules_only_for_week_fields() {
    for (locale, first_day, min_days) in [
        ("en-US", 1, 4),
        ("en-US-u-fw-sun", 0, 4),
        ("en-AU-u-rg-afzzzz", 6, 4),
    ] {
        let request = crate::FormatterRequest::new(&linguini_ir::IrFormatter::new(
            linguini_ir::IrFormatterKind::Date,
            vec![linguini_ir::IrFormatterArgument {
                name: "calendar".into(),
                value: "iso8601".into(),
            }],
        ));
        let calendar = crate::date_request_calendar(locale, &request).unwrap();
        assert_eq!(calendar.calendar, "iso8601");
        let plan = DatePatternPlan::new(locale, "Y 'week'", &calendar).unwrap();
        assert_eq!(
            plan.week,
            crate::GregorianWeekYearPlan::for_week_data(linguini_cldr::WeekData {
                first_day,
                min_days
            })
        );
        assert_eq!(
            DatePatternPlan::new(locale, "yyyy-MM-dd", &calendar)
                .unwrap()
                .week,
            None
        );
        assert_eq!(
            plan.calendar_year,
            crate::CalendarYearPlan::for_calendar(
                linguini_core::formatting::DateCalendar::Gregorian
            )
        );
    }
    let mut calendar = linguini_cldr::compiled_calendar_formatting("en-US", "gregory").unwrap();
    let regional = DatePatternPlan::new("en-US", "Y 'regional'", &calendar).unwrap();
    calendar.calendar = "iso8601";
    let iso = DatePatternPlan::new("en-US", "Y 'ISO'", &calendar).unwrap();
    assert_eq!(regional.week.unwrap().year_offset(0, 1, 5), 0);
    assert_eq!(iso.week.unwrap().year_offset(0, 1, 5), -1);
    assert!(
        DateLiteralChoice::for_patterns(&[regional, iso]).is_none(),
        "different week fields cannot share one numeric expression"
    );
}

#[test]
fn selected_contexts_periods_and_field_demand_are_resolved_together() {
    let calendar = linguini_cldr::compiled_calendar_formatting("ru", "gregory").unwrap();
    let plan =
        DatePatternPlan::new("ru", "MMMM LLLL b B BBB 'm s S' zzzz yyyy G", &calendar).unwrap();
    assert_eq!(
        plan.fields,
        BTreeSet::from([
            Field::Month,
            Field::StandaloneMonth,
            Field::FixedDayPeriod,
            Field::FlexibleDayPeriod,
            Field::Year,
            Field::Era
        ])
    );
    assert!(plan.can_localize_whole_result);
    let fields = plan
        .parts
        .iter()
        .filter_map(|part| match part {
            DateFormatPart::Field(field) => Some(field),
            DateFormatPart::Literal(_)
            | DateFormatPart::OffsetLiteral(_)
            | DateFormatPart::ZoneName(_)
            | DateFormatPart::ZoneSchedule(_) => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(fields[0].symbols.names.as_ref().unwrap()[0], "января");
    assert_eq!(fields[1].symbols.names.as_ref().unwrap()[0], "январь");
    assert_eq!(plan.periods.len(), 2);
    assert_eq!(fields[2].period, Some(0));
    assert_eq!(fields[3].period, Some(1));
    assert_eq!(fields[4].period, Some(1));
    assert_eq!(
        plan.periods[0],
        day_period_plan(&calendar, Field::FixedDayPeriod, 1).unwrap()
    );
    assert_eq!(
        plan.periods[1],
        day_period_plan(&calendar, Field::FlexibleDayPeriod, 1).unwrap()
    );
    assert!(plan.parts.iter().any(|part| matches!(part, DateFormatPart::Literal(value) if value.contains("m s S") && value.contains("Всемирное координированное время"))));
}

#[test]
fn literal_and_symbol_digits_keep_localization_proofs_and_missing_data_is_structured() {
    let mut calendar = linguini_cldr::compiled_calendar_formatting("en", "gregory").unwrap();
    calendar.symbols = &[&[("eras.eraAbbr.1", "AD1"), ("eras.eraAbbr.0", "BC2")]];
    assert!(
        DatePatternPlan::new("en", "y", &calendar)
            .unwrap()
            .can_localize_whole_result
    );
    for pattern in ["y G", "y '9'"] {
        assert!(
            !DatePatternPlan::new("en", pattern, &calendar)
                .unwrap()
                .can_localize_whole_result
        );
    }
    let plan = DatePatternPlan::new("en", "'m s S'", &calendar).unwrap();
    assert!(plan.fields.is_empty());
    assert!(plan.periods.is_empty());
    assert_eq!(plan.parts, [DateFormatPart::Literal("m s S".into())]);
    assert_eq!(
        DatePatternPlan::new("probe", "MMMM", &calendar),
        Err(DatePlanError::MissingFieldSymbols {
            locale: "probe".into(),
            kind: Field::Month,
            width: 4,
        })
    );
    assert!(matches!(
        DatePatternPlan::new("en", "é QQQQQQ", &calendar),
        Err(DatePlanError::Pattern(DatePatternError::UnsupportedField {
            offset: 3,
            ..
        }))
    ));
}

#[test]
fn all_source_selectable_pinned_gregorian_skeletons_resolve_their_symbol_plans() {
    let mut locales = BTreeSet::new();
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
        for &(skeleton, pattern) in calendar.skeletons {
            if skeleton.bytes().all(|byte| byte.is_ascii_alphabetic()) {
                DatePatternPlan::new(locale, pattern, &calendar)
                    .unwrap_or_else(|error| panic!("{locale}/{skeleton}: {error}"));
                checked += 1;
            }
        }
    }
    assert_eq!(locales.len(), 765);
    assert!(
        checked > 10_000,
        "insufficient pinned skeleton coverage: {checked}"
    );
}

#[test]
fn literal_choices_factor_only_text_and_preserve_digit_and_field_semantics() {
    let calendar = linguini_cldr::compiled_calendar_formatting("ar-EG", "gregory").unwrap();
    let patterns = ["w 'week' Y", "w 'week1' Y"].map(|pattern| {
        DatePatternPlan::for_week("ar-EG", pattern, &calendar, Default::default()).unwrap()
    });
    let choice = DateLiteralChoice::for_patterns(&patterns).unwrap();
    assert_eq!(choice.prefix.len(), 1);
    assert_eq!(choice.suffix.len(), 1);
    assert_eq!(choice.values, [" week ", " week1 "]);
    assert!(!choice.can_localize_whole_result);
    for (pattern, text) in patterns.iter().zip(&choice.values) {
        let mut restored = choice.prefix.clone();
        restored.push(DateFormatPart::Literal(text.clone()));
        restored.extend(choice.suffix.clone());
        assert_eq!(restored, pattern.parts);
    }
    assert!(DateLiteralChoice::for_patterns(&patterns[..1]).is_none());
    assert!(DateLiteralChoice::for_patterns(&[patterns[0].clone(), patterns[0].clone()]).is_none());
    let changed_field =
        DatePatternPlan::for_week("ar-EG", "Y 'week' w", &calendar, Default::default()).unwrap();
    assert!(DateLiteralChoice::for_patterns(&[patterns[0].clone(), changed_field]).is_none());
    let calendar = linguini_cldr::compiled_calendar_formatting("en", "gregory").unwrap();
    let mut periods = [
        DatePatternPlan::new("en", "B 'one'", &calendar).unwrap(),
        DatePatternPlan::new("en", "B 'other'", &calendar).unwrap(),
    ];
    periods[1].periods.clear();
    assert!(DateLiteralChoice::for_patterns(&periods).is_none());
}

#[test]
fn numeric_weekdays_resolve_rotation_without_week_or_name_tables() {
    for (first, name) in ["sun", "mon", "tue", "wed", "thu", "fri", "sat"]
        .iter()
        .enumerate()
    {
        let locale = format!("en-u-fw-{name}");
        for calendar in [
            "gregory", "iso8601", "buddhist", "roc", "japanese", "indian",
        ] {
            let name = calendar;
            let mut calendar = linguini_cldr::compiled_calendar_formatting(
                &locale,
                if name == "iso8601" { "gregory" } else { name },
            )
            .unwrap();
            calendar.calendar = name;
            let numeric = DatePatternPlan::new(&locale, "e", &calendar).unwrap();
            assert_eq!(numeric.week, None);
            let DateFormatPart::Field(field) = &numeric.parts[0] else {
                panic!("weekday field")
            };
            assert_eq!(field.weekday_shift, Some(((7 - first) % 7) as u8));
            assert_eq!(field.symbols, crate::DateFieldSymbols::default());
            assert_eq!(
                numeric,
                DatePatternPlan::new(&locale, "c", &calendar).unwrap()
            );
            assert_eq!(
                numeric,
                DatePatternPlan::new(&locale, "cc", &calendar).unwrap()
            );
            let padded = DatePatternPlan::new(&locale, "ee", &calendar).unwrap();
            assert_ne!(numeric, padded);
            let named = DatePatternPlan::new(&locale, "ccc", &calendar).unwrap();
            let DateFormatPart::Field(field) = &named.parts[0] else {
                panic!("named weekday")
            };
            assert_eq!(field.weekday_shift, None);
            assert!(field.symbols.names.is_some());
        }
    }
}

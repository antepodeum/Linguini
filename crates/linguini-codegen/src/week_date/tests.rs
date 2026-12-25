use super::*;
use linguini_cldr::{built_in_plural_rules, compiled_calendar_formatting, PluralOperands};

use crate::DateFieldKind as Field;

#[test]
fn numeric_fields_need_no_cardinal_rules_and_retain_exact_pattern_precedence() {
    assert!(built_in_plural_rules("ccp").is_none());
    for locale in ["en", "en-GB", "ccp", "en-GB-u-fw-sun"] {
        for name in ["gregory", "buddhist", "roc", "japanese", "indian"] {
            let calendar = compiled_calendar_formatting(locale, name).unwrap();
            for (skeleton, kind, minimum, maximum) in [
                ("w", WeekDateKind::Year, 1, 53),
                ("ww", WeekDateKind::Year, 1, 53),
                ("W", WeekDateKind::Month, 0, 6),
            ] {
                let plan =
                    WeekDatePlan::compile(locale, &calendar, None, skeleton, Default::default())
                        .unwrap();
                assert_eq!(plan.kind, kind);
                assert!(plan.selection.branches.is_empty());
                assert_eq!(plan.patterns.len(), 1);
                assert!(plan.selection.minimum >= minimum);
                assert!(plan.selection.maximum <= maximum);
                assert_eq!(
                    plan.patterns[0].fields,
                    std::collections::BTreeSet::from([Field::from_symbol(
                        skeleton.chars().next().unwrap()
                    )
                    .unwrap()])
                );
            }
        }
    }
    let mut calendar = compiled_calendar_formatting("en", "gregory").unwrap();
    calendar.skeletons = &[("w", "'Week:' ww")];
    let plan = WeekDatePlan::compile("en", &calendar, None, "w", Default::default()).unwrap();
    assert_eq!(
        plan.patterns[0].parts[0],
        crate::DateFormatPart::Literal("Week: ".into())
    );
    assert!(
        matches!(&plan.patterns[0].parts[1],crate::DateFormatPart::Field(field) if field.kind==Field::WeekOfYear && field.width==2)
    );
    for unsupported in ["www", "WW", "yW"] {
        assert!(
            WeekDatePlan::compile("en", &calendar, None, unsupported, Default::default()).is_err()
        );
    }
}

#[test]
fn pinned_month_week_families_specialize_their_exact_reachable_domain() {
    let mut checked = 0;
    let mut branching = std::collections::BTreeSet::new();
    for locale in linguini_cldr::locale_resolution_candidates() {
        let Some(calendar) = compiled_calendar_formatting(locale, "gregory") else {
            continue;
        };
        let Some(rules) = built_in_plural_rules(locale) else {
            continue;
        };
        let plan = WeekDatePlan::for_skeleton(locale, &calendar, &rules, "MMMMW").unwrap();
        checked += 1;
        if !plan.selection.branches.is_empty() {
            branching.insert(*locale);
        }
        let week = linguini_cldr::compiled_week_data(locale).unwrap();
        assert_eq!(plan.selection.minimum, u64::from(week.min_days == 1));
        assert_eq!(
            plan.selection.maximum,
            u64::from((37 - week.min_days) / 7 + 1)
        );
        let mut used = std::collections::BTreeSet::new();
        for value in plan.selection.minimum..=plan.selection.maximum {
            let operands = PluralOperands::parse(&value.to_string()).unwrap();
            let category = rules.category_for_operands(&operands);
            let key = format!("MMMMW-count-{category}");
            let source = calendar
                .skeletons
                .iter()
                .find(|(name, _)| *name == key)
                .or_else(|| {
                    calendar
                        .skeletons
                        .iter()
                        .find(|(name, _)| *name == "MMMMW-count-other")
                })
                .unwrap()
                .1;
            let index = *plan.selection.result_for_integer(value).unwrap();
            used.insert(index);
            let expected =
                DatePatternPlan::for_week(locale, source, &calendar, Default::default()).unwrap();
            assert_eq!(plan.patterns[index], expected, "{locale}/{value}");
            assert!(expected.fields.iter().all(|field| matches!(
                field,
                Field::Month | Field::StandaloneMonth | Field::WeekOfMonth
            )));
        }
        assert_eq!(
            used.len(),
            plan.patterns.len(),
            "{locale}: unused month-week pattern"
        );
    }
    assert!(checked > 500);
    assert!(branching.contains("mt"));
    assert!(branching.contains("sq"));
}

#[test]
fn every_pinned_week_family_resolves_only_live_patterns_and_exact_outcomes() {
    let mut locales = std::collections::BTreeSet::new();
    let mut branching = Vec::new();
    for locale in linguini_cldr::locale_resolution_candidates() {
        let Some(calendar) = compiled_calendar_formatting(locale, "gregory") else {
            continue;
        };
        let Some(rules) = built_in_plural_rules(locale) else {
            continue;
        };
        // Week conventions and plurals can differ even when calendar symbols share a record.
        if !locales.insert(locale) {
            continue;
        }
        let plan = WeekDatePlan::new(locale, &calendar, &rules)
            .unwrap_or_else(|error| panic!("{locale}: {error}"));
        if !plan.selection.branches.is_empty() {
            branching.push(*locale);
        }
        let mut used = std::collections::BTreeSet::new();
        let mut expected_patterns = BTreeMap::new();
        for value in 1..=53 {
            let operands = PluralOperands::parse(&value.to_string()).unwrap();
            let category = rules.category_for_operands(&operands);
            let key = format!("yw-count-{category}");
            let source = calendar
                .skeletons
                .iter()
                .find(|(name, _)| *name == key)
                .or_else(|| {
                    calendar
                        .skeletons
                        .iter()
                        .find(|(name, _)| *name == "yw-count-other")
                })
                .or_else(|| calendar.skeletons.iter().find(|(name, _)| *name == "yw"))
                .unwrap()
                .1;
            let expected = expected_patterns.entry(source).or_insert_with(|| {
                DatePatternPlan::for_week(locale, source, &calendar, Default::default()).unwrap()
            });
            let index = plan
                .selection
                .branches
                .iter()
                .find(|branch| branch.rule.matches(&operands))
                .map(|branch| branch.result)
                .unwrap_or(plan.selection.fallback);
            used.insert(index);
            assert_eq!(&plan.patterns[index], expected, "{locale}/{value}");
            assert!(expected
                .fields
                .iter()
                .all(|field| matches!(field, Field::WeekYear | Field::WeekOfYear)));
        }
        assert_eq!(used.len(), plan.patterns.len(), "{locale}: unused pattern");
    }
    assert!(
        locales.len() > 500,
        "insufficient locale coverage: {}",
        locales.len()
    );
    assert_eq!(
        branching,
        [
            "arm", "fil", "fil-PH", "hy", "hy-AM", "hye", "mlt", "mt", "mt-MT", "pcm", "pcm-NG",
            "tgl", "tl"
        ],
        "pinned locale tags with different live week wording"
    );
}

#[test]
fn equal_patterns_omit_classification_and_missing_families_fail() {
    let calendar = compiled_calendar_formatting("en", "gregory").unwrap();
    let rules = built_in_plural_rules("en").unwrap();
    let plan = WeekDatePlan::new("en", &calendar, &rules).unwrap();
    assert_eq!(plan.patterns.len(), 1);
    assert!(plan.selection.branches.is_empty());
    let mut missing = calendar;
    missing.skeletons = &[];
    assert!(matches!(
        WeekDatePlan::new("en", &missing, &rules),
        Err(DatePlanError::Pattern(
            DatePatternError::MissingSkeleton { .. }
        ))
    ));
}

#[test]
fn canonical_week_requests_validate_kind_style_and_calendar_options() {
    use linguini_ir::{IrFormatter, IrFormatterArgument, IrFormatterKind};
    let mut formatter = IrFormatter::new(
        IrFormatterKind::Date,
        vec![IrFormatterArgument {
            name: "skeleton".into(),
            value: "yw".into(),
        }],
    );
    assert!(
        week_date_request_plan("en", &crate::FormatterRequest::new(&formatter))
            .unwrap()
            .is_some()
    );
    let currency = IrFormatter::new(IrFormatterKind::Currency, formatter.arguments());
    assert!(
        week_date_request_plan("en", &crate::FormatterRequest::new(&currency))
            .unwrap()
            .is_none()
    );
    let mut arguments = formatter.arguments();
    arguments.push(IrFormatterArgument {
        name: "style".into(),
        value: "short".into(),
    });
    formatter = IrFormatter::new(IrFormatterKind::Date, arguments.clone());
    assert!(
        matches!(week_date_request_plan("en", &crate::FormatterRequest::new(&formatter)), Err(DatePlanError::Pattern(DatePatternError::InvalidOptions { errors })) if errors.iter().any(|error| error.message.contains("cannot be combined")))
    );
    let ordinary = IrFormatter::new(
        IrFormatterKind::Date,
        vec![IrFormatterArgument {
            name: "skeleton".into(),
            value: "yMMMd".into(),
        }],
    );
    assert!(
        week_date_request_plan("en", &crate::FormatterRequest::new(&ordinary))
            .unwrap()
            .is_none()
    );
    let unsupported = IrFormatter::new(
        IrFormatterKind::Date,
        vec![
            IrFormatterArgument {
                name: "skeleton".into(),
                value: "yw".into(),
            },
            IrFormatterArgument {
                name: "calendar".into(),
                value: "unknown-calendar".into(),
            },
        ],
    );
    assert!(
        matches!(week_date_request_plan("en", &crate::FormatterRequest::new(&unsupported)), Err(DatePlanError::Pattern(DatePatternError::InvalidOptions { errors })) if errors.iter().any(|error| error.message.contains("option `calendar`")))
    );
}

#[test]
fn indian_week_families_use_local_labels_and_calendar_fields() {
    for (locale, year, month) in [
        ("en", "y G ('week': w)", "W ('month': LLLL)"),
        ("fr", "y G ('semaine': w)", "W ('mois': LLLL)"),
        ("hi", "y G ('सप्ताह': w)", "W ('माह': MMMM)"),
    ] {
        let calendar = compiled_calendar_formatting(locale, "indian").unwrap();
        let rules = built_in_plural_rules(locale).unwrap();
        for (request, pattern) in [("yw", year), ("MMMMW", month)] {
            let plan = WeekDatePlan::for_skeleton(locale, &calendar, &rules, request).unwrap();
            let expected =
                DatePatternPlan::for_week(locale, pattern, &calendar, Default::default()).unwrap();
            assert_eq!(plan.patterns, [expected], "{locale}/{request}");
        }
    }
}

#[test]
fn buddhist_week_requests_keep_the_selected_year_and_era() {
    let calendar = compiled_calendar_formatting("en", "buddhist").unwrap();
    let plan = WeekDatePlan::new("en", &calendar, &built_in_plural_rules("en").unwrap()).unwrap();
    assert_eq!(plan.kind, WeekDateKind::Year);
    assert_eq!(plan.patterns.len(), 1);
    assert!(plan.selection.branches.is_empty());
    let pattern = &plan.patterns[0];
    assert_eq!(
        pattern.fields,
        std::collections::BTreeSet::from([Field::Year, Field::WeekOfYear])
    );
    assert_eq!(pattern.calendar_year.year(2021, 1, 1), 2564);
    let literal_text = pattern
        .parts
        .iter()
        .filter_map(|part| match part {
            crate::DateFormatPart::Literal(text) => Some(text.as_str()),
            _ => None,
        })
        .collect::<String>();
    assert_eq!(literal_text, " BE (week: )");
}

#[test]
fn constant_families_do_not_require_unavailable_cardinal_rules() {
    use linguini_ir::{IrFormatter, IrFormatterArgument, IrFormatterKind};
    let mut checked = std::collections::BTreeSet::new();
    for &locale in linguini_cldr::locale_resolution_candidates()
        .iter()
        .chain([&"sa"])
    {
        if built_in_plural_rules(locale).is_some()
            || crate::GregorianWeekYearPlan::for_locale(locale).is_none()
        {
            continue;
        }
        let Some(calendar) = compiled_calendar_formatting(locale, "gregory") else {
            continue;
        };
        for skeleton in ["yw", "MMMMW"] {
            let request = crate::FormatterRequest::new(&IrFormatter::new(
                IrFormatterKind::Date,
                vec![IrFormatterArgument {
                    name: "skeleton".into(),
                    value: skeleton.into(),
                }],
            ));
            let plan = week_date_request_plan(locale, &request)
                .unwrap_or_else(|error| panic!("{locale}/{skeleton}: {error}"))
                .unwrap();
            assert!(plan.selection.branches.is_empty());
            assert_eq!(plan.patterns.len(), 1);
            let prefix = format!("{skeleton}-count-");
            for &(name, pattern) in calendar.skeletons {
                if name.starts_with(&prefix) {
                    assert_eq!(
                        plan.patterns[0],
                        DatePatternPlan::for_week(locale, pattern, &calendar, Default::default())
                            .unwrap(),
                        "{locale}/{name}"
                    );
                }
            }
            checked.insert(locale);
        }
    }
    assert!(checked.contains("sa"));
    assert!(
        checked.len() > 50,
        "insufficient rule-free locale coverage: {}",
        checked.len()
    );
}

#[test]
fn missing_rules_require_equal_compiled_variants_and_a_fallback() {
    let mut calendar = compiled_calendar_formatting("en", "gregory").unwrap();
    calendar.skeletons = &[("yw-count-one", "w 'of' Y"), ("yw-count-other", "w' of 'Y")];
    let plan = WeekDatePlan::compile("en", &calendar, None, "yw", Default::default()).unwrap();
    assert_eq!(plan.patterns.len(), 1);
    assert!(plan.selection.branches.is_empty());
    calendar.skeletons = &[
        ("yw-count-one", "w 'one' Y"),
        ("yw-count-other", "w 'many' Y"),
    ];
    assert!(matches!(
        WeekDatePlan::compile("en", &calendar, None, "yw", Default::default()),
        Err(DatePlanError::Pattern(
            DatePatternError::MissingSkeleton { .. }
        ))
    ));
    calendar.skeletons = &[("yw-count-one", "w 'only' Y")];
    assert!(matches!(
        WeekDatePlan::compile("en", &calendar, None, "yw", Default::default()),
        Err(DatePlanError::Pattern(
            DatePatternError::MissingSkeleton { .. }
        ))
    ));
}

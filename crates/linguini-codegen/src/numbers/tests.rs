use super::*;
use linguini_cldr::{
    compiled_currency_formatting, compiled_currency_symbol, compiled_number_formatting,
    NumberPaddingPosition,
};

mod currency_affix_cases {
    include!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/codegen/currency-affixes.rs"
    ));
}

#[test]
fn number_styles_select_complete_pinned_patterns_and_reject_unsupported_requests() {
    for locale in [
        "en", "fr", "ru", "ar-EG", "fa", "sv", "ee", "tr", "hi", "ff-Adlm", "ccp",
    ] {
        let numbers = compiled_number_formatting(locale).unwrap();
        for (style, pattern, scale) in [
            ("decimal", numbers.decimal_pattern, 1),
            ("percent", numbers.percent_pattern, 100),
            ("scientific", numbers.scientific_pattern, 1),
        ] {
            let plan = NumberFormatPlan::parse_number(locale, style).unwrap();
            assert_eq!(
                plan,
                NumberFormatPlan::new(&pattern, None, &numbers, None).unwrap(),
                "{locale}/{style}"
            );
            assert_eq!(plan.scale, scale, "{locale}/{style}");
        }
    }
    for style in ["", "Percent", "Engineering", "compact", "percent "] {
        assert!(
            NumberFormatPlan::parse_number("en", style).is_none(),
            "{style}"
        );
    }
    assert!(NumberFormatPlan::parse_number("zz", "percent").is_none());
}

#[test]
fn engineering_requests_compile_three_digit_exponents_from_locale_scientific_data() {
    for locale in [
        "en", "fr", "ru", "ar-EG", "fa", "hi", "ff-Adlm", "ccp", "lo", "si",
    ] {
        let numbers = compiled_number_formatting(locale).unwrap();
        let scientific = NumberFormatPlan::parse_number(locale, "scientific").unwrap();
        let plan = NumberFormatPlan::parse_number(locale, "engineering").unwrap();
        let notation = plan.scientific.as_ref().unwrap();
        assert_eq!(notation.exponent_step, 3, "{locale}");
        assert_eq!(notation.integer_digits, 1, "{locale}");
        assert_eq!(notation.exponent_digits, 1, "{locale}");
        assert_eq!(plan.affixes, scientific.affixes, "{locale}");
        assert_eq!(plan.digits, numbers.digits, "{locale}");
        assert_eq!(plan.precision(), NumberPrecisionPlan::Unlimited, "{locale}");
    }
}

#[test]
fn currency_displays_preserve_default_symbols_and_select_code_letter_boundaries() {
    let narrow =
        NumberFormatPlan::parse_currency_with_display("en", "CAD", false, "narrowSymbol").unwrap();
    assert_eq!(narrow.affixes.prefix, "$");
    assert_eq!(
        NumberFormatPlan::parse_currency_with_display("en", "cad", false, "narrowSymbol"),
        Some(narrow)
    );
    for code in ["USD", "CHF", "ZZZ"] {
        assert_eq!(
            NumberFormatPlan::parse_currency_with_display("en", code, false, "narrowSymbol"),
            NumberFormatPlan::parse_currency("en", code, false)
        );
    }
    for locale in [
        "en", "ru", "ar-EG", "fa", "ee", "es", "de-AT", "fr-CH", "hi", "ff-Adlm", "ccp",
    ] {
        for code in ["USD", "JPY", "KWD", "ZZZ"] {
            for accounting in [false, true] {
                assert_eq!(
                    NumberFormatPlan::parse_currency(locale, code, accounting),
                    NumberFormatPlan::parse_currency_with_display(
                        locale, code, accounting, "symbol"
                    )
                );
                let plan =
                    NumberFormatPlan::parse_currency_with_display(locale, code, accounting, "code")
                        .unwrap();
                assert!(
                    plan.affixes.prefix.contains(code) || plan.affixes.suffix.contains(code),
                    "{locale}/{code}"
                );
                assert_eq!(
                    plan,
                    NumberFormatPlan::parse_currency_with_display(
                        locale,
                        &code.to_ascii_lowercase(),
                        accounting,
                        "code"
                    )
                    .unwrap()
                );
            }
        }
    }
    let standard =
        NumberFormatPlan::parse_currency_with_display("en", "usd", false, "code").unwrap();
    assert_eq!(standard.affixes.prefix, "USD\u{a0}");
    assert_eq!(standard.min_fraction_digits, 2);
    assert_eq!(standard.max_fraction_digits, 2);
    let accounting =
        NumberFormatPlan::parse_currency_with_display("en", "USD", true, "code").unwrap();
    assert_eq!(accounting.affixes.negative_prefix, "(USD\u{a0}");
    assert_eq!(accounting.affixes.negative_suffix, ")");
    for display in ["", "Code", "Name", "NarrowSymbol"] {
        assert!(
            NumberFormatPlan::parse_currency_with_display("en", "USD", false, display).is_none()
        );
    }
    for code in ["US", "USDD", "US1", "ÜSD", " USD"] {
        assert!(NumberFormatPlan::parse_currency_with_display("en", code, false, "code").is_none());
    }
    assert!(NumberFormatPlan::parse_currency_with_display("zz", "USD", false, "code").is_none());
}

#[test]
fn currency_substitution_preserves_literal_affix_fragments() {
    let numbers = compiled_number_formatting("en").unwrap();
    for case in currency_affix_cases::CASES {
        let mut pattern = numbers.decimal_pattern;
        pattern.positive.prefix = case.prefix;
        pattern.positive.suffix = case.suffix;
        pattern.negative = case
            .negative
            .map(|(prefix, suffix)| linguini_cldr::NumberPatternPart {
                prefix,
                suffix,
                ..pattern.positive
            });
        let plan =
            NumberFormatPlan::new_with_currency_code(&pattern, Some("$"), "usd", &numbers, None)
                .unwrap();
        for (prefix, suffix, expected) in [
            (&plan.affixes.prefix, &plan.affixes.suffix, case.positive),
            (
                &plan.affixes.negative_prefix,
                &plan.affixes.negative_suffix,
                case.negative_text,
            ),
        ] {
            assert_eq!(
                format!("{prefix}1{suffix}"),
                expected,
                "{}: {}",
                case.name,
                case.pattern
            );
        }
    }
}

#[test]
fn currency_code_slots_require_context_and_preserve_symbol_resolution() {
    let numbers = compiled_number_formatting("en").unwrap();
    let mut pattern = numbers.decimal_pattern;
    pattern.positive.prefix = NumberAffix::CurrencyCode;
    assert!(NumberFormatPlan::new(&pattern, Some("$"), &numbers, None).is_none());
    for code in ["usd", "uSd", "USD", "ZZZ"] {
        let plan =
            NumberFormatPlan::new_with_currency_code(&pattern, Some("$"), code, &numbers, None)
                .unwrap();
        assert_eq!(plan.affixes.prefix, code.to_ascii_uppercase());
    }
    for code in ["", "US", "USDD", "US1", "ÜSD", " USD", "USＤ"] {
        assert!(
            NumberFormatPlan::new_with_currency_code(&pattern, Some("$"), code, &numbers, None)
                .is_none(),
            "{code}"
        );
    }
    pattern.positive.prefix = NumberAffix::Parts(&[
        NumberAffixPart::CurrencySymbol,
        NumberAffixPart::Literal("/"),
        NumberAffixPart::NarrowCurrencySymbol,
    ]);
    assert!(NumberFormatPlan::new(&pattern, Some("CA$"), &numbers, None).is_none());
    for (code, symbol, expected) in [
        ("CAD", "CA$", "CA$/$"),
        ("CHF", "CHF", "CHF/CHF"),
        ("ZZZ", "ZZZ", "ZZZ/ZZZ"),
    ] {
        let plan =
            NumberFormatPlan::new_with_currency_code(&pattern, Some(symbol), code, &numbers, None)
                .unwrap();
        assert_eq!(plan.affixes.prefix, expected);
    }
    pattern.positive.prefix = NumberAffix::Literal("literal");
    pattern.negative = Some(linguini_cldr::NumberPatternPart {
        suffix: NumberAffix::CurrencyCode,
        ..pattern.positive
    });
    assert!(NumberFormatPlan::new(&pattern, Some("$"), &numbers, None).is_none());
    let plan = NumberFormatPlan::new_with_currency_code(&pattern, Some("$"), "usd", &numbers, None)
        .unwrap();
    assert_eq!(plan.affixes.prefix, "literal");
    assert_eq!(plan.affixes.negative_suffix, "USD");
}

#[test]
fn currency_name_slots_require_a_code_and_fold_constant_visible_precision() {
    let numbers = compiled_number_formatting("en").unwrap();
    let mut pattern = numbers.decimal_pattern;
    pattern.positive.suffix = NumberAffix::Parts(&[
        NumberAffixPart::Literal(" / "),
        NumberAffixPart::CurrencyName,
    ]);
    assert!(NumberFormatPlan::new(&pattern, Some("$"), &numbers, None).is_none());
    let compile = |pattern: &NumberPattern, code: &str| {
        NumberFormatPlan::new_with_currency_code(pattern, Some("$"), code, &numbers, None).unwrap()
    };
    let unknown = compile(&pattern, "ZZZ");
    assert_eq!(unknown.affixes.suffix, " / ZZZ");
    assert!(unknown.currency_affixes.is_none());
    let variable = compile(&pattern, "USD");
    assert_eq!(variable.affixes.suffix, " / US dollars");
    assert_eq!(
        variable.currency_affixes.unwrap().branches[0].1.suffix,
        " / US dollar"
    );
    pattern.positive.min_fraction_digits = 2;
    pattern.positive.max_fraction_digits = 2;
    let fixed = compile(&pattern, "USD");
    assert_eq!(fixed.affixes.suffix, " / US dollars");
    assert!(fixed.currency_affixes.is_none());
}

#[test]
fn selected_pattern_compiles_affixes_grouping_quantum_scientific_symbols_and_padding() {
    let mut numbers = compiled_number_formatting("fa").unwrap();
    numbers.minimum_grouping_digits = 2;
    let mut pattern = numbers.decimal_pattern;
    pattern.negative = None;
    pattern.positive.prefix = NumberAffix::CurrencySymbol;
    pattern.positive.suffix = NumberAffix::Literal("%");
    pattern.positive.secondary_group_size = Some(2);
    pattern.positive.scale = 100;
    pattern.positive.min_significant_digits = Some(2);
    pattern.positive.max_significant_digits = Some(4);
    pattern.positive.decimal_separator_always = true;
    pattern.positive.rounding_increment = Some("5");
    pattern.positive.exponent_digits = Some(2);
    pattern.positive.exponent_sign_always = true;
    pattern.positive.padding = Some(NumberPadding {
        character: 'x',
        width: 12,
        position: NumberPaddingPosition::BeforeSuffix,
    });
    let plan = NumberFormatPlan::new(&pattern, Some("€"), &numbers, Some("00025")).unwrap();
    assert_eq!(
        plan.affixes,
        NumberAffixPlan {
            prefix: "€".into(),
            suffix: "%".into(),
            negative_prefix: "\u{200e}−€".into(),
            negative_suffix: "%".into()
        }
    );
    assert_eq!(
        plan.grouping,
        Some(NumberGroupingPlan {
            primary_size: 3,
            secondary_size: 2,
            threshold: 4
        })
    );
    assert_eq!((plan.scale, plan.scale_shift), (100, 2));
    assert_eq!(plan.rounding, NumberRoundingPlan::new(3, "25").unwrap());
    assert_eq!(
        plan.scientific,
        Some(NumberScientificPlan {
            integer_digits: 1,
            exponent_step: 1,
            precision: NumberPrecisionPlan::Significant {
                minimum: 2,
                maximum: 4
            },
            exponent_digits: 2,
            separator: "×۱۰^",
            positive_sign: "\u{200e}+",
            negative_sign: "\u{200e}−",
            carry_fraction: Some("000".into())
        })
    );
    assert_eq!(plan.padding, pattern.positive.padding);
    assert_eq!(plan.digits, "۰۱۲۳۴۵۶۷۸۹");
    assert_eq!(plan.decimal_symbol, "٫");
    assert_eq!(plan.group_symbol, "٬");
    assert!(plan.decimal_separator_always);
    let mut negative = pattern.positive;
    negative.decimal_separator_always = false;
    negative.prefix = NumberAffix::Parts(&[
        NumberAffixPart::Literal("("),
        NumberAffixPart::CurrencySymbol,
    ]);
    negative.suffix = NumberAffix::Literal(")");
    pattern.negative = Some(negative);
    let plan = NumberFormatPlan::new(&pattern, Some("€"), &numbers, None).unwrap();
    assert_eq!(plan.affixes.negative_prefix, "(€");
    assert_eq!(plan.affixes.negative_suffix, ")");
    assert_eq!(plan.rounding.increment, "5");
    assert!(
        plan.decimal_separator_always,
        "the positive pattern owns numeric choices"
    );
}

#[test]
fn plan_boundaries_preserve_optional_demand_and_avoid_narrowing_thresholds() {
    let mut numbers = compiled_number_formatting("en").unwrap();
    let mut pattern = numbers.decimal_pattern;
    for (scale, shift) in [(1, 0), (100, 2), (1000, 3)] {
        pattern.positive.scale = scale;
        assert_eq!(
            NumberFormatPlan::new(&pattern, None, &numbers, None)
                .unwrap()
                .scale_shift,
            shift
        );
    }
    for scale in [0, 2, u16::MAX] {
        pattern.positive.scale = scale;
        assert!(NumberFormatPlan::new(&pattern, None, &numbers, None).is_none());
    }
    pattern.positive.scale = 1;
    for quantum in ["", "-1", "1.5", "x"] {
        assert!(NumberFormatPlan::new(&pattern, None, &numbers, Some(quantum)).is_none());
    }
    pattern.positive.primary_group_size = Some(u8::MAX);
    pattern.positive.secondary_group_size = None;
    numbers.minimum_grouping_digits = u8::MAX;
    assert_eq!(
        NumberFormatPlan::new(&pattern, None, &numbers, Some("0"))
            .unwrap()
            .grouping,
        Some(NumberGroupingPlan {
            primary_size: u8::MAX,
            secondary_size: u8::MAX,
            threshold: 509
        })
    );
    pattern.positive.primary_group_size = Some(0);
    assert!(NumberFormatPlan::new(&pattern, None, &numbers, None).is_none());
    pattern.positive.primary_group_size = Some(3);
    pattern.positive.secondary_group_size = Some(0);
    assert!(NumberFormatPlan::new(&pattern, None, &numbers, None).is_none());
    pattern.positive.secondary_group_size = None;
    numbers.minimum_grouping_digits = 0;
    assert!(NumberFormatPlan::new(&pattern, None, &numbers, None).is_none());
    pattern.positive.primary_group_size = None;
    let plan = NumberFormatPlan::new(&pattern, None, &numbers, None).unwrap();
    assert!(plan.grouping.is_none());
    assert!(plan.scientific.is_none());
    assert!(plan.padding.is_none());
    assert!(!plan.decimal_separator_always);
}

#[test]
fn all_reachable_pinned_number_percent_and_currency_patterns_have_shared_plans() {
    let mut seen = std::collections::BTreeSet::new();
    for locale in linguini_cldr::locale_resolution_candidates() {
        let Some(numbers) = compiled_number_formatting(locale) else {
            continue;
        };
        if !seen.insert(numbers.locale) {
            continue;
        }
        for pattern in [
            numbers.decimal_pattern,
            numbers.percent_pattern,
            numbers.scientific_pattern,
        ] {
            assert!(
                NumberFormatPlan::new(&pattern, None, &numbers, None).is_some(),
                "{locale}"
            );
        }
        for code in ["USD", "CHF", "JPY"] {
            for accounting in [false, true] {
                assert!(
                    NumberFormatPlan::parse_currency(locale, code, accounting).is_some(),
                    "{locale}/{code}/{accounting}"
                );
            }
        }
        let options = linguini_core::formatting::CurrencyOptions {
            code: linguini_core::formatting::CurrencyCode::parse("USD").unwrap(),
            accounting: false,
            display: linguini_core::formatting::CurrencyDisplay::Code,
            style: linguini_core::formatting::CurrencyStyle::CompactShort,
            usage: linguini_core::formatting::CurrencyUsage::Standard,
        };
        assert!(
            NumberFormatPlan::currency(locale, &options)
                .unwrap()
                .compact
                .is_some(),
            "{locale}"
        );
        let currency = compiled_currency_formatting(locale).unwrap();
        let symbols = NumberFormatData {
            decimal_symbol: currency.decimal_symbol,
            group_symbol: currency.group_symbol,
            ..numbers
        };
        let symbol = compiled_currency_symbol(locale, "USD").unwrap_or("USD");
        for pattern in [
            Some(currency.standard_pattern),
            currency.accounting_pattern,
            currency.standard_alpha_next_to_number.copied(),
            currency.accounting_alpha_next_to_number.copied(),
        ]
        .into_iter()
        .flatten()
        {
            assert!(
                NumberFormatPlan::new(&pattern, Some(symbol), &symbols, Some("0")).is_some(),
                "{locale}"
            );
        }
    }
    assert!(
        seen.len() > 500,
        "pinned resolution coverage unexpectedly shrank: {}",
        seen.len()
    );
}

#[test]
fn per_mille_reuses_percent_layout_without_replacing_quoted_literal_symbols() {
    let mut numbers = compiled_number_formatting("en").unwrap();
    numbers.percent_pattern.positive.prefix = NumberAffix::Literal("literal % ‰ ");
    numbers.percent_pattern.positive.suffix = NumberAffix::Parts(&[
        NumberAffixPart::Literal(" quoted% "),
        NumberAffixPart::PercentSymbol,
    ]);
    numbers.percent_sign = "PERCENT";
    numbers.per_mille_sign = "PERMILLE";
    let percent = NumberFormatPlan::number_for_data(numbers, NumberStyle::Percent).unwrap();
    let per_mille = NumberFormatPlan::number_for_data(numbers, NumberStyle::PerMille).unwrap();
    assert_eq!(percent.affixes.prefix, "literal % ‰ ");
    assert_eq!(percent.affixes.suffix, " quoted% PERCENT");
    assert_eq!(per_mille.affixes.prefix, "literal % ‰ ");
    assert_eq!(per_mille.affixes.suffix, " quoted% PERMILLE");
    assert_eq!(per_mille.affixes.negative_prefix, "-literal % ‰ ");
    assert_eq!(per_mille.affixes.negative_suffix, " quoted% PERMILLE");
    assert_eq!((percent.scale, percent.scale_shift), (100, 2));
    assert_eq!((per_mille.scale, per_mille.scale_shift), (1000, 3));
    assert_eq!(percent.grouping, per_mille.grouping);
    assert_eq!(percent.rounding, per_mille.rounding);
}

#[test]
fn every_pinned_numeric_record_resolves_both_scaling_symbols() {
    let mut locales = std::collections::BTreeSet::new();
    for locale in linguini_cldr::locale_resolution_candidates() {
        let Some(numbers) = compiled_number_formatting(locale) else {
            continue;
        };
        if !locales.insert(numbers.locale) {
            continue;
        }
        let percent = NumberFormatPlan::parse_number(locale, "percent").unwrap();
        let per_mille = NumberFormatPlan::parse_number(locale, "permille")
            .unwrap_or_else(|| panic!("{locale}"));
        assert_eq!((percent.scale, per_mille.scale), (100, 1000), "{locale}");
        assert!(
            !numbers.percent_sign.is_empty() && !numbers.per_mille_sign.is_empty(),
            "{locale}"
        );
        assert_eq!(percent.grouping, per_mille.grouping, "{locale}");
        assert_eq!(percent.rounding, per_mille.rounding, "{locale}");
    }
    assert_eq!(locales.len(), 766);
}

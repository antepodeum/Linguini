use super::{
    built_in_plural_rules, built_in_text_direction, compiled_currency_formatting,
    compiled_currency_fraction, compiled_date_formatting, compiled_number_formatting,
    compiled_plural_rules, CompiledPluralCategory, CompiledPluralRules, CLDR_DATA_MANIFEST_JSON,
};
use crate::PluralOperands;

fn always_matches(_: &PluralOperands) -> bool {
    true
}

fn matches_one(operands: &PluralOperands) -> bool {
    operands.i == 1 && operands.f == 0
}

#[test]
fn built_in_text_directions_are_generated_from_cldr_layout_data() {
    assert_eq!(built_in_text_direction("en"), Some("ltr"));
    assert_eq!(built_in_text_direction("ar"), Some("rtl"));
    assert_eq!(built_in_text_direction("ar-EG"), Some("rtl"));
}

#[test]
fn unknown_locale_does_not_silently_use_root_text_direction() {
    assert_eq!(built_in_text_direction("zz-ZZ"), None);
}

#[test]
fn compiled_cldr_data_falls_back_to_parent_locale_tags() {
    let portuguese = compiled_number_formatting("pt").expect("pt compiled");
    let brazil = compiled_number_formatting("pt-BR").expect("pt-BR falls back to pt");

    assert_eq!(brazil.decimal_symbol, portuguese.decimal_symbol);
    assert_eq!(brazil.group_symbol, portuguese.group_symbol);
    assert_eq!(
        compiled_plural_rules("pt-BR")
            .expect("pt-BR plural rules")
            .locale,
        "pt"
    );
    assert_eq!(
        built_in_text_direction("pt-BR"),
        built_in_text_direction("pt")
    );
}

#[test]
fn compiled_lookups_share_alias_likely_subtag_and_component_fallbacks() {
    assert_eq!(
        compiled_number_formatting("zh-TW")
            .expect("Traditional Chinese via likely script")
            .locale,
        "zh-Hant"
    );
    assert_eq!(
        compiled_number_formatting("iw-IL")
            .expect("deprecated Hebrew alias")
            .locale,
        "he"
    );
    assert_eq!(
        compiled_plural_rules("sh")
            .expect("Serbo-Croatian plural fallback")
            .locale,
        "sr"
    );
}

#[test]
fn compiled_plural_rules_need_no_runtime_json() {
    let english = compiled_plural_rules("en").expect("en compiled");
    let russian = compiled_plural_rules("ru").expect("ru compiled");

    assert_eq!(english.category_for("1").expect("en one"), "one");
    assert_eq!(english.category_for("2").expect("en other"), "other");
    assert_eq!(russian.category_for("1").expect("ru one"), "one");
    assert_eq!(russian.category_for("2").expect("ru few"), "few");
    assert_eq!(russian.category_for("5").expect("ru many"), "many");
    assert_eq!(russian.category_for("1.5").expect("ru other"), "other");
}

#[test]
fn category_lookup_preserves_operand_error_kind_and_position() {
    let rules = built_in_plural_rules("en").unwrap();
    let compiled = compiled_plural_rules("en").unwrap();
    for sample in ["", "  +-1", "3.1c", "18446744073709551616"] {
        let expected = PluralOperands::parse(sample).unwrap_err();
        assert_eq!(rules.category_for(sample).unwrap_err(), expected);
        assert_eq!(compiled.category_for(sample).unwrap_err(), expected);
    }
}

#[test]
fn compiled_predicates_preserve_exact_plural_operands() {
    let inputs = [
        "0",
        "1.0",
        "2.00",
        "1.001",
        "0.001c3",
        "1.00200c2",
        "9007199254740991",
        "9007199254740993",
        "9007199254741021",
        "18446744073709551615",
        "18446744073709551615.1",
        "1.18446744073709551615",
    ]
    .map(|input| PluralOperands::parse(input).unwrap());
    let samples: Vec<_> = (0..=200)
        .map(|integer| PluralOperands::parse(&integer.to_string()).unwrap())
        .chain(inputs)
        .collect();
    let mut checked = std::collections::BTreeSet::new();
    for locale in crate::locale_resolution_candidates() {
        let Some(compiled) = compiled_plural_rules(locale) else {
            continue;
        };
        if !checked.insert(compiled.locale) {
            continue;
        }
        let rules = built_in_plural_rules(compiled.locale).unwrap();
        for operands in &samples {
            assert_eq!(
                compiled.category_for_operands(operands),
                rules.category_for_operands(operands),
                "{} {operands:?}",
                compiled.locale
            );
        }
    }
    assert!(checked.contains("ar") && checked.contains("ru") && checked.len() > 200);
}

#[test]
fn explicit_categories_are_independent_of_other_category_order() {
    static CATEGORIES: &[CompiledPluralCategory] = &[
        CompiledPluralCategory {
            category: "other",
            matches: always_matches,
        },
        CompiledPluralCategory {
            category: "one",
            matches: matches_one,
        },
    ];
    let rules = CompiledPluralRules {
        locale: "test",
        categories: CATEGORIES,
    };

    assert_eq!(rules.category_for("1").expect("one"), "one");
    assert_eq!(rules.category_for("2").expect("other"), "other");
}

#[test]
fn compiled_plural_rules_come_from_checked_in_full_cldr_artifact() {
    let arabic = compiled_plural_rules("ar").expect("arabic generated from pinned CLDR artifact");

    assert_eq!(arabic.category_for("0").expect("ar zero"), "zero");
    assert_eq!(arabic.category_for("1").expect("ar one"), "one");
    assert_eq!(arabic.category_for("2").expect("ar two"), "two");
    assert_eq!(arabic.category_for("3").expect("ar few"), "few");
    assert_eq!(arabic.category_for("11").expect("ar many"), "many");
    assert_eq!(arabic.category_for("100").expect("ar other"), "other");
}

#[test]
fn checked_in_cldr_manifest_is_packaged_and_exposes_full_identity() {
    let manifest: serde_json::Value =
        serde_json::from_str(CLDR_DATA_MANIFEST_JSON).expect("valid CLDR manifest");

    assert_eq!(manifest["schema"], 1);
    assert_eq!(manifest["source"]["cldr_version"], "48.2.0");
    assert_eq!(
        manifest["source"]["commit"],
        "bb334e8d6250c9363e957e131bf7e6d08ec72f91"
    );
    assert_eq!(
        manifest["artifact"]["sha256"],
        "4da840dcc191437e8f50fcbd07819a50800e3c93c015e5fc540a4845b91fe59c"
    );
    assert_eq!(manifest["coverage"]["language_aliases"], 500);
    assert_eq!(manifest["coverage"]["parent_locales"], 199);
    assert_eq!(manifest["coverage"]["locale_rules"], 1);
    assert_eq!(manifest["coverage"]["likely_subtags"], 7_788);
    assert_eq!(manifest["coverage"]["extension_key_aliases"], 0);
    assert_eq!(manifest["coverage"]["extension_type_aliases"], 343);
    assert_eq!(manifest["coverage"]["time_zone_ids"], 601);
    assert_eq!(manifest["coverage"]["time_zone_city_tables"], 192);
    assert_eq!(manifest["coverage"]["time_zone_primary_regions"], 227);
    assert_eq!(manifest["coverage"]["time_zone_region_tables"], 308);
    assert_eq!(manifest["coverage"]["time_zone_metazone_periods"], 681);
    assert_eq!(manifest["coverage"]["time_zone_name_tables"], 243);
    assert_eq!(manifest["coverage"]["subdivision_aliases"], 147);
    assert_eq!(manifest["coverage"]["locale_candidates"], 9_082);
    assert_eq!(manifest["coverage"]["default_content_locales"], 355);
    assert_eq!(manifest["coverage"]["number_locales"], 766);
    assert_eq!(manifest["coverage"]["numbering_systems"], 78);
    assert_eq!(manifest["coverage"]["currency_fraction_rules"], 75);
    assert_eq!(manifest["coverage"]["date_locales"], 765);
    assert_eq!(manifest["coverage"]["calendar_locale_pairs"], 3825);
    assert_eq!(manifest["coverage"]["regular_week_regions"], 257);
    assert_eq!(manifest["coverage"]["regular_week_subdivisions"], 5_027);
    assert_eq!(manifest["coverage"]["deprecated_week_subdivisions"], 626);
    assert_eq!(manifest["coverage"]["unknown_week_subdivisions"], 257);
}

#[test]
fn built_in_plural_rule_sources_are_available_for_codegen_without_json() {
    let russian = built_in_plural_rules("ru").expect("ru built-in source rules");

    assert_eq!(russian.locale, "ru");
    assert!(russian
        .categories
        .iter()
        .any(|category| category.category == "one"));
    assert_eq!(russian.category_for("2").expect("ru few"), "few");
}

#[test]
fn compiled_formatting_data_is_typed_not_json() {
    let numbers = compiled_number_formatting("en").expect("numbers");
    let currency = compiled_currency_formatting("en").expect("currency");
    let dates = compiled_date_formatting("en").expect("dates");

    assert_eq!(numbers.decimal_symbol, ".");
    assert_eq!(numbers.numbering_system, "latn");
    assert_eq!(numbers.minimum_grouping_digits, 1);
    assert_eq!(
        compiled_number_formatting("es")
            .unwrap()
            .minimum_grouping_digits,
        2
    );
    assert_eq!(
        compiled_number_formatting("ee")
            .unwrap()
            .minimum_grouping_digits,
        3
    );
    assert_eq!(numbers.digits, "0123456789");
    assert_eq!(numbers.plus_sign, "+");
    assert_eq!(numbers.exponential_symbol, "E");
    assert_eq!(numbers.decimal_pattern.positive.primary_group_size, Some(3));
    assert_eq!(numbers.decimal_pattern.positive.max_fraction_digits, 3);
    assert_eq!(currency.decimal_symbol, numbers.decimal_symbol);
    assert_eq!(currency.group_symbol, numbers.group_symbol);
    let austrian = compiled_currency_formatting("de-AT").unwrap();
    assert_eq!(austrian.decimal_symbol, ",");
    assert_eq!(austrian.group_symbol, ".");
    let swiss_french = compiled_currency_formatting("fr-CH").unwrap();
    assert_eq!(swiss_french.decimal_symbol, ".");
    assert_eq!(swiss_french.group_symbol, "'");
    let accounting = currency.accounting_pattern.expect("accounting pattern");
    assert_eq!(accounting.positive.prefix, NumberAffix::CurrencySymbol);
    assert_eq!(accounting.positive.min_fraction_digits, 2);
    let accounting_negative = accounting.negative.expect("negative accounting pattern");
    assert_eq!(
        accounting_negative.prefix,
        NumberAffix::Parts(&[
            NumberAffixPart::Literal("("),
            NumberAffixPart::CurrencySymbol
        ])
    );
    assert_eq!(accounting_negative.suffix, NumberAffix::Literal(")"));
    assert_eq!(dates.time_formats.short, "h:mm\u{202f}a");
    assert_eq!(dates.months.wide[0], "January");
    assert_eq!(dates.weekdays.abbreviated[0], "Sun");

    let persian = compiled_number_formatting("fa").expect("Persian numbers");
    assert_eq!(persian.numbering_system, "arabext");
    assert_eq!(persian.digits, "۰۱۲۳۴۵۶۷۸۹");
    assert_eq!(persian.minus_sign, "\u{200e}−");
    assert_eq!(persian.plus_sign, "\u{200e}+");
    assert_eq!(persian.exponential_symbol, "×۱۰^");
    assert_eq!(persian.decimal_symbol, "٫");
    assert_eq!(
        compiled_date_formatting("fa")
            .expect("Persian dates")
            .digits,
        persian.digits
    );

    let bengali = compiled_number_formatting("bn").expect("Bengali numbers");
    assert_eq!(bengali.numbering_system, "beng");
    assert_eq!(bengali.digits, "০১২৩৪৫৬৭৮৯");
}

#[test]
fn compiled_currency_fractions_apply_overrides_and_defaults() {
    let jpy = compiled_currency_fraction("jpy").expect("JPY rules");
    assert_eq!(jpy.digits, 0);
    assert_eq!(jpy.rounding, 0);

    let kwd = compiled_currency_fraction("KWD").expect("KWD rules");
    assert_eq!(kwd.digits, 3);

    let clf = compiled_currency_fraction("CLF").expect("CLF rules");
    assert_eq!(clf.digits, 4);

    let chf = compiled_currency_fraction("CHF").expect("CHF rules");
    assert_eq!(chf.digits, 2);
    assert_eq!(chf.cash_digits, 2);
    assert_eq!(chf.cash_rounding, 5);

    let default = compiled_currency_fraction("USD").expect("default USD rules");
    assert_eq!(default.digits, 2);
    assert_eq!(default.rounding, 0);
    assert_eq!(default.cash_digits, 2);
    assert_eq!(default.cash_rounding, 0);

    assert_eq!(compiled_currency_fraction("US"), None);
    assert_eq!(compiled_currency_fraction("12$"), None);
}

#[test]
fn calendar_symbols_and_supplemental_rules_retain_pinned_context_and_boundaries() {
    use super::{
        compiled_calendar_formatting, compiled_day_period_rules, compiled_time_zone_formatting,
        compiled_week_data, japanese_era_starts,
    };
    let symbol = |locale, calendar, path| {
        compiled_calendar_formatting(locale, calendar)
            .unwrap()
            .symbol(path)
            .unwrap()
    };
    assert_eq!(symbol("ru", "gregory", "months.format.wide.1"), "января");
    assert_eq!(
        symbol("ru", "gregory", "months.stand-alone.wide.1"),
        "январь"
    );
    assert_eq!(symbol("ar", "gregory", "dayPeriods.format.wide.pm"), "م");
    assert_eq!(
        symbol("hi", "gregory", "dayPeriods.format.abbreviated.pm"),
        "pm"
    );
    assert_eq!(
        compiled_calendar_formatting("en", "gregory")
            .unwrap()
            .symbol("missing.symbol"),
        None
    );
    assert_eq!(symbol("th", "buddhist", "eras.eraAbbr.0"), "พ.ศ.");
    assert_eq!(symbol("zh-TW", "roc", "eras.eraAbbr.1"), "民國");
    assert_eq!(symbol("hi", "indian", "months.format.wide.1"), "चैत्र");
    assert_eq!(symbol("en", "indian", "eras.eraAbbr.0"), "Śaka");
    assert_eq!(symbol("ja", "japanese", "eras.eraAbbr.236"), "令和");
    assert_eq!(japanese_era_starts().last(), Some(&(236, 2019, 5, 1)));
    assert_eq!(
        compiled_week_data("en-US").unwrap(),
        super::WeekData {
            first_day: 0,
            min_days: 1
        }
    );
    assert_eq!(
        compiled_week_data("en-GB").unwrap(),
        super::WeekData {
            first_day: 1,
            min_days: 4
        }
    );
    let noon = compiled_day_period_rules("en-US")
        .unwrap()
        .iter()
        .find(|rule| rule.name == "noon")
        .unwrap();
    assert_eq!(noon.at, Some(720));
    for (locale, language) in [("zh-Hant", "zh"), ("zh-TW", "zh"), ("sr-Latn-RS", "sr")] {
        assert_eq!(
            compiled_day_period_rules(locale),
            compiled_day_period_rules(language),
            "{locale}"
        );
        assert!(compiled_day_period_rules(locale).is_some(), "{locale}");
    }
    assert_eq!(
        compiled_time_zone_formatting("fr").unwrap().gmt_format,
        "UTC{0}"
    );
    assert!(compiled_calendar_formatting("en", "unsupported").is_none());
    assert!(compiled_calendar_formatting("zz", "gregory").is_none());
    for calendar in ["gregory", "buddhist", "roc", "japanese", "indian"] {
        assert!(!compiled_calendar_formatting("en-GB", calendar)
            .unwrap()
            .skeletons
            .is_empty());
        assert!(compiled_calendar_formatting("haw", calendar).is_none());
    }
}

#[test]
fn currency_symbols_resolve_pinned_locale_data_without_host_intl() {
    for (locale, code, symbol) in [
        ("en", "CAD", "$"),
        ("en-US", "usd", "$"),
        ("fr", "USD", "$"),
        ("en", "CHF", "CHF"),
    ] {
        assert_eq!(
            super::compiled_currency_narrow_symbol(locale, code),
            Some(symbol)
        );
    }
    assert_eq!(super::compiled_currency_narrow_symbol("en", "ZZZ"), None);
    assert_eq!(super::compiled_currency_narrow_symbol("zz", "USD"), None);
    assert_eq!(super::compiled_currency_symbol("en-US", "USD"), Some("$"));
    assert_eq!(super::compiled_currency_symbol("en", "JPY"), Some("¥"));
    assert_eq!(super::compiled_currency_symbol("ru", "RUB"), Some("₽"));
    assert_eq!(super::compiled_currency_symbol("fr-CA", "CAD"), Some("$"));
    assert_eq!(super::compiled_currency_symbol("en", "ZZZ"), None);
}

#[test]
fn currency_unit_forms_resolve_names_and_layouts_independently() {
    use super::{compiled_currency_unit_forms, CurrencyUnitCount as Count};

    let english = compiled_currency_unit_forms("en-US", "usd").unwrap();
    assert_eq!(english.get(Count::One).1, Some("US dollar"));
    assert_eq!(english.get(Count::Other).1, Some("US dollars"));
    assert_eq!(english.get(Count::Few), english.get(Count::Other));
    let russian = compiled_currency_unit_forms("ru", "USD").unwrap();
    assert_eq!(russian.get(Count::Few).1, Some("доллара США"));
    assert_eq!(russian.get(Count::Many).1, Some("долларов США"));

    let romanian = compiled_currency_unit_forms("ro-MD", "USD").unwrap();
    assert_eq!(romanian.get(Count::One).0.separator, " ");
    assert_eq!(romanian.get(Count::Other).0.separator, " de ");
    let swahili = compiled_currency_unit_forms("sw-UG", "USD").unwrap();
    assert!(!swahili.get(Count::One).0.name_first);
    assert!(swahili.get(Count::Other).0.name_first);
    let canadian = compiled_currency_unit_forms("fr-CA", "USD").unwrap();
    assert_eq!(canadian.get(Count::Other).0.separator, "\u{a0}");
    let unknown = compiled_currency_unit_forms("en", "ZZZ").unwrap();
    assert_eq!(unknown.get(Count::One).1, None);
    assert_eq!(unknown.get(Count::Other).0.separator, " ");
}

#[test]
fn compact_decimal_patterns_keep_sentinels_exact_counts_and_negative_affixes() {
    use super::{compiled_compact_number_formats, CompactCount, CompactPattern};
    use crate::CardinalCategory;

    let japanese = compiled_compact_number_formats("ja-JP").unwrap();
    assert_eq!(japanese.short[0].divisor_exponent, 0);
    assert_eq!(japanese.short[0].forms[0].1, CompactPattern::Decimal);
    assert_eq!(japanese.short[1].divisor_exponent, 4);
    let french = compiled_compact_number_formats("fr-FR").unwrap();
    assert_eq!(french.long[0].divisor_exponent, 3);
    assert!(french.long[0].forms.contains(&(
        CompactCount::ExactOne,
        CompactPattern::Literal {
            positive: "mille",
            negative: "-mille"
        },
    )));
    let swahili = compiled_compact_number_formats("sw-CD").unwrap();
    assert!(swahili.short[0].forms.contains(&(
        CompactCount::Cardinal(CardinalCategory::Other),
        CompactPattern::Scaled {
            prefix: "elfu\u{a0}",
            suffix: "",
            negative_prefix: "elfu\u{a0}-",
            negative_suffix: "",
        },
    )));
    let kenya = compiled_compact_number_formats("sw-KE").unwrap();
    assert!(kenya.short[0].forms.contains(&(
        CompactCount::Cardinal(CardinalCategory::Other),
        CompactPattern::Scaled {
            prefix: "elfu\u{a0}",
            suffix: "",
            negative_prefix: "-elfu\u{a0}",
            negative_suffix: "",
        },
    )));
}
use super::{NumberAffix, NumberAffixPart};

#[test]
fn formatting_record_lookups_fit_a_small_stack() {
    std::thread::Builder::new()
        .name("cldr-formatting-small-stack".into())
        .stack_size(256 * 1024)
        .spawn(|| {
            let mut locales = std::collections::BTreeSet::new();
            for locale in crate::locale_resolution_candidates() {
                let Some(numbers) = std::hint::black_box(compiled_number_formatting(locale)) else {
                    continue;
                };
                locales.insert(numbers.locale);
                assert!(
                    std::hint::black_box(compiled_currency_formatting(locale)).is_some(),
                    "{locale}"
                );
                std::hint::black_box(compiled_date_formatting(locale));
                for calendar in ["gregory", "buddhist", "roc", "japanese", "indian"] {
                    if let Some(data) =
                        std::hint::black_box(crate::compiled_calendar_formatting(locale, calendar))
                    {
                        assert_eq!(data.calendar, calendar, "{locale}");
                    }
                }
            }
            assert!(
                locales.len() > 500,
                "formatting locale coverage unexpectedly shrank"
            );
        })
        .expect("small-stack formatting thread")
        .join()
        .expect("small-stack formatting lookups");
}

#[test]
fn currency_completion_catalogue_reuses_pinned_symbols() {
    let codes = super::compiled_currency_codes().collect::<Vec<_>>();
    assert!(codes.windows(2).all(|pair| pair[0] < pair[1]));
    assert!(codes
        .iter()
        .all(|code| code.len() == 3 && code.bytes().all(|byte| byte.is_ascii_uppercase())));
    for code in ["EUR", "USD", "RUB", "GBP", "CHF", "JPY"] {
        assert!(codes.contains(&code));
        assert!(super::compiled_currency_symbol("en", code).is_some());
    }
}

#[test]
fn short_currency_layouts_preserve_alternates_and_explicit_sign_positions() {
    use super::{compiled_compact_currency_formats as formats, CompactCurrencyPattern::*};
    let english = formats("en-US").unwrap();
    let Scaled {
        base,
        alpha: Some(alpha),
    } = english[0].forms[0].1
    else {
        panic!()
    };
    assert_eq!(base.prefix, NumberAffix::CurrencySymbol);
    assert_eq!(
        alpha.prefix,
        NumberAffix::Parts(&[
            NumberAffixPart::CurrencySymbol,
            NumberAffixPart::Literal("\u{a0}")
        ])
    );
    assert_eq!(formats("ja").unwrap()[0].forms[0].1, Standard);
    let Scaled { base, .. } = formats("sw-CD").unwrap()[0].forms[0].1 else {
        panic!()
    };
    assert_eq!(
        base.negative.unwrap().0,
        NumberAffix::Parts(&[
            NumberAffixPart::CurrencySymbol,
            NumberAffixPart::Literal("\u{a0}elfu\u{a0}-")
        ])
    );
    let Scaled { base, .. } = formats("ar-EG").unwrap()[0].forms[0].1 else {
        panic!()
    };
    assert_eq!(base.prefix, NumberAffix::Literal("\u{200f}"));
}

#[test]
fn short_zone_ids_preserve_iana_spelling_and_aliases() {
    for (name, expected) in [
        ("America/New_York", "usnyc"),
        ("US/Eastern", "usnyc"),
        ("Asia/Calcutta", "inccu"),
        ("Asia/Kolkata", "inccu"),
        ("Etc/GMT+5", "utcw05"),
        ("UTC", "utc"),
        ("Etc/UTC", "utc"),
    ] {
        assert_eq!(super::compiled_time_zone_id(name), Some(expected), "{name}");
    }
    assert_eq!(super::compiled_time_zone_id("America/New-York"), None);
    assert_eq!(super::compiled_time_zone_id("Unknown/Zone"), None);
}

#[test]
fn zone_cities_share_aliases_and_preserve_localized_or_derived_names() {
    for (locale, name, expected) in [
        ("en", "US/Eastern", "New York"),
        ("ru-RU", "America/New_York", "Нью-Йорк"),
        ("en", "Asia/Calcutta", "Kolkata"),
        ("fr", "Asia/Kolkata", "Calcutta"),
        ("en", "Europe/Kiev", "Kyiv"),
        ("ja", "Europe/Kyiv", "キーウ"),
        ("en", "America/Argentina/Buenos_Aires", "Buenos Aires"),
        ("zh-TW", "UTC", "未知城市"),
        ("fr", "Etc/GMT+5", "lieu inconnu"),
        ("en", "Etc/Unknown", "Unknown Location"),
    ] {
        assert_eq!(
            super::compiled_time_zone_city(locale, name),
            Some(expected),
            "{locale} {name}"
        );
    }
    assert_eq!(super::compiled_time_zone_city("en", "Unknown/Zone"), None);
}

#[test]
fn generic_zone_locations_select_primary_regions_or_cities() {
    for (locale, name, expected) in [
        ("en", "Europe/Paris", "France Time"),
        ("fr", "Asia/Calcutta", "heure : Inde"),
        ("en", "Europe/Berlin", "Germany Time"),
        ("en", "Europe/Busingen", "Büsingen Time"),
        ("en", "Europe/London", "UK Time"),
        ("en", "Europe/Kyiv", "Ukraine Time"),
        ("ru", "US/Eastern", "Нью-Йорк"),
        ("en", "Antarctica/Troll", "Troll Station Time"),
        ("en", "America/Argentina/Buenos_Aires", "Buenos Aires Time"),
    ] {
        assert_eq!(
            super::compiled_time_zone_location(locale, name).as_deref(),
            Some(expected),
            "{locale} {name}"
        );
    }
    for name in ["UTC", "Etc/GMT+5", "Unknown/Zone"] {
        assert_eq!(super::compiled_time_zone_location("en", name), None);
    }
}

#[test]
fn zone_names_follow_metazone_boundaries_and_seasonal_overrides() {
    use super::{compiled_time_zone_names, ZoneNameKind::*, ZoneNameWidth::*};

    let bay = compiled_time_zone_names("en-US", "America/Cambridge_Bay").unwrap();
    let before = bay.period_at(941_356_799);
    let after = bay.period_at(941_356_800);
    assert_eq!(bay.name(before, Short, Standard), Some("MST"));
    assert_eq!(bay.name(after, Short, Standard), Some("CST"));
    assert_eq!(bay.name(after, Long, Generic), Some("Central Time"));

    let dublin = compiled_time_zone_names("en", "Europe/Dublin").unwrap();
    let period = dublin.period_at(57_722_400).unwrap();
    assert!(period.is_daylight(3600, false));
    assert!(!period.is_daylight(0, true));
    assert_eq!(
        dublin.name(Some(period), Long, Daylight),
        Some("Irish Standard Time")
    );
    assert_eq!(
        dublin.name(Some(period), Long, Standard),
        Some("Greenwich Mean Time")
    );

    let eastern = compiled_time_zone_names("en", "US/Eastern").unwrap();
    assert_eq!(
        eastern.name(eastern.period_at(0), Short, Daylight),
        Some("EDT")
    );
    assert!(compiled_time_zone_names("en", "Unknown/Zone").is_none());
}

#[test]
fn generic_zone_comparisons_select_region_aliases_and_partial_location_patterns() {
    use super::compiled_time_zone_names;
    for (locale, zone, reference, expected) in [
        (
            "en",
            "America/Tijuana",
            Some("America/Los_Angeles"),
            "X (Mexico)",
        ),
        (
            "en-CA",
            "Mexico/BajaNorte",
            Some("America/Vancouver"),
            "X (Mexico)",
        ),
        ("en-MX", "America/Tijuana", None, "X (Mexico)"),
        ("en-u-rg-cazzzz", "America/Vancouver", None, "X (Canada)"),
        (
            "en",
            "America/Detroit",
            Some("America/New_York"),
            "X (Detroit)",
        ),
        ("de", "Europe/Berlin", None, "X (Deutschland)"),
        (
            "en-XK",
            "Europe/Berlin",
            Some("Europe/Belgrade"),
            "X (Germany)",
        ),
        ("lv", "Europe/Berlin", Some("Europe/Paris"), "Vācija (X)"),
        ("ja", "Europe/Berlin", Some("Europe/Paris"), "X（ドイツ）"),
    ] {
        let names = compiled_time_zone_names(locale, zone).unwrap();
        let period = names.period_at(1_730_000_000).unwrap();
        assert_eq!(names.comparison_zone(period), reference, "{locale} {zone}");
        assert_eq!(
            names.partial_location(period, "X"),
            expected,
            "{locale} {zone}"
        );
    }
}

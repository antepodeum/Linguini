use super::*;

#[test]
fn indian_calendar_matches_icu_in_previews_and_generated_messages() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/codegen/date-indian.json"
    )))
    .unwrap();
    assert_date_formatter_corpus(
        &corpus,
        &[
            "GyMd",
            "MMMMW",
            "yw",
            "yQQQ",
            "uuuu",
            "rrrr",
            "G",
            "MMM",
            "F",
            "DDD",
            "Y",
            "ww",
            "W",
            "d",
            "GyyyyMMdd",
        ],
    );
}

#[test]
fn closest_quarter_layouts_match_icu_across_contexts_and_calendars() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/codegen/date-quarter-layouts.json"
    )))
    .unwrap();
    assert_date_formatter_corpus(
        &corpus,
        &[
            "yQ", "yQQ", "yq", "yqq", "yqqq", "yqqqq", "yyyyQQ", "YQ", "YYQQ", "yQHm", "yQQHm",
        ],
    );
}

#[test]
fn calendar_components_use_locale_layouts_and_requested_field_semantics() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/codegen/date-calendar-components.json"
    )))
    .unwrap();
    assert_date_formatter_corpus(
        &corpus,
        &[
            "G", "GG", "GGG", "GGGG", "GGGGG", "a", "aa", "aaa", "aaaa", "aaaaa", "b", "bb", "bbb",
            "bbbb", "bbbbb", "B", "BB", "BBB", "BBBB", "BBBBB", "AXXX", "Azzzz", "aXXX", "bXXX",
            "Y", "YY", "YYYY", "YMd", "YMMMd", "YYYYMMdd", "YYYYMd",
        ],
    );
}

#[test]
fn fractional_components_match_icu_with_and_without_clock_fields() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/codegen/date-fraction-components.json"
    )))
    .unwrap();
    assert_date_formatter_corpus(
        &corpus,
        &[
            "S", "SS", "SSS", "SSSSS", "mSSS", "HmSS", "HmSSS", "hmSSS", "jmSSS", "yMdSSS",
            "SSSXXX", "HmSSSXXX",
        ],
    );
}

#[test]
fn clock_day_periods_share_native_and_generated_skeleton_patterns() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/codegen/date-day-period-skeletons.json"
    )))
    .unwrap();
    assert_date_formatter_corpus(
        &corpus,
        &[
            "ah", "bh", "bbbbbh", "bbhm", "Bh", "Bhm", "BBBBhm", "bhmsSSS", "BhmsSSS", "aH", "BHm",
            "yMdBhm",
        ],
    );
}

#[test]
fn zone_identifiers_match_icu_across_date_fields_and_source_paths() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/codegen/date-zone-identifiers.json"
    )))
    .unwrap();
    assert_date_formatter_corpus(
        &corpus,
        &[
            "V",
            "VV",
            "VVV",
            "HmV",
            "HmVV",
            "HmVVV",
            "yMdHmVV",
            "yMdHmVVV",
            "VVVV",
            "HmVVVV",
            "yMdHmVVVV",
        ],
    );
}

#[test]
fn localized_zone_names_match_icu_across_date_fields_and_source_paths() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/codegen/date-zone-names.json"
    )))
    .unwrap();
    assert_date_formatter_corpus(
        &corpus,
        &[
            "z",
            "zz",
            "zzz",
            "zzzz",
            "v",
            "vvvv",
            "Hmz",
            "Hmszzzz",
            "Hmv",
            "yMdHmvvvv",
            "Hmzzzz",
            "Hmvvvv",
        ],
    );
}

#[test]
fn generic_zone_names_disambiguate_only_when_regional_clocks_disagree() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/codegen/date-zone-qualified.json"
    )))
    .unwrap();
    assert_date_formatter_corpus(&corpus, &["v", "vvvv", "Hmvvvv"]);
}

#[test]
fn named_zones_match_icu_across_date_fields_and_source_paths() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/codegen/date-named-zones.json"
    )))
    .unwrap();
    assert_date_formatter_corpus(&corpus, &["Hms", "yMd", "XXXXX", "OOOO", "A", "g", "w"]);
}

#[test]
fn preferred_clocks_share_native_and_generated_skeleton_patterns() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/codegen/date-preferred-clock-skeletons.json"
    )))
    .unwrap();
    assert_date_formatter_corpus(
        &corpus,
        &[
            "j", "jj", "jm", "jjjm", "jjjjjjm", "Jm", "JJm", "Cm", "CCCm", "yMdjm", "jmsSSS",
        ],
    );
}

mod ordinal_fixture {
    include!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/support/date_day_of_year.rs"
    ));
}

#[test]
fn appended_date_fields_share_native_and_generated_skeleton_patterns() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/codegen/date-appended-fields.json"
    )))
    .unwrap();
    assert_date_formatter_corpus(
        &corpus,
        &[
            "yMdQ",
            "yMdQQQQ",
            "yMdw",
            "yMw",
            "Qd",
            "wEd",
            "yMdQHm",
            "Hs",
            "hs",
            "yLLL",
            "Ldd",
            "Km",
            "km",
            "yMdQw",
            "yMdQQQQwHm",
        ],
    );
}

pub(super) fn assert_date_formatter_corpus(corpus: &serde_json::Value, skeletons: &[&str]) {
    let records = corpus["cases"].as_array().unwrap();
    let empty = IrModule::default();
    for case in records {
        let renderer = Renderer::new(&empty, &empty, case["locale"].as_str().unwrap());
        let args = if let Some(arguments) = case["arguments"].as_object() {
            arguments
                .iter()
                .map(|(name, value)| IrFormatterArgument {
                    name: name.clone(),
                    value: value.as_str().unwrap().into(),
                })
                .collect::<Vec<_>>()
        } else {
            vec![IrFormatterArgument {
                name: "skeleton".into(),
                value: case["skeleton"].as_str().unwrap().into(),
            }]
        };
        for sample in case["samples"].as_array().unwrap() {
            assert_eq!(
                renderer
                    .format_date(&SampleValue::Number(sample["input"].to_string()), &args)
                    .unwrap(),
                sample["expected"].as_str().unwrap(),
                "{case}"
            );
        }
    }
    let locales = records
        .iter()
        .map(|case| case["locale"].as_str().unwrap())
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .collect::<Vec<_>>();
    let policies = records
        .iter()
        .map(|case| {
            (
                case["arguments"]["calendar"].as_str(),
                case["arguments"]["time_zone"].as_str(),
            )
        })
        .collect::<std::collections::BTreeSet<_>>();
    for (calendar, time_zone) in policies {
        for &skeleton in skeletons {
            if !records.iter().any(|case| {
                case["arguments"]["calendar"].as_str() == calendar
                    && case["arguments"]["time_zone"].as_str() == time_zone
                    && case["skeleton"]
                        .as_str()
                        .or_else(|| case["arguments"]["skeleton"].as_str())
                        == Some(skeleton)
            }) {
                continue;
            }
            let schema_source = concat!(
                "type Stamp = Date @date(skeleton = \"$SKELETON\")\ntype Alias = Stamp\n",
                "enum Mode { receipt }\n",
                "sample0(value: Alias)\nsample1(value: Date)\nsample2(value: Date)\n",
                "sample3(value: Date)\nsample4(value: Date, mode: Mode)\nsample5(value: Stamp)\n"
            )
            .replace("$SKELETON", skeleton);
            let locale_source = concat!(
            "fn Echo(value: String) { _ => {value} }\n",
            "impl Mode { receipt { form label(value: Date) { _ => {value @date(skeleton = \"$SKELETON\")} } } }\n",
            "sample0 = {value}\nsample1 = {value @date(skeleton = \"$SKELETON\")}\n",
            "sample2 = {Echo(value @date(skeleton = \"$SKELETON\"))}\n",
            "sample3 = {fn(copy: value @date(skeleton = \"$SKELETON\")) { _ => {copy} }}\n",
            "sample4 = {mode.label(value)}\nsample5 = {fn(copy: value) { _ => {copy} }}\n"
        ).replace("$SKELETON",skeleton);
            let options = [("calendar", calendar), ("time_zone", time_zone)]
                .into_iter()
                .filter_map(|(name, value)| value.map(|value| format!("{name} = {value:?}, ")))
                .collect::<String>();
            let prefix = format!("@date({options}");
            let schema_source = schema_source.replace("@date(", &prefix);
            let locale_source = locale_source.replace("@date(", &prefix);
            let schema = lower_schema(&parse_schema(&schema_source).unwrap());
            let module = lower_locale(&parse_locale(&locale_source).unwrap());
            let mut cases = Vec::new();
            for case in records.iter().filter(|case| {
                (case["skeleton"]
                    .as_str()
                    .or_else(|| case["arguments"]["skeleton"].as_str())
                    == Some(skeleton))
                    && case["arguments"]["calendar"].as_str() == calendar
                    && case["arguments"]["time_zone"].as_str() == time_zone
            }) {
                let locale = case["locale"].as_str().unwrap();
                let renderer = Renderer::new(&schema, &module, locale);
                for sample in case["samples"].as_array().unwrap() {
                    for index in 0..6 {
                        let mut args = BTreeMap::from([(
                            "value".into(),
                            SampleValue::Number(sample["input"].to_string()),
                        )]);
                        if index == 4 {
                            args.insert("mode".into(), SampleValue::String("receipt".into()));
                        }
                        assert_eq!(
                            renderer
                                .render_message(&format!("sample{index}"), &args)
                                .unwrap(),
                            sample["expected"].as_str().unwrap(),
                            "{locale}/{skeleton}/{index}/{}",
                            sample["iso"]
                        );
                        cases.push(serde_json::json!({"locale":locale,"index":index,
                        "args":if index==4 {serde_json::json!([sample["input"],"receipt"])}else{serde_json::json!([sample["input"]])},
                        "expected":sample["expected"]}));
                    }
                }
            }
            parity::assert_generated_samples(&schema_source, &locale_source, &locales, &cases);
        }
    }
}

#[test]
fn numeric_weekdays_share_native_and_generated_source_semantics() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/codegen/date-weekdays.json"
    )))
    .unwrap();
    assert_date_formatter_corpus(&corpus, &["e", "ee", "c", "cc"]);
}

#[test]
fn weekday_in_month_shares_native_and_generated_source_semantics() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/codegen/date-weekday-in-month.json"
    )))
    .unwrap();
    assert_date_formatter_corpus(&corpus, &["F"]);
}

#[test]
fn day_of_year_shares_native_and_generated_source_semantics() {
    let corpus = ordinal_fixture::day_of_year_corpus();
    assert_date_formatter_corpus(&corpus, &["D", "DD", "DDD"]);
}

#[test]
fn julian_dates_use_the_local_day_position_and_preserve_the_day_number() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/codegen/date-julian-layouts.json"
    )))
    .unwrap();
    assert_date_formatter_corpus(
        &corpus,
        &[
            "Mg",
            "yMg",
            "yMMMg",
            "yMEg",
            "yyyyMMggggggggg",
            "yg",
            "yMgHm",
            "YMg",
        ],
    );
}

#[test]
fn julian_day_matches_icu_in_native_and_generated_messages() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/codegen/date-julian-day.json"
    )))
    .unwrap();
    assert_date_formatter_corpus(&corpus, &["g", "ggggggggg"]);
}

#[test]
fn milliseconds_of_day_match_icu_in_native_and_generated_messages() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/codegen/date-milliseconds-of-day.json"
    )))
    .unwrap();
    assert_date_formatter_corpus(&corpus, &["A", "AAAAAAAA"]);
}

#[test]
fn extended_year_matches_icu_in_native_and_generated_messages() {
    let mut corpus: serde_json::Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/codegen/date-extended-year.json"
    )))
    .unwrap();
    assert_date_formatter_corpus(&corpus, &["u", "uu", "uuuu"]);
    for case in corpus["cases"].as_array_mut().unwrap() {
        let skeleton = case["arguments"]["skeleton"].as_str().unwrap();
        case["arguments"]["skeleton"] = "r".repeat(skeleton.len()).into();
    }
    assert_date_formatter_corpus(&corpus, &["r", "rr", "rrrr"]);
}

#[test]
fn numeric_week_fields_share_native_and_generated_source_semantics() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/codegen/date-week-numbers.json"
    )))
    .unwrap();
    assert_date_formatter_corpus(&corpus, &["w", "ww", "W"]);
}

#[test]
fn appended_week_families_share_native_and_generated_source_semantics() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/codegen/date-week-appends.json"
    )))
    .unwrap();
    assert_date_formatter_corpus(&corpus, &["yw", "MMMMW"]);
}

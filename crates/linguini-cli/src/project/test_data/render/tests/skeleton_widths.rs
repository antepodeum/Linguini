use super::*;

#[test]
fn date_skeleton_widths_preserve_icu_results_and_source_formatter_paths() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/codegen/date-skeleton-widths.json"
    )))
    .unwrap();
    date_corpus::assert_date_formatter_corpus(&corpus, &["yyyyMMdd", "yMMMMd", "HHmm"]);
}

#[test]
fn weekday_names_keep_the_locales_pattern_context() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/codegen/date-weekday-names.json"
    )))
    .unwrap();
    date_corpus::assert_date_formatter_corpus(
        &corpus,
        &[
            "EE",
            "eee",
            "eeee",
            "ccccc",
            "cccccc",
            "yMdeeee",
            "yMdcccc",
            "cccMMMd",
            "yMMMdccccHm",
        ],
    );
}

#[test]
fn date_time_composition_preserves_icu_results_and_source_formatter_paths() {
    let mut corpus: serde_json::Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/codegen/date-skeleton-composition.json"
    )))
    .unwrap();
    // ICU's optional midnight and UTC generic-name policies differ from our
    // existing CLDR contract; their patterns are verified in the emitter test.
    corpus["cases"]
        .as_array_mut()
        .unwrap()
        .retain(|case| case["pattern_only"] != true);
    date_corpus::assert_date_formatter_corpus(
        &corpus,
        &["yMMMMdhm", "yyyyMMddHHmm", "yMMMMEEEEdhm"],
    );
}

#[test]
fn fractional_seconds_preserve_icu_results_and_source_formatter_paths() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/codegen/date-skeleton-fractions.json"
    )))
    .unwrap();
    date_corpus::assert_date_formatter_corpus(
        &corpus,
        &["HmsSSS", "mmssSSSSS", "yyyyMMddHHmmssSSSSS"],
    );
}

#[test]
fn solar_calendars_preserve_icu_results_and_source_formatter_paths() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/codegen/date-calendars.json"
    )))
    .unwrap();
    date_corpus::assert_date_formatter_corpus(&corpus, &["Gy", "GyyyyMMdd", "GyyyyMMddHmsSSS"]);
}

#[test]
fn japanese_calendars_preserve_icu_results_and_source_formatter_paths() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/codegen/date-japanese.json"
    )))
    .unwrap();
    date_corpus::assert_date_formatter_corpus(&corpus, &["Gy", "GyyyyMMdd"]);
}

#[test]
fn iso_calendars_preserve_icu_results_and_source_formatter_paths() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/codegen/date-iso.json"
    )))
    .unwrap();
    date_corpus::assert_date_formatter_corpus(
        &corpus,
        &["yMMM", "yyyyMMdd", "yyyyMMddHmsSSS", "yw", "MMMMW"],
    );
}

#[test]
fn fixed_offsets_preserve_icu_results_and_six_source_formatter_paths() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/codegen/date-offsets.json"
    )))
    .unwrap();
    date_corpus::assert_date_formatter_corpus(&corpus, &["Hm", "GyyyyMMdd", "yMMM", "yw", "MMMMW"]);
}

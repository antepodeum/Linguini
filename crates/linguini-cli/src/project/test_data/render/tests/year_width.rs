use super::*;

#[test]
fn date_year_widths_preserve_icu_results_and_source_formatter_paths() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/codegen/date-year-widths.json"
    )))
    .unwrap();
    date_corpus::assert_date_formatter_corpus(&corpus, &["yyMd", "yyyyMMMd", "yyyyyyQQQQ"]);
}

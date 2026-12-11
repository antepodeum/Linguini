use super::*;

#[test]
fn compact_decimal_patterns_match_the_icu_corpus() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/codegen/compact-decimal.json"
    )))
    .unwrap();
    check_compact(
        &corpus,
        &[
            ("short", "@number(style = compactShort)"),
            ("long", "@number(style = compactLong)"),
        ],
    );
}

#[test]
fn compact_currency_patterns_match_the_icu_corpus() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/codegen/compact-currency.json"
    )))
    .unwrap();
    check_compact(
        &corpus,
        &[
            ("symbol", "@currency(code = USD, style = compactShort)"),
            (
                "code",
                "@currency(code = USD, display = code, style = compactShort)",
            ),
            (
                "narrow",
                "@currency(code = CAD, display = narrowSymbol, style = compactShort)",
            ),
            ("yen", "@currency(code = JPY, style = compactShort)"),
            (
                "accounting",
                "@currency(code = USD, accounting = true, style = compactShort)",
            ),
        ],
    );
}

fn check_compact(corpus: &serde_json::Value, styles: &[(&str, &str)]) {
    let mut differences = Vec::new();
    for &(style, annotation) in styles {
        let schema_source = format!(
            "type Compact = Decimal {annotation}\ntype Alias = Compact\n\
             sample0(value: Alias)\nsample1(value: Decimal)\nsample2(value: Decimal)\n"
        );
        let locale_source = concat!(
            "fn Echo(value: String) { _ => {value} }\n",
            "sample0 = {value}\nsample1 = {Echo(value $FORMAT)}\n",
            "sample2 = {fn(copy: value $FORMAT) { _ => {copy} }}\n",
        )
        .replace("$FORMAT", annotation);
        let schema = lower_schema(&parse_schema(&schema_source).unwrap());
        let module = lower_locale(&parse_locale(&locale_source).unwrap());
        let mut locales = Vec::new();
        let mut cases = Vec::new();
        for case in corpus["cases"].as_array().unwrap() {
            if case["style"] != style {
                continue;
            }
            let locale = case["locale"].as_str().unwrap();
            locales.push(locale);
            let renderer = Renderer::new(&schema, &module, locale);
            for sample in case["samples"].as_array().unwrap() {
                let expected = sample["expected"].as_str().unwrap();
                let input = sample["input"].as_str().unwrap();
                let args = BTreeMap::from([("value".into(), SampleValue::String(input.into()))]);
                for index in 0..3 {
                    let rendered = renderer
                        .render_message(&format!("sample{index}"), &args)
                        .unwrap();
                    if rendered != expected {
                        differences.push(format!(
                            "{locale}/{style}/{index}/{input} expected {expected:?}, got {rendered:?}"
                        ));
                    }
                    cases.push(serde_json::json!({
                        "locale": locale,
                        "index": index,
                        "args": [input],
                        "expected": expected,
                    }));
                }
            }
        }
        assert!(!cases.is_empty(), "missing samples for {style}");
        if differences.is_empty() {
            parity::assert_generated_samples(&schema_source, &locale_source, &locales, &cases);
        }
    }
    assert!(differences.is_empty(), "{}", differences.join("\n"));
}

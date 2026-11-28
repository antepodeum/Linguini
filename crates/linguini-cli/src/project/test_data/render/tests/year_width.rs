use super::*;

#[test]
fn date_year_widths_preserve_icu_results_and_source_formatter_paths() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/codegen/date-year-widths.json"
    )))
    .unwrap();
    let records = corpus["cases"].as_array().unwrap();
    let empty = IrModule::default();
    for case in records {
        let renderer = Renderer::new(&empty, &empty, case["locale"].as_str().unwrap());
        let args = [IrFormatterArgument {
            name: "skeleton".into(),
            value: case["skeleton"].as_str().unwrap().into(),
        }];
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
    for skeleton in ["yyMd", "yyyyMMMd", "yyyyyyQQQQ"] {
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
        let schema = lower_schema(&parse_schema(&schema_source).unwrap());
        let module = lower_locale(&parse_locale(&locale_source).unwrap());
        let mut cases = Vec::new();
        for case in records.iter().filter(|case| case["skeleton"] == skeleton) {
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

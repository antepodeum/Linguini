use super::*;

#[test]
fn currency_usage_preserves_pinned_precision_rounding_and_source_paths() {
    let mut corpus: serde_json::Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/codegen/currency-usage.json"
    )))
    .unwrap();
    let narrow: serde_json::Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/codegen/currency-narrow.json"
    )))
    .unwrap();
    corpus["cases"]
        .as_array_mut()
        .unwrap()
        .extend(narrow["cases"].as_array().unwrap().iter().cloned());
    let records = corpus["cases"].as_array().unwrap();
    let empty = IrModule::default();
    for case in records {
        let renderer = Renderer::new(&empty, &empty, case["locale"].as_str().unwrap());
        let arguments = case["arguments"]
            .as_object()
            .unwrap()
            .iter()
            .map(|(name, value)| IrFormatterArgument {
                name: name.clone(),
                value: value.as_str().unwrap().into(),
            })
            .collect::<Vec<_>>();
        for sample in case["samples"].as_array().unwrap() {
            assert_eq!(
                renderer
                    .format_currency(sample["input"].as_str().unwrap(), &arguments)
                    .unwrap(),
                sample["expected"].as_str().unwrap(),
                "{case}"
            );
        }
    }
    for (code, display) in [
        ("CHF", "code"),
        ("DKK", "code"),
        ("CAD", "narrowSymbol"),
        ("USD", "narrowSymbol"),
        ("JPY", "narrowSymbol"),
    ] {
        let options = format!(
            "code = {code:?}, usage = \"cash\", accounting = \"true\", display = {display:?}"
        );
        let schema_source = format!("type Money = Decimal @currency({options})\ntype Amount = Money\nenum Mode {{ receipt }}\nsample0(value: Amount)\nsample1(value: Decimal)\nsample2(value: Decimal)\nsample3(value: Decimal)\nsample4(value: Decimal, mode: Mode)\nsample5(value: Money)\n");
        let locale_source = format!("fn Echo(value: String) {{ _ => {{value}} }}\nimpl Mode {{ receipt {{ form label(value: Decimal) {{ _ => {{value @currency({options})}} }} }} }}\nsample0 = {{value}}\nsample1 = {{value @currency({options})}}\nsample2 = {{Echo(value @currency({options}))}}\nsample3 = {{fn(copy: value @currency({options})) {{ _ => {{copy}} }} }}\nsample4 = {{mode.label(value)}}\nsample5 = {{fn(copy: value) {{ _ => {{copy}} }} }}\n");
        let schema = lower_schema(&parse_schema(&schema_source).unwrap());
        let module = lower_locale(&parse_locale(&locale_source).unwrap());
        let selected = records
            .iter()
            .filter(|case| {
                case["arguments"]["code"] == code
                    && case["arguments"]["usage"] == "cash"
                    && case["arguments"]["display"] == display
                    && case["arguments"]["accounting"] == "true"
            })
            .collect::<Vec<_>>();
        let locales = selected
            .iter()
            .map(|case| case["locale"].as_str().unwrap())
            .collect::<Vec<_>>();
        let mut cases = Vec::new();
        for case in selected {
            let locale = case["locale"].as_str().unwrap();
            let renderer = Renderer::new(&schema, &module, locale);
            for sample in case["samples"].as_array().unwrap() {
                let value = sample["input"].as_str().unwrap();
                for index in 0..6 {
                    let mut args =
                        BTreeMap::from([("value".into(), SampleValue::String(value.into()))]);
                    if index == 4 {
                        args.insert("mode".into(), SampleValue::String("receipt".into()));
                    }
                    assert_eq!(
                        renderer
                            .render_message(&format!("sample{index}"), &args)
                            .unwrap(),
                        sample["expected"].as_str().unwrap(),
                        "{locale}/{code}/{index}/{value}"
                    );
                    cases.push(serde_json::json!({"locale":locale,"index":index,"args":if index == 4 {serde_json::json!([value,"receipt"])} else {serde_json::json!([value])},"expected":sample["expected"]}));
                }
            }
        }
        parity::assert_generated_samples(&schema_source, &locale_source, &locales, &cases);
    }
}

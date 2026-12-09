use super::*;

#[test]
fn currency_names_follow_the_rounded_visible_amount_in_native_and_generated_messages() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/codegen/currency-name.json"
    )))
    .unwrap();
    let records = corpus["cases"].as_array().unwrap();
    let mut groups = BTreeMap::<_, Vec<_>>::new();
    for case in records {
        groups
            .entry((
                case["code"].as_str().unwrap(),
                case["usage"].as_str().unwrap(),
                case["accounting"].as_bool().unwrap(),
            ))
            .or_default()
            .push(case);
    }

    for ((code, usage, accounting), records) in groups {
        let annotation = format!(
            "@currency(code = {code}, display = name, usage = {usage}, accounting = {accounting})"
        );
        let schema_source = format!("type Money = Decimal {annotation}\ntype Alias = Money\n");
        let schema_source = schema_source
            + concat!(
                "enum Mode { receipt }\nsample0(value: Alias)\nsample1(value: Decimal)\n",
                "sample2(value: Decimal)\nsample3(value: Decimal)\n",
                "sample4(value: Decimal, mode: Mode)\nsample5(value: Money)\n",
            );
        let locale_source = concat!(
            "fn Echo(value: String) { _ => {value} }\n",
            "impl Mode { receipt { form label(value: Decimal) { _ => {value $FORMAT} } } }\n",
            "sample0 = {value}\nsample1 = {value $FORMAT}\n",
            "sample2 = {Echo(value $FORMAT)}\nsample3 = {fn(copy: value $FORMAT) { _ => {copy} }}\n",
            "sample4 = {mode.label(value)}\nsample5 = {fn(copy: value) { _ => {copy} }}\n",
        ).replace("$FORMAT", &annotation);
        let schema = lower_schema(&parse_schema(&schema_source).unwrap());
        let module = lower_locale(&parse_locale(&locale_source).unwrap());
        let mut locales = Vec::new();
        let mut cases = Vec::new();
        for case in records {
            let locale = case["locale"].as_str().unwrap();
            locales.push(locale);
            let renderer = Renderer::new(&schema, &module, locale);
            for sample in case["samples"].as_array().unwrap() {
                let expected = sample["expected"].as_str().unwrap();
                let input = sample["input"].as_str().unwrap();
                for index in 0..6 {
                    let mut args =
                        BTreeMap::from([("value".into(), SampleValue::String(input.into()))]);
                    let supplied = if index == 4 {
                        args.insert("mode".into(), SampleValue::String("receipt".into()));
                        serde_json::json!([input, "receipt"])
                    } else {
                        serde_json::json!([input])
                    };
                    assert_eq!(
                        renderer
                            .render_message(&format!("sample{index}"), &args)
                            .unwrap(),
                        expected,
                        "{locale}/{code}/{usage}/{index}/{input}",
                    );
                    cases.push(serde_json::json!({"locale":locale,"index":index,"args":supplied,"expected":expected}));
                }
            }
        }
        if !locales.contains(&"en") {
            locales.push("en");
        }
        parity::assert_generated_samples(&schema_source, &locale_source, &locales, &cases);
    }
}

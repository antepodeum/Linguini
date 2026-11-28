use super::*;

#[test]
fn date_defaults_retain_native_generated_source_path_parity() {
    let schema_source = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/codegen/date-defaults/schema.lgs"
    ))
    .replace("root(", "sample0(");
    let source = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/codegen/date-defaults/en.lgl"
    ))
    .replace("root =", "sample0 =");
    let schema = lower_schema(&parse_schema(&schema_source).unwrap());
    let module = lower_locale(&parse_locale(&source).unwrap());
    let locales = ["en", "ru", "gd", "ar-EG"];
    let mut cases = Vec::new();
    for locale in locales {
        let renderer = Renderer::new(&schema, &module, locale);
        for input in [
            0i64,
            1_704_200_645_000,
            -62_167_219_200_000,
            253_402_214_400_000,
        ] {
            let args = BTreeMap::from([
                ("primary".into(), SampleValue::Number(input.to_string())),
                ("value".into(), SampleValue::Number(input.to_string())),
                ("mode".into(), SampleValue::String("receipt".into())),
            ]);
            let expected = renderer.render_message("sample0", &args).unwrap();
            let parts = expected.split('|').collect::<Vec<_>>();
            assert_eq!(parts.len(), 9);
            assert!(parts[1..6].iter().all(|part| *part == parts[0]));
            assert_ne!(parts[6], parts[7]);
            cases.push(serde_json::json!({"locale":locale,"index":0,
                "args":[input,input,"receipt"],"expected":expected}));
        }
    }
    parity::assert_generated_samples(&schema_source, &source, &locales, &cases);
}

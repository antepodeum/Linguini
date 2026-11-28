use super::*;

#[test]
fn cash_and_standard_currency_requests_match_independent_icu_results() {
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
    let cases = corpus["cases"].as_array().unwrap();
    for locale in cases
        .iter()
        .map(|case| case["locale"].as_str().unwrap())
        .collect::<std::collections::BTreeSet<_>>()
    {
        let selected = cases
            .iter()
            .filter(|case| case["locale"] == locale)
            .collect::<Vec<_>>();
        let requests = selected
            .iter()
            .map(|case| {
                let args = case["arguments"]
                    .as_object()
                    .unwrap()
                    .iter()
                    .map(|(name, value)| (name.as_str(), value.as_str().unwrap()))
                    .collect::<Vec<_>>();
                request(IrFormatterKind::Currency, &args)
            })
            .collect::<Vec<_>>();
        let unique = requests
            .iter()
            .cloned()
            .map(|request| (request.key(), request))
            .collect::<std::collections::BTreeMap<_, _>>()
            .into_values()
            .collect::<Vec<_>>();
        let source = formatter_data_declaration(locale, &unique, false);
        if locale == "fr" {
            let selected = request(
                IrFormatterKind::Currency,
                &[("code", "CAD"), ("display", "narrowSymbol")],
            );
            let equivalent = request(
                IrFormatterKind::Currency,
                &[("code", "USD"), ("display", "narrowSymbol")],
            );
            let code = formatter_data_declaration(locale, &[selected, equivalent], true);
            let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../tests/fixtures/golden/snapshots/js-runtime/currency-narrow.js");
            if std::env::var_os("LINGUINI_UPDATE_SNAPSHOTS").is_some() {
                std::fs::write(&path, &code).unwrap();
            }
            assert_eq!(code, std::fs::read_to_string(path).unwrap());
        }
        for absent in [
            "Intl.",
            "usage ===",
            "cashDigits",
            "cashRounding",
            "formatGeneratedNumber",
            "coerceDate",
            "scientificGeneratedDecimal",
            "symbol-alt-narrow",
        ] {
            assert!(!source.contains(absent), "{locale}: {absent}");
        }
        let mut script = format!("{source}\nimport assert from 'node:assert/strict';\nIntl.NumberFormat=class{{constructor(){{throw Error('no host formatter')}}}};\n");
        for (case, request) in selected.iter().zip(&requests) {
            let name = formatter_binding(request);
            script.push_str(&format!(r#"{{
for(const {{input,expected}} of {samples}) {{
 assert.equal({name}(input),expected,input);
 if(String(Number(input))===input || input==='-0') assert.equal({name}(Number(input)),expected,input);
 if(/^-?\d+$/.test(input) && input!=='-0') assert.equal({name}(BigInt(input)),expected,input);
 let reads=0;
 assert.equal({name}({{[Symbol.toPrimitive](hint){{assert.equal(hint,'string');reads++;return input;}}}}),expected,input);
 assert.equal(reads,1);
}}
const {name}Failure=Error('cash input');
assert.throws(()=>{name}({{toString(){{throw {name}Failure}}}}),error=>error==={name}Failure);
assert.throws(()=>{name}('invalid'),RangeError);
for(const input of [NaN,Infinity,-Infinity]) assert.equal({name}(input),String(input));
}}
"#,samples=case["samples"]));
        }
        script.push_str("console.log('ok');\n");
        assert_eq!(execute(&script), "ok", "{locale}");
    }
}

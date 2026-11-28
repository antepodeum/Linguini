use super::*;
use crate::test_runtime::root_project_files;

#[test]
fn currency_cash_aliases_calls_forms_and_default_sharing_execute_in_every_module_shape() {
    let schema = include_str!("../../../../tests/fixtures/codegen/currency-usage/schema.lgs");
    let locale = include_str!("../../../../tests/fixtures/codegen/currency-usage/en.lgl");
    let (files, physical) = root_project_files("en", schema, locale);
    for path in ["locales/en/_runtime.js", "standalone.js"] {
        let code = &files
            .iter()
            .find(|file| file.path == path)
            .unwrap()
            .contents;
        assert_eq!(code.matches("function formatCurrency_code_USD(").count(), 1);
        assert_eq!(code.matches("function parseGeneratedDecimal(").count(), 1);
        assert!(!code.contains("formatCurrency_code_USD_usage_cash"));
        assert!(!code.contains("cashDigits"));
        assert!(!code.contains("cashRounding"));
    }
    let corpus: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../tests/fixtures/codegen/currency-usage.json"
    ))
    .unwrap();
    let select = |code, accounting, display, usage| {
        corpus["cases"]
            .as_array()
            .unwrap()
            .iter()
            .find(|case| {
                case["locale"] == "en"
                    && case["arguments"]["code"] == code
                    && case["arguments"]["accounting"] == accounting
                    && case["arguments"]["display"] == display
                    && case["arguments"]["usage"] == usage
            })
            .unwrap()
    };
    let chf = select("CHF", "true", "code", "cash");
    let dkk = select("DKK", "true", "code", "cash");
    let usd = select("USD", "false", "symbol", "standard");
    let samples = chf["samples"].as_array().unwrap().iter().enumerate().map(|(index,sample)| {
        let cash = sample["expected"].as_str().unwrap();
        let dkk = dkk["samples"][index]["expected"].as_str().unwrap();
        let usd = usd["samples"][index]["expected"].as_str().unwrap();
        serde_json::json!({"input":sample["input"],"expected":format!("{cash}|{cash}|{dkk}|{usd}|{usd}")})
    }).collect::<Vec<_>>();
    assert_eq!(
        execute_project(
            &files,
            &format!(
                r#"
import assert from 'node:assert/strict';
const ordinary=(await import('./locales/en.js')).root;
const physical=(await import({physical:?})).message;
const standalone=(await import('./standalone.js')).message;
Intl.NumberFormat=class{{constructor(){{throw Error('no host formatter')}}}};
for(const root of [ordinary,physical,standalone]) {{
 for(const {{input,expected}} of {samples}) {{
  assert.equal(root(input,input,'receipt'),expected);
  assert.equal(root({{value:input,amount:input,mode:'receipt'}}),expected);
 }}
 const failure=Error('source cash input');
 assert.throws(()=>root({{toString(){{throw failure}}}},0,'receipt'),error=>error===failure);
 assert.throws(()=>root('invalid',0,'receipt'),RangeError);
}}
console.log('ok');
"#,
                samples = serde_json::to_string(&samples).unwrap()
            )
        ),
        "ok"
    );
    let directory = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/fixtures/golden/snapshots/js-currency-usage");
    if std::env::var_os("LINGUINI_UPDATE_SNAPSHOTS").is_some() {
        fs::create_dir_all(&directory).unwrap();
    }
    for name in ["shared.js", "shared.d.ts", "standalone.js"] {
        let contents = &files
            .iter()
            .find(|file| file.path == name)
            .unwrap()
            .contents;
        if std::env::var_os("LINGUINI_UPDATE_SNAPSHOTS").is_some() {
            fs::write(directory.join(name), contents).unwrap();
        }
        assert_eq!(&fs::read_to_string(directory.join(name)).unwrap(), contents);
    }
}

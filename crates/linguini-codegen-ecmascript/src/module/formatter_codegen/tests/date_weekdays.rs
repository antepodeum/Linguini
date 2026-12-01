use super::*;

#[test]
fn numeric_weekdays_execute_pinned_icu_matching_offsets_and_week_preferences() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/codegen/date-weekdays.json"
    )))
    .unwrap();
    let mut script=String::from("import assert from 'node:assert/strict';\nIntl.DateTimeFormat=class{constructor(){throw Error('no host formatter')}};\n");
    for (index, case) in corpus["cases"].as_array().unwrap().iter().enumerate() {
        let locale = case["locale"].as_str().unwrap();
        let arguments = case["arguments"]
            .as_object()
            .unwrap()
            .iter()
            .map(|(key, value)| (key.as_str(), value.as_str().unwrap()))
            .collect::<Vec<_>>();
        let selected = request(IrFormatterKind::Date, &arguments);
        let dates = linguini_cldr::compiled_date_formatting(locale).unwrap();
        assert_eq!(
            linguini_codegen::date_request_pattern(&dates, &selected).unwrap(),
            case["icu_pattern"].as_str().unwrap(),
            "{locale}/{arguments:?}"
        );
        let name = formatter_binding(&selected);
        let source = formatter_data_declaration(locale, &[selected], false);
        for absent in [
            "Intl.",
            "getWeekYear",
            "getUTCFullYear()",
            "getUTCMonth()",
            "getUTCDate()",
            "availableFormats",
            "weekday_shift",
            "_weekdays_",
        ] {
            assert!(!source.contains(absent), "{index}/{absent}");
        }
        script.push_str(&format!(r#"{{
{source}
for(const zone of ['UTC','America/Los_Angeles','Asia/Kolkata']) {{
 process.env.TZ=zone;
 for(const sample of {samples}) {{
  assert.equal({name}(sample.input),sample.expected,'case {index}/'+sample.iso+'/'+zone);
  const date=new Date(sample.input);let reads=0;const day=date.getUTCDay.bind(date);
  date.getUTCDay=()=>{{reads++;return day()}};
  assert.equal({name}(date),sample.expected);assert.equal(reads,1);
 }}
}}
const failure=new Error('caller weekday');const date=new Date(0);date.getUTCDay=()=>{{throw failure}};
assert.throws(()=>{name}(date),error=>error===failure);assert.throws(()=>{name}(new Date(NaN)),RangeError);
}}
"#,samples=case["samples"]));
    }
    script.push_str("console.log('ok');\n");
    assert_eq!(execute(&script), "ok");
}

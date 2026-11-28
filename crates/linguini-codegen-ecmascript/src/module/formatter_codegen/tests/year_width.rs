use super::*;

#[test]
fn compiled_year_width_skeletons_match_independent_pinned_icu_patterns() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/codegen/date-year-widths.json"
    )))
    .unwrap();
    let mut script = String::from("import assert from 'node:assert/strict';\nIntl.DateTimeFormat=class{constructor(){throw Error('no host date formatter')}};\n");
    for case in corpus["cases"].as_array().unwrap() {
        let locale = case["locale"].as_str().unwrap();
        let skeleton = case["skeleton"].as_str().unwrap();
        let selected = request(IrFormatterKind::Date, &[("skeleton", skeleton)]);
        let name = formatter_binding(&selected);
        let source = formatter_data_declaration(locale, &[selected], false);
        for absent in [
            "getBestPattern",
            "availableFormats",
            "DateTimePatternGenerator",
            "adjust_year_width",
            ".getUTCHours(",
            ".getUTCMinutes(",
            ".getUTCSeconds(",
            "parseGeneratedDecimal",
        ] {
            assert!(!source.contains(absent), "{locale}/{skeleton}: {absent}");
        }
        assert_eq!(source.matches("function padNumber(").count(), 1);
        script.push_str(&format!(
            r#"{{
{source}
for(const zone of ['UTC','America/Los_Angeles','Asia/Tokyo']){{
 process.env.TZ=zone;
 for(const sample of {samples}){{
  const label={locale:?}+'/'+{skeleton:?}+'/'+sample.iso+'/'+zone;
  assert.equal({name}(sample.input),sample.expected,label);
  const date=new Date(sample.input);
  let years=0;const year=date.getUTCFullYear.bind(date);
  date.getUTCFullYear=()=>{{years++;return year();}};
  assert.equal({name}(date),sample.expected,label);
  assert.equal(years,1,label+' year reads');
 }}
}}
const failure=new Error('date getter');
const date=new Date(0);date.getUTCFullYear=()=>{{throw failure;}};
assert.throws(()=>{name}(date),error=>error===failure);
assert.throws(()=>{name}(new Date(NaN)),RangeError);
}}
"#,
            samples = case["samples"]
        ));
    }
    script.push_str("console.log('ok');\n");
    assert_eq!(execute(&script), "ok");
}

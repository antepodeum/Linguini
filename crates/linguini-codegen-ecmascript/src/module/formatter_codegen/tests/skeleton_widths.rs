use super::*;

#[test]
fn same_field_width_matches_execute_independent_pinned_icu_outcomes() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/codegen/date-skeleton-widths.json"
    )))
    .unwrap();
    let mut script = String::from("import assert from 'node:assert/strict';\nIntl.DateTimeFormat=class{constructor(){throw Error('no host formatter')}};\n");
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
            "parseGeneratedDecimal",
        ] {
            assert!(!source.contains(absent), "{locale}/{skeleton}/{absent}");
        }
        let clock = skeleton.contains(['H', 'h']);
        assert_eq!(
            source.contains(".getUTCHours("),
            clock,
            "{locale}/{skeleton}"
        );
        script.push_str(&format!(
            r#"{{
{source}
for(const zone of ['UTC','America/Los_Angeles','Asia/Tokyo']){{
 process.env.TZ=zone;
 for(const sample of {samples}){{
  const label={locale:?}+'/'+{skeleton:?}+'/'+sample.iso+'/'+zone;
  assert.equal({name}(sample.input),sample.expected,label);
  const date=new Date(sample.input);let reads=0;const year=date.getUTCFullYear.bind(date);
  date.getUTCFullYear=()=>{{reads++;return year()}};
  assert.equal({name}(date),sample.expected,label);assert.equal(reads,{year_reads},label);
 }}
}}
const failure=new Error('date getter');const date=new Date(0);date.{getter}=()=>{{throw failure}};
assert.throws(()=>{name}(date),error=>error===failure);
assert.throws(()=>{name}(new Date(NaN)),RangeError);
}}
"#,
            samples = case["samples"],
            year_reads = usize::from(skeleton.contains('y')),
            getter = if skeleton.contains('y') {
                "getUTCFullYear"
            } else if clock {
                "getUTCHours"
            } else {
                "getUTCMonth"
            }
        ));
    }
    script.push_str("console.log('ok');\n");
    assert_eq!(execute(&script), "ok");
}

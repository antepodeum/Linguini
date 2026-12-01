use super::*;

#[test]
fn numeric_weeks_execute_calendar_offset_and_icu_boundary_cases_without_wording() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/codegen/date-week-numbers.json"
    )))
    .unwrap();
    let mut script = String::from("import assert from 'node:assert/strict';\nIntl.DateTimeFormat=class{constructor(){throw Error('no host formatter')}};\n");
    for (index, case) in corpus["cases"].as_array().unwrap().iter().enumerate() {
        let locale = case["locale"].as_str().unwrap();
        let args = case["arguments"]
            .as_object()
            .unwrap()
            .iter()
            .map(|(key, value)| (key.as_str(), value.as_str().unwrap()))
            .collect::<Vec<_>>();
        let selected = request(IrFormatterKind::Date, &args);
        let name = formatter_binding(&selected);
        let source = formatter_data_declaration(locale, &[selected], false);
        for absent in [
            "Intl.",
            "availableFormats",
            "japaneseEra",
            "japaneseYearOffsets",
            "getWeekYear",
            "function plural",
            "_months_",
        ] {
            assert!(!source.contains(absent), "{index}/{absent}");
        }
        let no_year =
            case["arguments"]["skeleton"] == "W" && case["arguments"]["time_zone"] == "UTC";
        if no_year {
            assert!(!source.contains("getUTCFullYear()"));
            assert!(!source.contains("getUTCMonth()"));
        }
        script.push_str(&format!(r#"{{
{source}
for(const zone of ['UTC','America/Los_Angeles','Asia/Kolkata']) {{
 process.env.TZ=zone;
 for(const sample of {samples}) {{
  assert.equal({name}(sample.input),sample.expected,'case {index}/'+sample.iso+'/'+zone);
  const date=new Date(sample.input),reads={{}};
  for(const key of ['getTime','getUTCFullYear','getUTCMonth','getUTCDate','getUTCDay']) {{
   const original=date[key].bind(date);reads[key]=0;
   date[key]=()=>{{reads[key]++;return original()}};
  }}
  assert.equal({name}(date),sample.expected);
  assert.deepEqual(reads,{{getTime:1,getUTCFullYear:{year_reads},getUTCMonth:{year_reads},getUTCDate:1,getUTCDay:1}});
 }}
}}
const failure=new Error('caller day'),date=new Date(0);date.getUTCDate=()=>{{throw failure}};
assert.throws(()=>{name}(date),error=>error===failure);assert.throws(()=>{name}(new Date(NaN)),RangeError);
}}
"#,samples=case["samples"],year_reads=usize::from(!no_year)));
    }
    script.push_str("console.log('ok');\n");
    assert_eq!(execute(&script), "ok");
}

use super::*;

#[test]
fn numeric_weeks_execute_calendar_offset_and_icu_boundary_cases_without_wording() {
    assert_week_corpus(
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../tests/fixtures/codegen/date-week-numbers.json"
        )),
        true,
    );
}

#[test]
fn appended_week_families_execute_selected_years_eras_contexts_and_offsets() {
    assert_week_corpus(
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../tests/fixtures/codegen/date-week-appends.json"
        )),
        false,
    );
}

fn assert_week_corpus(corpus: &str, numeric: bool) {
    let corpus: serde_json::Value = serde_json::from_str(corpus).unwrap();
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
            "getWeekYear",
            "function plural",
            "append_items",
            "DateAppendItem",
        ] {
            assert!(!source.contains(absent), "{index}/{absent}");
        }
        let skeleton = case["arguments"]["skeleton"].as_str().unwrap();
        let utc = case["arguments"]["time_zone"] == "UTC";
        let no_year = matches!(skeleton, "W" | "MMMMW") && utc;
        let no_month = skeleton == "W" && utc;
        if numeric {
            for absent in ["japaneseEra", "japaneseYearOffsets", "_months_"] {
                assert!(!source.contains(absent), "{index}/{absent}");
            }
        }
        if no_year {
            assert!(!source.contains("getUTCFullYear()"));
        }
        if no_month {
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
  assert.deepEqual(reads,{{getTime:1,getUTCFullYear:{year_reads},getUTCMonth:{month_reads},getUTCDate:1,getUTCDay:1}});
 }}
}}
const failure=new Error('caller day'),date=new Date(0);date.getUTCDate=()=>{{throw failure}};
assert.throws(()=>{name}(date),error=>error===failure);assert.throws(()=>{name}(new Date(NaN)),RangeError);
}}
"#,samples=case["samples"],year_reads=usize::from(!no_year),month_reads=usize::from(!no_month)));
    }
    script.push_str("console.log('ok');\n");
    assert_eq!(execute(&script), "ok");
}

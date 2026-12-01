use super::*;

#[test]
fn numeric_weekdays_execute_pinned_icu_matching_offsets_and_week_preferences() {
    assert_numeric_local_fields(
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../tests/fixtures/codegen/date-weekdays.json"
        )),
        "getUTCDay",
        false,
    );
}

#[test]
fn weekday_in_month_executes_icu_boundaries_offsets_and_all_solar_policies() {
    assert_numeric_local_fields(
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../tests/fixtures/codegen/date-weekday-in-month.json"
        )),
        "getUTCDate",
        true,
    );
}

fn assert_numeric_local_fields(corpus: &str, getter: &str, ordinal: bool) {
    let corpus: serde_json::Value = serde_json::from_str(corpus).unwrap();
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
            "availableFormats",
            "weekday_shift",
            "_weekdays_",
        ] {
            assert!(!source.contains(absent), "{index}/{absent}");
        }
        let utc = case["arguments"]["time_zone"] == "UTC";
        if !ordinal || utc {
            for absent in ["getUTCFullYear()", "getUTCMonth()"] {
                assert!(!source.contains(absent), "{index}/{absent}");
            }
        }
        if ordinal {
            assert!(!source.contains("getUTCDay()"));
            assert!(!source.contains("function padNumber("));
        } else {
            assert!(!source.contains("getUTCDate()"));
        }
        script.push_str(&format!(r#"{{
{source}
for(const zone of ['UTC','America/Los_Angeles','Asia/Kolkata']) {{
 process.env.TZ=zone;
 for(const sample of {samples}) {{
  assert.equal({name}(sample.input),sample.expected,'case {index}/'+sample.iso+'/'+zone);
  const date=new Date(sample.input);let reads=0;const day=date.{getter}.bind(date);
  date.{getter}=()=>{{reads++;return day()}};
  assert.equal({name}(date),sample.expected);assert.equal(reads,1);
 }}
}}
const failure=new Error('caller weekday');const date=new Date(0);date.{getter}=()=>{{throw failure}};
assert.throws(()=>{name}(date),error=>error===failure);assert.throws(()=>{name}(new Date(NaN)),RangeError);
}}
"#,samples=case["samples"]));
    }
    script.push_str("console.log('ok');\n");
    assert_eq!(execute(&script), "ok");
}

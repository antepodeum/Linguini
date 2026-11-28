use super::*;

#[test]
fn same_field_width_matches_execute_independent_pinned_icu_outcomes() {
    assert_skeleton_corpus(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/codegen/date-skeleton-widths.json"
    )));
}

#[test]
fn composed_date_time_skeletons_execute_independent_pinned_icu_outcomes() {
    assert_skeleton_corpus(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/codegen/date-skeleton-composition.json"
    )));
}

#[test]
fn fractional_second_skeletons_execute_independent_pinned_icu_outcomes() {
    assert_skeleton_corpus(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/codegen/date-skeleton-fractions.json"
    )));
}

fn assert_skeleton_corpus(source: &str) {
    let corpus: serde_json::Value = serde_json::from_str(source).unwrap();
    let mut script = String::from("import assert from 'node:assert/strict';\nIntl.DateTimeFormat=class{constructor(){throw Error('no host formatter')}};\n");
    for case in corpus["cases"].as_array().unwrap() {
        let locale = case["locale"].as_str().unwrap();
        let skeleton = case["skeleton"].as_str().unwrap();
        let selected = request(IrFormatterKind::Date, &[("skeleton", skeleton)]);
        if case.get("date_skeleton").is_some() || case.get("decimal").is_some() {
            let dates = linguini_cldr::compiled_date_formatting(locale).unwrap();
            assert_eq!(
                linguini_codegen::date_request_pattern(&dates, &selected).unwrap(),
                case["icu_pattern"].as_str().unwrap(),
                "{locale}/{skeleton}"
            );
        }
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
        // ICU intentionally suppresses optional midnight labels and does not apply
        // the UTC standard-name type fallback used by our pinned CLDR contract.
        // Those cases still verify composition against ICU, while the existing
        // raw-rule day-period and localized-zone tests own their output semantics.
        if case["pattern_only"].as_bool() == Some(true) {
            assert!(
                case["icu_pattern"].as_str().unwrap().contains(['B', 'v']),
                "{locale}/{skeleton}"
            );
            continue;
        }
        script.push_str(&format!(
            r#"{{
{source}
for(const zone of ['UTC','America/Los_Angeles','Asia/Tokyo']){{
 process.env.TZ=zone;
 for(const sample of {samples}){{
  const label={locale:?}+'/'+{skeleton:?}+'/'+sample.iso+'/'+zone;
  assert.equal({name}(sample.input),sample.expected,label);
  const date=new Date(sample.input);let reads=0,fractionReads=0;const year=date.getUTCFullYear.bind(date),fraction=date.getUTCMilliseconds.bind(date);
  date.getUTCFullYear=()=>{{reads++;return year()}};
  date.getUTCMilliseconds=()=>{{fractionReads++;return fraction()}};
  assert.equal({name}(date),sample.expected,label);assert.equal(reads,{year_reads},label);
  assert.equal(fractionReads,{fraction_reads},label);
 }}
}}
const failure=new Error('date getter');const date=new Date(0);date.{getter}=()=>{{throw failure}};
assert.throws(()=>{name}(date),error=>error===failure);
if({has_fraction}){{
 const failure=new Error('millisecond getter');const date=new Date(0);date.getUTCMilliseconds=()=>{{throw failure}};
 assert.throws(()=>{name}(date),error=>error===failure);
}}
assert.throws(()=>{name}(new Date(NaN)),RangeError);
}}
"#,
            samples = case["samples"],
            year_reads = usize::from(skeleton.contains('y')),
            fraction_reads = usize::from(skeleton.contains('S')),
            has_fraction = skeleton.contains('S'),
            getter = if skeleton.contains('y') {
                "getUTCFullYear"
            } else if clock {
                "getUTCHours"
            } else if skeleton.contains('s') {
                "getUTCSeconds"
            } else {
                "getUTCMonth"
            }
        ));
    }
    script.push_str("console.log('ok');\n");
    assert_eq!(execute(&script), "ok");
}

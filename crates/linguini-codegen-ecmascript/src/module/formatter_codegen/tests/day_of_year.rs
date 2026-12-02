use super::*;
mod ordinal_fixture {
    include!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/support/date_day_of_year.rs"
    ));
}

#[test]
fn day_of_year_executes_icu_boundaries_with_only_demanded_date_reads() {
    let corpus = ordinal_fixture::day_of_year_corpus();
    let mut script = String::from(
        "import assert from 'node:assert/strict';\nIntl.DateTimeFormat=class{constructor(){throw Error('no host formatter')}};\n",
    );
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
            case["icu_pattern"].as_str().unwrap()
        );
        let name = formatter_binding(&selected);
        let source = formatter_data_declaration(locale, &[selected], false);
        for absent in [
            "Intl.",
            "availableFormats",
            "getWeekYear",
            "plural",
            "function japaneseEra(",
            "const japaneseYearOffsets =",
            "_months",
            "_eras",
            "getUTCDay()",
            "getUTCSeconds()",
            "getUTCMilliseconds()",
        ] {
            assert!(!source.contains(absent), "{index}/{absent}");
        }
        let utc = case["arguments"]["time_zone"] == "UTC";
        if utc {
            assert!(!source.contains("getUTCHours()"));
            assert!(!source.contains("getUTCMinutes()"));
        }
        script.push_str(&format!(
            r#"{{
{source}
const getters=['getTime','getUTCFullYear','getUTCMonth','getUTCDate','getUTCDay','getUTCHours','getUTCMinutes','getUTCSeconds','getUTCMilliseconds'];
for(const zone of ['UTC','America/Los_Angeles','Asia/Kolkata']) {{
 process.env.TZ=zone;
 for(const sample of {samples}) {{
  const label='case {index}/'+sample.iso+'/'+zone;
  assert.equal({name}(sample.input),sample.expected,label);
  assert.equal({name}(sample.iso),sample.expected,label+'/ISO');
  const date=new Date(sample.input),month=date.getUTCMonth(),reads=Object.fromEntries(getters.map(key=>[key,0]));
  for(const key of getters) {{const original=date[key].bind(date);date[key]=()=>{{reads[key]++;return original()}};}}
  assert.equal({name}(date),sample.expected,label+'/Date');
  assert.deepEqual(reads,{{getTime:1,getUTCFullYear:{year_reads},getUTCMonth:1,getUTCDate:1,getUTCDay:0,getUTCHours:{hour_reads},getUTCMinutes:{minute_reads},getUTCSeconds:0,getUTCMilliseconds:0}},label+'/reads');
 }}
}}
const failure=new Error('caller ordinal');const date=new Date(0);date.getUTCMonth=()=>{{throw failure}};
assert.throws(()=>{name}(date),error=>error===failure);assert.throws(()=>{name}(new Date(NaN)),RangeError);
}}
"#,
            samples = case["samples"],
            year_reads = if utc { "Number(month>1)" } else { "1" },
            hour_reads = usize::from(!utc),
            minute_reads = usize::from(case["arguments"]["time_zone"] == "+05:30"),
        ));
    }
    script.push_str("console.log('ok');\n");
    assert_eq!(execute(&script), "ok");
}

#[test]
fn day_of_year_shares_calendar_bodies_and_defers_leap_year_reads() {
    let requests = ["gregory", "iso8601", "buddhist", "roc", "japanese"].map(|calendar| {
        request(
            IrFormatterKind::Date,
            &[("calendar", calendar), ("skeleton", "DDD")],
        )
    });
    let source = formatter_data_declaration("en", &requests, false);
    assert_eq!(source.matches("let dayOfYear =").count(), 1);
    let calls = requests
        .iter()
        .map(|request| format!("{}(date)", formatter_binding(request)))
        .collect::<Vec<_>>()
        .join(",");
    assert_eq!(
        execute(&format!(
            r#"import assert from 'node:assert/strict';
{source}
for(const [iso,expected,leapReads] of [['2024-01-01','001',0],['2024-02-29','060',0],['2024-03-01','061',5]]) {{
 const date=new Date(iso);let reads=0;const year=date.getUTCFullYear.bind(date);
 date.getUTCFullYear=()=>{{reads++;if(leapReads===0)throw Error('unnecessary year');return year()}};
 assert.deepEqual([{calls}],Array(5).fill(expected));assert.equal(reads,leapReads);
}}
const date=new Date('2024-03-01'),failure=new Error('year getter');date.getUTCFullYear=()=>{{throw failure}};
assert.throws(()=>{first}(date),error=>error===failure);
console.log('ok');"#,
            first = formatter_binding(&requests[0]),
        )),
        "ok"
    );
}

#[test]
fn day_of_year_composes_with_prepared_year_era_and_month_fields() {
    let corpus = ordinal_fixture::day_of_year_corpus();
    let mut script = String::from("import assert from 'node:assert/strict';\n");
    for case in corpus["cases"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|case| case["locale"] == "en" && case["arguments"]["skeleton"] == "DDD")
    {
        let calendar_name = case["arguments"]["calendar"].as_str().unwrap();
        let zone = case["arguments"]["time_zone"].as_str().unwrap();
        let mut calendar = linguini_cldr::compiled_calendar_formatting(
            "en",
            if calendar_name == "iso8601" {
                "gregory"
            } else {
                calendar_name
            },
        )
        .unwrap();
        calendar.calendar = linguini_core::formatting::DateCalendar::parse(calendar_name)
            .unwrap()
            .as_str();
        let dates = linguini_cldr::compiled_date_formatting("en").unwrap();
        let requests = ["Gy", "DDD"].map(|skeleton| {
            request(
                IrFormatterKind::Date,
                &[
                    ("calendar", calendar_name),
                    ("time_zone", zone),
                    ("skeleton", skeleton),
                ],
            )
        });
        let helpers = formatter_data_declaration("en", &requests, false);
        for pattern in [
            "y G'|'DDD",
            "y'|'DDD",
            "Y'|'DDD",
            "MMMM'|'DDD",
            "QQ'|'DDD",
            "qqq'|'DDD",
        ] {
            let plan = linguini_codegen::DatePatternPlan::with_utc_offset(
                "en",
                pattern,
                &calendar,
                linguini_core::UtcOffset::parse(zone).unwrap(),
            )
            .unwrap();
            let (source, requirements) = super::super::generated_date_request(
                "en",
                &dates,
                &DateFormatterPlan::Pattern(plan),
                "formatMixed",
                false,
                &mut DateTables::new(),
            );
            let week = requirements
                .week_year
                .map(|week| {
                    super::super::super::formatter_helpers::render_week_year_helper(
                        "en",
                        week,
                        requirements.week_parts,
                    )
                })
                .unwrap_or_default();
            script.push_str(&format!(
                r#"{{
{helpers}
{source}
{week}
for(const sample of {samples}) {{
 const date=new Date(sample.input), month=date.getUTCMonth.bind(date);
 let monthReads=0;
 date.getUTCMonth=()=>{{monthReads++;return month()}};
 assert.equal(formatMixed(date).split('|').at(-1),sample.expected,{label:?}+'/'+sample.iso);
 assert.equal(monthReads,1);
}}
}}
"#,
                samples = case["samples"],
                label = format!("{calendar_name}/{zone}/{pattern}")
            ));
        }
    }
    script.push_str("console.log('ok');\n");
    assert_eq!(execute(&script), "ok");
}

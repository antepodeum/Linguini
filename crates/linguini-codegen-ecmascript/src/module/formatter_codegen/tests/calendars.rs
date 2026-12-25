use super::*;

use linguini_codegen::DateFieldKind as Field;

#[test]
fn static_solar_calendars_match_pinned_icu_patterns_and_outcomes() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/codegen/date-calendars.json"
    )))
    .unwrap();
    let mut script = String::from("import assert from 'node:assert/strict';\nIntl.DateTimeFormat=class{constructor(){throw Error('no host formatter')}};\n");
    let japanese: serde_json::Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/codegen/date-japanese.json"
    )))
    .unwrap();
    let iso: serde_json::Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/codegen/date-iso.json"
    )))
    .unwrap();
    let indian: serde_json::Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/codegen/date-indian.json"
    )))
    .unwrap();
    for case in corpus["cases"]
        .as_array()
        .unwrap()
        .iter()
        .chain(japanese["cases"].as_array().unwrap())
        .chain(iso["cases"].as_array().unwrap())
        .chain(
            indian["cases"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|case| case["arguments"]["style"].is_string()),
        )
    {
        let locale = case["locale"].as_str().unwrap();
        let arguments = case["arguments"]
            .as_object()
            .unwrap()
            .iter()
            .map(|(name, value)| (name.as_str(), value.as_str().unwrap()))
            .collect::<Vec<_>>();
        let selected = request(IrFormatterKind::Date, &arguments);
        let dates = linguini_cldr::compiled_date_formatting(locale).unwrap();
        let year = if matches!(selected.argument("skeleton"), Some("yw" | "MMMMW")) {
            selected.argument("skeleton") == Some("yw")
        } else {
            assert_eq!(
                linguini_codegen::date_request_pattern(&dates, &selected).unwrap(),
                case["icu_pattern"].as_str().unwrap(),
                "{locale}/{arguments:?}"
            );
            let plan =
                linguini_codegen::DatePatternPlan::for_request(locale, &dates, &selected).unwrap();
            plan.fields.contains(&Field::Year)
                || plan.fields.contains(&Field::WeekYear)
                || (plan.fields.contains(&Field::Era) && !plan.calendar_year.single_era())
        };
        let name = formatter_binding(&selected);
        let source = formatter_data_declaration(locale, std::slice::from_ref(&selected), false);
        for absent in [
            "Intl.",
            "availableFormats",
            "CalendarYearPlan",
            "\"buddhist\"",
            "\"roc\"",
            "\"indian\"",
        ] {
            assert!(!source.contains(absent), "{locale}/{arguments:?}/{absent}");
        }
        script.push_str(&format!(
            r#"{{
{source}
for(const zone of ['UTC','America/Los_Angeles','Asia/Tokyo']){{
 process.env.TZ=zone;
 for(const sample of {samples}){{
  const label={locale:?}+'/'+{arguments:?}+'/'+sample.input+'/'+zone;
  assert.equal({name}(sample.input),sample.expected,label);
  const date=new Date(sample.input);let reads=0,monthReads=0,dayReads=0;const original=date.getUTCFullYear.bind(date);
  const originalMonth=date.getUTCMonth.bind(date),originalDay=date.getUTCDate.bind(date);
  date.getUTCMonth=()=>{{monthReads++;return originalMonth()}};
  date.getUTCDate=()=>{{dayReads++;return originalDay()}};
  date.getUTCFullYear=()=>{{reads++;return original()}};
  assert.equal({name}(date),sample.expected,label);assert.equal(reads,{year_reads},label);
  if({reads_civil}) {{assert.equal(monthReads,{year_reads},label);assert.equal(dayReads,{year_reads},label);}}
 }}
}}
const failure=new Error('calendar getter'),date=new Date(0);date.{getter}=()=>{{throw failure}};
assert.throws(()=>{name}(date),error=>error===failure);
assert.throws(()=>{name}(new Date(NaN)),RangeError);
}}
"#,
            arguments = serde_json::to_string(&case["arguments"]).unwrap(),
            samples = case["samples"],
            year_reads = usize::from(year),
            reads_civil = matches!(selected.argument("calendar"), Some("japanese" | "indian")),
            getter = if year {
                "getUTCFullYear"
            } else {
                if selected.argument("skeleton") == Some("MMMMW") {
                    "getUTCMonth"
                } else {
                    "getUTCHours"
                }
            }
        ));
    }
    script.push_str("console.log('ok');\n");
    assert_eq!(execute(&script), "ok");
}

#[test]
fn calendar_and_gregorian_week_years_share_one_year_read() {
    // ICU 78.3, yyyy Y G, proleptic selected calendar and en-GB week conventions.
    for (calendar_name, expected) in [
        ("buddhist", ["2454 1911 BE", "2564 2020 BE"]),
        ("roc", ["0001 1911 B.R.O.C.", "0110 2020 Minguo"]),
    ] {
        let dates = linguini_cldr::compiled_date_formatting("en-GB").unwrap();
        let calendar = linguini_cldr::compiled_calendar_formatting("en-GB", calendar_name).unwrap();
        let plan = linguini_codegen::DatePatternPlan::new("en-GB", "yyyy Y G", &calendar).unwrap();
        let compiled = project_date_parts(
            &plan,
            &dates,
            "formatYears",
            "en-GB",
            &mut DateTables::new(),
        );
        let source = compiled.render("formatYears", false);
        assert_eq!(source.matches("date.getUTCFullYear()").count(), 1);
        assert_eq!(
            execute(&format!(
                r#"
import assert from 'node:assert/strict';
{source}
{helpers}
{week_helper}
for(const [input,expected] of {samples}) {{
 const date=new Date(input);let reads=0;const year=date.getUTCFullYear.bind(date);
 date.getUTCFullYear=()=>{{reads++;return year()}};
 assert.equal(formatYears(date),expected);assert.equal(reads,1);
}}
console.log('ok');
"#,
                helpers = date_formatter_helpers(compiled.helpers.padding),
                week_helper = locale_week_year_helper("en-GB"),
                samples = serde_json::json!([
                    [-1830384000001_i64, expected[0]],
                    [1609459200000_i64, expected[1]]
                ])
            )),
            "ok"
        );
    }
}

#[test]
fn a_single_buddhist_era_needs_no_year_getter() {
    for calendar_name in ["buddhist", "roc"] {
        let dates = linguini_cldr::compiled_date_formatting("en").unwrap();
        let calendar = linguini_cldr::compiled_calendar_formatting("en", calendar_name).unwrap();
        let plan = linguini_codegen::DatePatternPlan::new("en", "G", &calendar).unwrap();
        let compiled = project_date_parts(&plan, &dates, "formatEra", "en", &mut DateTables::new());
        let source = compiled.render("formatEra", false);
        let script = format!(
            r#"
import assert from 'node:assert/strict';
{source}
{helpers}
const date=new Date(0),failure=new Error('year');let reads=0;
date.getUTCFullYear=()=>{{reads++;throw failure}};
if({single}){{assert.equal(formatEra(date),'BE');assert.equal(reads,0)}}
else{{assert.throws(()=>formatEra(date),error=>error===failure);assert.equal(reads,1)}}
assert.throws(()=>formatEra(new Date(NaN)),RangeError);
console.log('ok');
"#,
            helpers = date_formatter_helpers(false),
            single = calendar_name == "buddhist"
        );
        assert_eq!(execute(&script), "ok");
    }
}

#[test]
fn indian_calculations_follow_selected_fields() {
    for (skeleton, required, absent) in [
        ("G", "Śaka", "getUTCFullYear"),
        ("Hm", "getUTCHours", "startYear"),
        ("g", "julianDay", "startYear"),
        ("uuuu", "yearMagnitude", "dayOfYear"),
        ("rrrr", "relatedYear", "dayOfYear"),
        ("DDD", "dayOfYear", "afterChaitra"),
        ("MMM", "indianMonth", "indianDay"),
        ("W", "indianDay", "indianMonth"),
        ("Y", "weekYear", "weekNumber"),
        ("ww", "weekNumber", "weekYear"),
        ("GyMd", "indianDay", "weekAnchor"),
    ] {
        let selected = request(
            IrFormatterKind::Date,
            &[("calendar", "indian"), ("skeleton", skeleton)],
        );
        let source = formatter_data_declaration("en", &[selected], false);
        assert!(source.contains(required), "{skeleton}: {required}");
        for unused in [
            absent,
            "getWeekYear(",
            "japaneseEra(",
            "Intl.",
            "availableFormats",
        ] {
            assert!(!source.contains(unused), "{skeleton}: {unused}");
        }
    }
}

#[test]
fn japanese_helpers_follow_field_demand_and_are_shared_across_requests() {
    let time = request(
        IrFormatterKind::Date,
        &[("calendar", "japanese"), ("time_style", "short")],
    );
    let time_only = formatter_data_declaration("ja", std::slice::from_ref(&time), false);
    assert!(!time_only.contains("japaneseEra"));
    assert!(!time_only.contains("japaneseYearOffsets"));
    for absent in [
        "令和",
        "平成",
        "getUTCFullYear",
        "getUTCMonth",
        "getUTCDate",
    ] {
        assert!(!time_only.contains(absent), "{absent}");
    }
    let requests = [
        time,
        request(
            IrFormatterKind::Date,
            &[("calendar", "japanese"), ("style", "full")],
        ),
        request(
            IrFormatterKind::Date,
            &[("calendar", "japanese"), ("skeleton", "Gy")],
        ),
    ];
    let source = formatter_data_declaration("ja", &requests, false);
    assert_eq!(source.matches("function japaneseEra(").count(), 1);
    assert_eq!(source.matches("const japaneseYearOffsets =").count(), 1);
    for absent in [
        "DateTimeFormat",
        "jpanyear",
        "eraAbbr",
        "eraNames",
        "while (",
        "findIndex(",
        "binarySearch",
    ] {
        assert!(!source.contains(absent), "{absent}");
    }
}

#[test]
fn mixed_iso_week_helpers_follow_distinct_selected_rules() {
    let regular = request(IrFormatterKind::Date, &[("skeleton", "yMMM")]);
    let iso = request(
        IrFormatterKind::Date,
        &[("calendar", "iso8601"), ("skeleton", "yMMM")],
    );
    for locale in ["gd", "gd-u-rg-uszzzz"] {
        for requests in [
            [regular.clone(), iso.clone()],
            [iso.clone(), regular.clone()],
        ] {
            let source = formatter_data_declaration(locale, &requests, true);
            assert_eq!(source.matches("function getWeekYear(").count(), 1);
            assert_eq!(
                source.matches("function getWeekYearSunday4Days(").count(),
                usize::from(locale != "gd")
            );
            for absent in ["\"iso8601\"", "weekData", "firstDay", "minDays", "Intl."] {
                assert!(!source.contains(absent), "{locale}: {absent}");
            }
            if locale != "gd" && requests[0] == regular {
                let path = Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join("../../tests/fixtures/golden/snapshots/js-date/iso-week.js");
                if std::env::var_os("LINGUINI_UPDATE_SNAPSHOTS").is_some() {
                    std::fs::write(&path, &source).unwrap();
                }
                assert_eq!(source, std::fs::read_to_string(path).unwrap());
            }
        }
    }
    for arguments in [
        vec![("calendar", "iso8601"), ("skeleton", "yyyyMMdd")],
        vec![("calendar", "iso8601"), ("skeleton", "MMMMW")],
        vec![("calendar", "iso8601"), ("skeleton", "yw")],
    ] {
        let source =
            formatter_data_declaration("en", &[request(IrFormatterKind::Date, &arguments)], false);
        assert!(!source.contains("function getWeekYear"));
    }
}

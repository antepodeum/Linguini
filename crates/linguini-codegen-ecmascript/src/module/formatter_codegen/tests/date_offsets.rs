use super::*;

#[test]
fn fixed_offsets_execute_pinned_icu_calendar_clock_zone_and_week_outcomes() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/codegen/date-offsets.json"
    )))
    .unwrap();
    let mut script = String::from("import assert from 'node:assert/strict';\nIntl.DateTimeFormat=class{constructor(){throw Error('no host formatter')}};\n");
    for (index, case) in corpus["cases"].as_array().unwrap().iter().enumerate() {
        let locale = case["locale"].as_str().unwrap();
        let arguments = case["arguments"]
            .as_object()
            .unwrap()
            .iter()
            .map(|(key, value)| (key.as_str(), value.as_str().unwrap()))
            .collect::<Vec<_>>();
        let selected = request(IrFormatterKind::Date, &arguments);
        let name = formatter_binding(&selected);
        let source = formatter_data_declaration(locale, &[selected], false);
        for absent in [
            "Intl.",
            "hourFormat",
            "gmtFormat",
            "availableFormats",
            "\"time_zone\"",
            "UtcOffset",
            "getTimezoneOffset",
        ] {
            assert!(!source.contains(absent), "{index}/{absent}");
        }
        script.push_str(&format!(r#"{{
{source}
for(const zone of ['UTC','America/Los_Angeles','Asia/Kolkata']) {{
 process.env.TZ=zone;
 for(const sample of {samples}) assert.equal({name}(sample.input),sample.expected,'case {index}/'+sample.iso+'/'+zone);
}}
}}
"#, samples=case["samples"]));
    }
    script.push_str("console.log('ok');\n");
    assert_eq!(execute(&script), "ok");
}

fn raw_runtime(pattern: &str, offset: &str) -> String {
    let locale = "en-GB";
    let dates = compiled_date_formatting(locale).unwrap();
    let calendar = linguini_cldr::compiled_calendar_formatting(locale, "gregory").unwrap();
    let plan = linguini_codegen::DatePatternPlan::with_utc_offset(
        locale,
        pattern,
        &calendar,
        linguini_codegen::UtcOffset::parse(offset).unwrap(),
    )
    .unwrap();
    let compiled = project_date_parts(
        &plan,
        &dates,
        "formatOffset",
        locale,
        &mut DateTables::new(),
    );
    let mut source = compiled.render("formatOffset", false);
    assert!(!source.contains("new Date"));
    source.push_str(&crate::templates::render("date_helpers",minijinja::context! {padding => compiled.helpers.padding, month_days => compiled.helpers.month_days}));
    if let Some(week) = compiled.helpers.week_year {
        source.push_str(
            &super::super::super::formatter_helpers::week_year_parts_formatter_helper(
                "getWeekYearFromParts",
                week,
            ),
        );
    }
    source
}

#[test]
fn offset_demand_keeps_getters_single_and_omits_unused_clock_calendar_and_allocations() {
    let mut script = String::from("import assert from 'node:assert/strict';\n");
    for offset in ["+05:30", "-08:00", "+00:45", "-00:30", "+23:59", "-23:59"] {
        let fractional = linguini_codegen::UtcOffset::parse(offset)
            .unwrap()
            .minutes()
            % 60
            != 0;
        for (pattern, reads) in [
            ("ss.SSS", [1, 0, 0, 0, 0, 0, 0, 1, 1]),
            ("mm", [1, 0, 0, 0, 0, 0, 1, 0, 0]),
            ("HH", [1, 0, 0, 0, 0, 1, usize::from(fractional), 0, 0]),
            ("EEEE", [1, 0, 0, 0, 1, 1, usize::from(fractional), 0, 0]),
            ("yyyy-MM-dd HH:mm:ss.SSS", [1, 1, 1, 1, 0, 1, 1, 1, 1]),
            (
                "yyyy Y G",
                [1, 1, 1, 1, 1, 1, usize::from(fractional), 0, 0],
            ),
        ] {
            let source = raw_runtime(pattern, offset);
            if offset.starts_with('+') {
                for redundant in [
                    "shiftedMinutes + 60",
                    "shiftedHours + 24",
                    "localDayOffset + 7",
                ] {
                    assert!(
                        !source.contains(redundant),
                        "{pattern}/{offset}: {redundant}"
                    );
                }
            }
            if pattern == "mm" && fractional {
                let minutes = linguini_codegen::UtcOffset::parse(offset)
                    .unwrap()
                    .minutes()
                    .rem_euclid(60);
                assert!(source.contains(&format!("(date.getUTCMinutes() + {minutes}) % 60")));
            }
            script.push_str(&format!(r#"{{
{source}
const NativeDate=Date;const date=new NativeDate('2024-12-31T23:45:56.123Z');
const names=['getTime','getUTCFullYear','getUTCMonth','getUTCDate','getUTCDay','getUTCHours','getUTCMinutes','getUTCSeconds','getUTCMilliseconds'];
const reads=names.map(()=>0);
for(const [index,name] of names.entries()) {{const original=date[name];date[name]=function(){{reads[index]++;return original.call(this)}};}}
let allocations=0;globalThis.Date=new Proxy(NativeDate,{{construct(target,args){{allocations++;return Reflect.construct(target,args)}}}});
try {{formatOffset(date);}} finally {{globalThis.Date=NativeDate;}}
assert.deepEqual(reads,{reads},'{pattern}/{offset}');assert.equal(allocations,0);
const failure=new Error('caller getter');date.getTime=()=>{{throw failure}};
assert.throws(()=>formatOffset(date),error=>error===failure);assert.throws(()=>formatOffset(new Date(NaN)),RangeError);
}}
"#, reads=serde_json::to_string(&reads).unwrap()));
        }
    }
    script.push_str("console.log('ok');\n");
    assert_eq!(execute(&script), "ok");
}

#[test]
fn offsets_that_cannot_affect_retained_fields_share_one_complete_body() {
    for (skeleton, offsets) in [
        ("mmssSSS", ["+05:00", "-08:00"]),
        ("mmss", ["+05:00", "-08:00"]),
    ] {
        let requests = offsets.map(|offset| {
            request(
                IrFormatterKind::Date,
                &[("skeleton", skeleton), ("time_zone", offset)],
            )
        });
        let names = requests.each_ref().map(formatter_binding);
        let source = formatter_data_declaration("en", &requests, true);
        assert_eq!(source.matches("function formatDate").count(), 1);
        assert!(!source.contains("shiftedHours"));
        let script = format!(
            r#"
import assert from 'node:assert/strict';
const module=await import('data:text/javascript,'+encodeURIComponent({source}));
assert.equal(module[{first:?}],module[{second:?}]);
let reads=0;const date=new Date('2024-01-01T23:45:56Z'),original=date.getTime.bind(date);
date.getTime=()=>{{reads++;return original()}};
assert.equal(module[{first:?}](date),{expected:?});assert.equal(module[{second:?}](date),{expected:?});assert.equal(reads,2);
console.log('ok');
"#,
            source = crate::ecmascript::string_literal(&source),
            first = names[0],
            second = names[1],
            expected = if skeleton == "mmssSSS" {
                "45:56.000"
            } else {
                "45:56"
            }
        );
        assert_eq!(execute(&script), "ok");
    }
}

#[test]
fn iso_offset_skeletons_emit_validated_literals_for_every_width() {
    // ICU 78.3 DateTimePatternGenerator and SimpleDateFormat, including whole-hour elision.
    let skeletons = [
        "X", "XX", "XXX", "XXXX", "XXXXX", "x", "xx", "xxx", "xxxx", "xxxxx", "Z", "ZZ", "ZZZ",
        "ZZZZZ",
    ];
    let mut script = String::from("import assert from 'node:assert/strict';\n");
    for (offset, expected) in [
        (
            "UTC",
            [
                "Z", "Z", "Z", "Z", "Z", "+00", "+0000", "+00:00", "+0000", "+00:00", "+0000",
                "+0000", "+0000", "Z",
            ],
        ),
        (
            "+05:30",
            [
                "+0530", "+0530", "+05:30", "+0530", "+05:30", "+0530", "+0530", "+05:30", "+0530",
                "+05:30", "+0530", "+0530", "+0530", "+05:30",
            ],
        ),
        (
            "-08:00",
            [
                "-08", "-0800", "-08:00", "-0800", "-08:00", "-08", "-0800", "-08:00", "-0800",
                "-08:00", "-0800", "-0800", "-0800", "-08:00",
            ],
        ),
    ] {
        let requests = skeletons.map(|skeleton| {
            request(
                IrFormatterKind::Date,
                &[("skeleton", skeleton), ("time_zone", offset)],
            )
        });
        let source = formatter_data_declaration("ar-EG", &requests, true);
        assert!(
            source.contains("  coerceDate(value);\n  return "),
            "{source}"
        );
        for absent in [
            "const date = coerceDate(value)",
            "getUTC",
            "shiftedHours",
            "replaceDigits",
        ] {
            assert!(!source.contains(absent), "{offset}/{absent}: {source}");
        }
        let url = crate::ecmascript::string_literal(&source);
        script.push_str(&format!(
            "{{const f = await import('data:text/javascript,'+encodeURIComponent({url}));\n"
        ));
        for (request, expected) in requests.iter().zip(expected) {
            let name = formatter_binding(request);
            script.push_str(&format!(r#"
for (const date of [0, -8640000000000000, 8640000000000000, new Date(0), "0000-01-01"]) assert.equal(f.{name}(date),{expected:?});
assert.throws(() => f.{name}(new Date(NaN)), RangeError);
"#));
        }
        script.push_str("}\n");
    }
    script.push_str("console.log('ok');\n");
    assert_eq!(execute(&script), "ok");
}

#[test]
fn localized_offset_skeletons_emit_only_a_label_after_date_validation() {
    let mut script = String::from("import assert from 'node:assert/strict';\n");
    for (locale, offset, short, long) in [
        ("en", "UTC", "GMT", "GMT"),
        ("fr", "-08:00", "UTC−8", "UTC−08:00"),
        ("ar-EG", "+05:30", "غرينتش+٥:٣٠", "غرينتش+٠٥:٣٠"),
    ] {
        for (skeleton, expected) in [("O", short), ("OOOO", long), ("ZZZZ", long)] {
            let selected = request(
                IrFormatterKind::Date,
                &[("skeleton", skeleton), ("time_zone", offset)],
            );
            let name = formatter_binding(&selected);
            let source = formatter_data_declaration(locale, &[selected], false);
            let literal = crate::ecmascript::string_literal(expected);
            assert!(
                source.contains(&format!("  coerceDate(value);\n  return {literal};")),
                "{source}"
            );
            script.push_str(&format!("{{\n{source}assert.equal({name}(0),{literal});assert.throws(() => {name}(NaN), RangeError);\n}}\n"));
        }
    }
    script.push_str("console.log('ok');\n");
    assert_eq!(execute(&script), "ok");
}

#[test]
fn clocks_with_fixed_offsets_preserve_pinned_zone_placement_and_digits() {
    // ICU 78.3, epoch 123 ms, +05:30. This includes a prefixed zone, square brackets,
    // a localized fractional separator, a localized day period, and date/time composition.
    let mut script = String::from("import assert from 'node:assert/strict';\n");
    for (locale, skeleton, expected) in [
        ("en", "z", "GMT+5:30"),
        ("en", "zz", "GMT+5:30"),
        ("en", "zzz", "GMT+5:30"),
        ("en", "zzzz", "GMT+05:30"),
        ("en", "v", "GMT+5:30"),
        ("en", "vvvv", "GMT+05:30"),
        ("en", "Kmz", "5:30\u{202f}AM GMT+5:30"),
        ("en", "kmXXX", "05:30 +05:30"),
        ("ja", "BhmVV", "朝5:30 GMT+05:30"),
        ("ja", "Hmszzzz", "5時30分00秒 GMT+05:30"),
        ("ja", "Hmsvvvv", "5:30:00 GMT+05:30"),
        ("zh-TW", "Hmz", "05:30 [GMT+5:30]"),
        ("zh", "Hmsvvvv", "GMT+05:3005:30:00"),
        ("zh", "Hmszzzz", "GMT+05:30 05:30:00"),
        ("en", "msXXX", "30:00 +05:30"),
        ("zh", "msSSSXXX", "+05:3030:00.123"),
        ("en", "yMdmsSSSXXX", "1/1/1970, 30:00.123 +05:30"),
        ("zh", "mmO", "GMT+5:3030"),
        ("en", "ssO", "0 GMT+5:30"),
        ("en", "HmXXX", "05:30 +05:30"),
        ("zh-TW", "HmO", "05:30 [GMT+5:30]"),
        ("zh", "HmsOOOO", "GMT+05:3005:30:00"),
        ("ja", "HmsZZZZ", "5:30:00 GMT+05:30"),
        ("fr", "yMdHmsSSSOOOO", "01/01/1970 05:30:00,123 UTC+05:30"),
        ("ar-EG", "HmO", "٠٥:٣٠ غرينتش+٥:٣٠"),
        ("zh", "HmsXXX", "+05:3005:30:00"),
        ("zh", "HHmmssXXX", "+05:30 05:30:00"),
        ("ja", "HmsX", "5時30分00秒 +0530"),
        ("zh-TW", "HmXXX", "05:30 [+05:30]"),
        ("ru", "hX", "5\u{202f}AM, +0530"),
        ("fi", "HHmmXX", "5.30 +0530"),
        (
            "ar-EG",
            "yMdHmsSSSXXX",
            "١\u{200f}/١\u{200f}/١٩٧٠، ٠٥:٣٠:٠٠٫١٢٣ +05:30",
        ),
        ("ja", "hmxxx", "午前5:30 +05:30"),
        ("fr", "yMdHHmmXXX", "01/01/1970 05:30 +05:30"),
    ] {
        let selected = request(
            IrFormatterKind::Date,
            &[("skeleton", skeleton), ("time_zone", "+05:30")],
        );
        let name = formatter_binding(&selected);
        let source = formatter_data_declaration(locale, &[selected], false);
        script.push_str(&format!(
            "{{\n{source}assert.equal({name}(123),{});\n}}\n",
            crate::ecmascript::string_literal(expected)
        ));
    }
    script.push_str("console.log('ok');\n");
    assert_eq!(execute(&script), "ok");
}

use super::*;

#[test]
fn unused_calendar_year_policies_share_ordinal_bodies_without_sharing_calls() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/codegen/date-weekday-in-month.json"
    )))
    .unwrap();
    let mut groups = std::collections::BTreeMap::<_, Vec<_>>::new();
    for case in corpus["cases"].as_array().unwrap() {
        groups
            .entry((
                case["locale"].as_str().unwrap(),
                case["arguments"]["time_zone"].as_str().unwrap(),
            ))
            .or_default()
            .push(case);
    }
    let mut script = String::from("import assert from 'node:assert/strict';\n");
    for ((locale, offset), cases) in groups {
        let requests = cases
            .iter()
            .map(|case| {
                request(
                    IrFormatterKind::Date,
                    &[
                        ("calendar", case["arguments"]["calendar"].as_str().unwrap()),
                        ("time_zone", offset),
                        ("skeleton", "F"),
                    ],
                )
            })
            .collect::<Vec<_>>();
        let names = requests.iter().map(formatter_binding).collect::<Vec<_>>();
        for reversed in [false, true] {
            let mut requests = requests.clone();
            if reversed {
                requests.reverse();
            }
            for exported in [false, true] {
                let mut source = formatter_data_declaration(locale, &requests, exported);
                assert_eq!(
                    source.matches("function formatDate").count(),
                    1,
                    "{locale}/{offset}"
                );
                if !exported {
                    source.push_str(&format!("\nexport {{{}}};\n", names.join(", ")));
                }
                script.push_str(&format!(r#"{{
const module=await import('data:text/javascript,'+encodeURIComponent({source}));
const calls={names}.map(name=>module[name]);
assert.equal(calls.length,5);
assert.ok(calls.every(call=>call===calls[0]));
for(const sample of {samples}) {{
 const date=new Date(sample.input);let dayReads=0,timeReads=0;
 const day=date.getUTCDate.bind(date),time=date.getTime.bind(date);
 date.getUTCDate=()=>{{dayReads++;return day()}};
 date.getTime=()=>{{timeReads++;return time()}};
 for(const [index,call] of calls.entries()) {{
  assert.equal(call(sample.input),{cases}[index].samples.find(other=>other.input===sample.input).expected);
  assert.equal(call(date),sample.expected);
 }}
 assert.equal(dayReads,5);assert.equal(timeReads,5);
}}
const failure=new Error('caller day'),date=new Date(0);date.getUTCDate=()=>{{throw failure}};
for(const call of calls) {{
 assert.throws(()=>call(date),error=>error===failure);
 assert.throws(()=>call(new Date(NaN)),RangeError);
}}
}}
"#,
                    source=crate::ecmascript::string_literal(&source),
                    names=serde_json::to_string(&names).unwrap(),samples=cases[0]["samples"],
                    cases=serde_json::to_string(&cases).unwrap(),
                ));
            }
        }
    }
    script.push_str("console.log('ok');\n");
    assert_eq!(execute(&script), "ok");
}

#[test]
fn equal_complete_date_plans_share_bodies_and_keep_each_call_observable() {
    let mut script = String::from("import assert from 'node:assert/strict';\nIntl.DateTimeFormat=class{constructor(){throw Error('no host formatter')}};\n");
    for (locale, skeleton, expected, shared) in [
        ("en", "yMMM", ["Jan 2021", "Jan 2021"], true),
        ("gd", "yMMM", ["Faoi 2020", "Faoi 2020"], true),
        ("gd-u-rg-uszzzz", "yMMM", ["Faoi 2021", "Faoi 2020"], false),
        ("en-GB", "yw", ["week 53 of 2020", "week 53 of 2020"], true),
        ("en", "yw", ["week 1 of 2021", "week 53 of 2020"], false),
        (
            "en-GB",
            "MMMMW",
            ["week 0 of January", "week 0 of January"],
            true,
        ),
    ] {
        let regular = request(IrFormatterKind::Date, &[("skeleton", skeleton)]);
        let iso = request(
            IrFormatterKind::Date,
            &[("calendar", "iso8601"), ("skeleton", skeleton)],
        );
        let names = [formatter_binding(&regular), formatter_binding(&iso)];
        for requests in [
            [regular.clone(), iso.clone()],
            [iso.clone(), regular.clone()],
        ] {
            for exported in [false, true] {
                let mut source = formatter_data_declaration(locale, &requests, exported);
                assert_eq!(
                    source.matches("function formatDate").count(),
                    if shared { 1 } else { 2 },
                    "{locale}/{skeleton}/{exported}"
                );
                if exported && locale == "en" && skeleton == "yMMM" && requests[0] == regular {
                    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
                        .join("../../tests/fixtures/golden/snapshots/js-date/date-sharing.js");
                    if std::env::var_os("LINGUINI_UPDATE_SNAPSHOTS").is_some() {
                        std::fs::write(&path, &source).unwrap();
                    }
                    assert_eq!(source, std::fs::read_to_string(path).unwrap());
                }
                if !exported {
                    source.push_str(&format!("\nexport {{{}, {}}};\n", names[0], names[1]));
                }
                script.push_str(&format!(
                    r#"
{{
const module=await import('data:text/javascript,'+encodeURIComponent({source}));
const calls={names}.map(name=>module[name]);
assert.equal(calls[0]===calls[1],{shared});
let yearReads=0,timeReads=0;
const date=new Date('2021-01-01'),year=date.getUTCFullYear.bind(date),time=date.getTime.bind(date);
date.getUTCFullYear=()=>{{yearReads++;return year()}};
date.getTime=()=>{{timeReads++;return time()}};
for(const [index,call] of calls.entries()) assert.equal(call(date),{expected}[index]);
assert.equal(timeReads,2);assert.equal(yearReads,{year_reads});
const failure=new Error('caller date getter');date.getTime=()=>{{throw failure}};
for(const call of calls) {{
 assert.throws(()=>call(date),error=>error===failure);
 assert.throws(()=>call(new Date(NaN)),RangeError);
}}
}}
"#,
                    source = crate::ecmascript::string_literal(&source),
                    names = serde_json::to_string(&names).unwrap(),
                    expected = serde_json::to_string(&expected).unwrap(),
                    year_reads = if skeleton == "MMMMW" { 0 } else { 2 }
                ));
            }
        }
    }
    script.push_str("console.log('ok');\n");
    assert_eq!(execute(&script), "ok");
}

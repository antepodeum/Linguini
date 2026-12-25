use super::*;
use crate::test_runtime::root_project_files;

#[test]
fn width_matched_defaults_functions_and_forms_execute_in_every_module_shape() {
    assert_project_skeletons(
        include_str!("../../../../tests/fixtures/codegen/date-skeleton-widths.json"),
        include_str!("../../../../tests/fixtures/codegen/date-skeleton-widths/schema.lgs"),
        include_str!("../../../../tests/fixtures/codegen/date-skeleton-widths/en.lgl"),
        ["yMMMMd", "yyyyMMdd", "HHmm"],
        2,
        Some("js-skeleton-widths"),
    );
}

#[test]
fn composed_defaults_functions_and_forms_execute_in_every_module_shape() {
    assert_project_skeletons(
        include_str!("../../../../tests/fixtures/codegen/date-skeleton-composition.json"),
        include_str!("../../../../tests/fixtures/codegen/date-skeleton-composition/schema.lgs"),
        include_str!("../../../../tests/fixtures/codegen/date-skeleton-composition/en.lgl"),
        ["yMMMMdhm", "yyyyMMddHHmm", "yMMMMEEEEdhm"],
        3,
        Some("js-skeleton-composition"),
    );
}

#[test]
fn fractional_defaults_functions_and_forms_execute_in_every_module_shape() {
    assert_project_skeletons(
        include_str!("../../../../tests/fixtures/codegen/date-skeleton-fractions.json"),
        include_str!("../../../../tests/fixtures/codegen/date-skeleton-fractions/schema.lgs"),
        include_str!("../../../../tests/fixtures/codegen/date-skeleton-fractions/en.lgl"),
        ["HmsSSS", "mmssSSSSS", "yyyyMMddHHmmssSSSSS"],
        1,
        Some("js-skeleton-fractions"),
    );
}

fn assert_project_skeletons(
    source: &str,
    schema: &str,
    locale_source: &str,
    skeletons: [&str; 3],
    year_reads: usize,
    golden_directory: Option<&str>,
) {
    assert_project_requests(
        PROJECT_LOCALES,
        source,
        schema,
        locale_source,
        skeletons.map(|skeleton| serde_json::json!({"skeleton":skeleton})),
        year_reads,
        golden_directory,
    );
}

#[test]
fn calendar_defaults_functions_and_forms_execute_in_every_module_shape() {
    assert_project_requests(
        PROJECT_LOCALES,
        include_str!("../../../../tests/fixtures/codegen/date-calendars.json"),
        include_str!("../../../../tests/fixtures/codegen/date-calendars/schema.lgs"),
        include_str!("../../../../tests/fixtures/codegen/date-calendars/en.lgl"),
        [
            serde_json::json!({"calendar":"buddhist","skeleton":"GyyyyMMdd"}),
            serde_json::json!({"calendar":"roc","skeleton":"Gy"}),
            serde_json::json!({"calendar":"buddhist","skeleton":"GyyyyMMddHmsSSS"}),
        ],
        3,
        Some("js-calendars"),
    );
}

#[test]
fn japanese_defaults_functions_and_forms_execute_in_every_module_shape() {
    assert_project_requests(
        PROJECT_LOCALES,
        include_str!("../../../../tests/fixtures/codegen/date-japanese.json"),
        include_str!("../../../../tests/fixtures/codegen/date-japanese/schema.lgs"),
        include_str!("../../../../tests/fixtures/codegen/date-japanese/en.lgl"),
        [
            serde_json::json!({"calendar":"japanese","skeleton":"Gy"}),
            serde_json::json!({"calendar":"japanese","skeleton":"GyyyyMMdd"}),
            serde_json::json!({"calendar":"japanese","style":"full"}),
        ],
        3,
        Some("js-japanese"),
    );
}

#[test]
fn mixed_iso_defaults_functions_and_forms_execute_in_every_module_shape() {
    assert_project_requests(
        PROJECT_LOCALES,
        include_str!("../../../../tests/fixtures/codegen/date-iso.json"),
        include_str!("../../../../tests/fixtures/codegen/date-iso/schema.lgs"),
        include_str!("../../../../tests/fixtures/codegen/date-iso/en.lgl"),
        [
            serde_json::json!({"calendar":"iso8601","skeleton":"yMMM"}),
            serde_json::json!({"calendar":"gregory","skeleton":"yMMM"}),
            serde_json::json!({"calendar":"iso8601","style":"full"}),
        ],
        3,
        Some("js-iso"),
    );
}

#[test]
fn mixed_fixed_offsets_execute_in_all_module_shapes_with_typed_defaults_and_forms() {
    assert_project_requests(
        PROJECT_LOCALES,
        include_str!("../../../../tests/fixtures/codegen/date-offsets.json"),
        include_str!("../../../../tests/fixtures/codegen/date-offsets/schema.lgs"),
        include_str!("../../../../tests/fixtures/codegen/date-offsets/en.lgl"),
        [
            serde_json::json!({"calendar":"gregory","time_zone":"+05:30","skeleton":"Hm"}),
            serde_json::json!({"calendar":"buddhist","time_zone":"-00:30","skeleton":"GyyyyMMdd"}),
            serde_json::json!({"calendar":"iso8601","time_zone":"+23:59","skeleton":"yw"}),
        ],
        2,
        None,
    );
}

#[test]
fn numeric_weekdays_execute_every_module_shape_with_defaults_and_callable_forms() {
    assert_project_requests(
        PROJECT_LOCALES,
        include_str!("../../../../tests/fixtures/codegen/date-weekdays.json"),
        include_str!("../../../../tests/fixtures/codegen/date-weekdays/schema.lgs"),
        include_str!("../../../../tests/fixtures/codegen/date-weekdays/en.lgl"),
        [
            serde_json::json!({"calendar":"gregory","time_zone":"UTC","skeleton":"ee"}),
            serde_json::json!({"calendar":"gregory","time_zone":"UTC","skeleton":"c"}),
            serde_json::json!({"calendar":"iso8601","time_zone":"+05:30","skeleton":"cc"}),
        ],
        0,
        None,
    );
}

const PROJECT_LOCALES: &[&str] = &["en", "ru", "gd", "zh", "ar-EG", "ff-Adlm", "ja"];

#[test]
fn indian_calendar_and_week_forms_execute_in_every_module_shape() {
    assert_project_requests(
        &["en", "hi", "fr", "ar-EG"],
        include_str!("../../../../tests/fixtures/codegen/date-indian.json"),
        include_str!("../../../../tests/fixtures/codegen/date-indian/schema.lgs"),
        include_str!("../../../../tests/fixtures/codegen/date-indian/en.lgl"),
        ["GyMd", "yw", "MMMMW"]
            .map(|skeleton| serde_json::json!({"calendar":"indian", "skeleton":skeleton})),
        3,
        None,
    );
}

fn assert_project_requests(
    locales: &[&str],
    source: &str,
    schema: &str,
    locale_source: &str,
    selectors: [serde_json::Value; 3],
    year_reads: usize,
    golden_directory: Option<&str>,
) {
    let corpus: serde_json::Value = serde_json::from_str(source).unwrap();
    for locale in locales.iter().copied().chain(
        [
            "gd-u-rg-uszzzz",
            "en-US-u-fw-sun",
            "en-AU-u-rg-afzzzz",
            "en-u-ca-buddhist",
        ]
        .into_iter()
        .filter(|locale| {
            corpus["cases"]
                .as_array()
                .unwrap()
                .iter()
                .any(|case| case["locale"] == *locale)
        }),
    ) {
        let (files, physical) = root_project_files(locale, schema, locale_source);
        let selected = selectors.each_ref().map(|selector| {
            corpus["cases"]
                .as_array()
                .unwrap()
                .iter()
                .find(|case| {
                    case["locale"] == locale
                        && match case.get("arguments") {
                            Some(arguments) => arguments == selector,
                            None => {
                                selector.as_object().unwrap().len() == 1
                                    && case["skeleton"] == selector["skeleton"]
                            }
                        }
                })
                .unwrap()
        });
        let samples = selected[0]["samples"]
            .as_array()
            .unwrap()
            .iter()
            .map(|sample| {
                let expected = selected
                    .iter()
                    .map(|case| {
                        case["samples"]
                            .as_array()
                            .unwrap()
                            .iter()
                            .find(|candidate| candidate["input"] == sample["input"])
                            .unwrap()["expected"]
                            .as_str()
                            .unwrap()
                    })
                    .collect::<Vec<_>>()
                    .join("|");
                serde_json::json!({"input":sample["input"],"expected":expected})
            })
            .collect::<Vec<_>>();
        let script = format!(
            r#"
import assert from 'node:assert/strict';
const ordinary=(await import('./locales/{locale}.js')).root;
const physical=(await import({physical:?})).message;
const standalone=(await import('./standalone.js')).message;
Intl.DateTimeFormat=class{{constructor(){{throw Error('no host formatter')}}}};
for(const root of [ordinary,physical,standalone]){{
 for(const sample of {samples}){{
  assert.equal(root(sample.input,sample.input,'receipt'),sample.expected);
  assert.equal(root({{primary:sample.input,value:sample.input,mode:'receipt'}}),sample.expected);
  let reads=0,fractionReads=0;const date=new Date(sample.input);const year=date.getUTCFullYear.bind(date),fraction=date.getUTCMilliseconds.bind(date);
  date.getUTCFullYear=()=>{{reads++;return year()}};
  date.getUTCMilliseconds=()=>{{fractionReads++;return fraction()}};
  assert.equal(root(date,date,'receipt'),sample.expected);assert.equal(reads,{year_reads});assert.equal(fractionReads,{fraction_reads});
 }}
 const failure=new Error('date getter');const date=new Date(0);date[{failure_getter:?}]=()=>{{throw failure}};
 assert.throws(()=>root(date,date,'receipt'),error=>error===failure);
 assert.throws(()=>root(NaN,0,'receipt'),RangeError);
}}
console.log('ok');
"#,
            samples = serde_json::to_string(&samples).unwrap(),
            failure_getter = if year_reads == 0 {
                "getUTCDay"
            } else {
                "getUTCFullYear"
            },
            fraction_reads = selectors
                .iter()
                .filter(|selector| selector["skeleton"]
                    .as_str()
                    .is_some_and(|skeleton| skeleton.contains('S')))
                .count()
        );
        assert_eq!(execute_project(&files, &script), "ok");
        if let Some(golden_directory) = golden_directory.filter(|_| locale == "en") {
            let directory = Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../tests/fixtures/golden/snapshots")
                .join(golden_directory);
            if std::env::var_os("LINGUINI_UPDATE_SNAPSHOTS").is_some() {
                fs::create_dir_all(&directory).unwrap();
            }
            for path in ["shared.js", "shared.d.ts", "standalone.js"] {
                let contents = &files
                    .iter()
                    .find(|file| file.path == path)
                    .unwrap()
                    .contents;
                if std::env::var_os("LINGUINI_UPDATE_SNAPSHOTS").is_some() {
                    fs::write(directory.join(path), contents).unwrap();
                }
                assert_eq!(&fs::read_to_string(directory.join(path)).unwrap(), contents);
            }
        }
    }
}

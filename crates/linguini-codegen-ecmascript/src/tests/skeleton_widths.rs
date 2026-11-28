use super::*;
use crate::test_runtime::root_project_files;

#[test]
fn width_matched_defaults_functions_and_forms_execute_in_every_module_shape() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../tests/fixtures/codegen/date-skeleton-widths.json"
    ))
    .unwrap();
    for locale in ["en", "ru", "gd", "zh", "ar-EG", "ff-Adlm"] {
        let (files, physical) = root_project_files(
            locale,
            include_str!("../../../../tests/fixtures/codegen/date-skeleton-widths/schema.lgs"),
            include_str!("../../../../tests/fixtures/codegen/date-skeleton-widths/en.lgl"),
        );
        let selected = ["yMMMMd", "yyyyMMdd", "HHmm"].map(|skeleton| {
            corpus["cases"]
                .as_array()
                .unwrap()
                .iter()
                .find(|case| case["locale"] == locale && case["skeleton"] == skeleton)
                .unwrap()
        });
        let samples = selected[0]["samples"]
            .as_array()
            .unwrap()
            .iter()
            .enumerate()
            .map(|(index, sample)| {
                let expected = selected
                    .iter()
                    .map(|case| case["samples"][index]["expected"].as_str().unwrap())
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
  let reads=0;const date=new Date(sample.input);const year=date.getUTCFullYear.bind(date);
  date.getUTCFullYear=()=>{{reads++;return year()}};
  assert.equal(root(date,date,'receipt'),sample.expected);assert.equal(reads,2);
 }}
 const failure=new Error('date getter');const date=new Date(0);date.getUTCFullYear=()=>{{throw failure}};
 assert.throws(()=>root(date,date,'receipt'),error=>error===failure);
 assert.throws(()=>root(NaN,0,'receipt'),RangeError);
}}
console.log('ok');
"#,
            samples = serde_json::to_string(&samples).unwrap()
        );
        assert_eq!(execute_project(&files, &script), "ok");
        if locale == "en" {
            let directory = Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../tests/fixtures/golden/snapshots/js-skeleton-widths");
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

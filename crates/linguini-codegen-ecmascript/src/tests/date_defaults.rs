use super::*;
use crate::test_runtime::root_project_files;

#[test]
fn equivalent_date_defaults_share_one_formatter_without_erasing_time_or_skeleton() {
    for locale in ["en", "ru", "gd", "ar-EG"] {
        let (files, physical) = root_project_files(
            locale,
            include_str!("../../../../tests/fixtures/codegen/date-defaults/schema.lgs"),
            include_str!("../../../../tests/fixtures/codegen/date-defaults/en.lgl"),
        );
        for path in [
            format!("locales/{locale}/_runtime.js"),
            "standalone.js".into(),
        ] {
            let code = &files
                .iter()
                .find(|file| file.path == path)
                .unwrap()
                .contents;
            assert_eq!(
                code.matches("function formatDate(").count(),
                1,
                "{locale}/{path}"
            );
            assert_eq!(
                code.matches("function formatDate_").count(),
                3,
                "{locale}/{path}"
            );
            assert!(!code.contains("function formatDate_style_medium("));
        }
        let script = format!(
            r#"
import assert from 'node:assert/strict';
const ordinary=(await import('./locales/{locale}.js')).root;
const physical=(await import({physical:?})).message;
const standalone=(await import('./standalone.js')).message;
Intl.DateTimeFormat=class{{constructor(){{throw Error('no host formatter')}}}};
for(const root of [ordinary,physical,standalone]){{
 for(const timestamp of [0,1704200645000,-62167219200000,253402214400000]){{
  const result=root(timestamp,timestamp,'receipt');
  const parts=result.split('|');assert.equal(parts.length,9);
  for(let index=1;index<6;index++) assert.equal(parts[index],parts[0]);
  assert.notEqual(parts[6],parts[7]);
  assert.equal(root({{primary:timestamp,value:timestamp,mode:'receipt'}}),result);
  let reads=0;const date=new Date(timestamp);const year=date.getUTCFullYear.bind(date);
  date.getUTCFullYear=()=>{{reads++;return year()}};
  assert.equal(root(date,date,'receipt'),result);assert.equal(reads,8);
 }}
 const failure=new Error('date getter');const date=new Date(0);date.getUTCFullYear=()=>{{throw failure}};
 assert.throws(()=>root(date,date,'receipt'),error=>error===failure);
 assert.throws(()=>root(NaN,0,'receipt'),RangeError);
}}
console.log('ok');
"#
        );
        assert_eq!(execute_project(&files, &script), "ok");
        if locale == "en" {
            let directory = Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../tests/fixtures/golden/snapshots/js-date-defaults");
            if std::env::var_os("LINGUINI_UPDATE_SNAPSHOTS").is_some() {
                fs::create_dir_all(&directory).unwrap();
            }
            for path in ["shared.js", "shared.d.ts", "standalone.js"] {
                let code = &files
                    .iter()
                    .find(|file| file.path == path)
                    .unwrap()
                    .contents;
                if std::env::var_os("LINGUINI_UPDATE_SNAPSHOTS").is_some() {
                    fs::write(directory.join(path), code).unwrap();
                }
                assert_eq!(&fs::read_to_string(directory.join(path)).unwrap(), code);
            }
        }
    }
}

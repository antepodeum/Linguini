use predicates::str::contains;
use std::fs;
use tempfile::TempDir;

#[test]
fn native_year_width_requests_build_preview_and_retain_output_on_missing_fields() {
    let project = TempDir::new().unwrap();
    let root = project.path();
    fs::create_dir_all(root.join("schema")).unwrap();
    fs::create_dir_all(root.join("locales/main")).unwrap();
    fs::write(root.join("package.json"), "{\"type\":\"module\"}").unwrap();
    fs::write(root.join("linguini.toml"),
        "[project]\nname=\"year-widths\"\ndefault_locale=\"en\"\nlocales=[\"en\",\"ru\",\"gd\",\"ar-EG\",\"ff-Adlm\",\"ccp\"]\n[paths]\nschema=\"schema\"\nlocale=\"locales\"\n[targets.ts]\nout=\"generated\"\n").unwrap();
    let schema = include_str!("../../../tests/fixtures/codegen/date-year-widths/schema.lgs");
    let source = include_str!("../../../tests/fixtures/codegen/date-year-widths/en.lgl");
    fs::write(root.join("schema/main.lgs"), schema).unwrap();
    for locale in ["en", "ru", "gd", "ar-EG", "ff-Adlm", "ccp"] {
        fs::write(root.join(format!("locales/main/{locale}.lgl")), source).unwrap();
    }
    for action in ["check", "build", "generate"] {
        assert_cmd::cargo::cargo_bin_cmd!("linguini")
            .current_dir(root)
            .arg(action)
            .assert()
            .success();
    }
    fs::write(
        root.join("expected.json"),
        include_str!("../../../tests/fixtures/codegen/date-year-widths.json"),
    )
    .unwrap();
    let result = std::process::Command::new("node").args(["--input-type=module","--eval",r#"
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
const {cases}=JSON.parse(readFileSync('./expected.json','utf8'));
const manifest=JSON.parse(readFileSync('./generated/bundler/manifest.json','utf8'));
for(const locale of ['en','ru','gd','ar-EG','ff-Adlm','ccp']) {
 const {main}=await import('./generated/locales/'+locale+'.js');
 const {message}=await import('./generated/'+manifest.messages['main.root'].locales[locale].module);
 const selected=['yyyyMd','yyMMM','yyyyyyQQQQ'].map(skeleton=>cases.find(sample=>sample.locale===locale&&sample.skeleton===skeleton));
 for(const [index,sample] of selected[0].samples.entries()) {
  const expected=selected.map(value=>value.samples[index].expected).join('|');
  for(const fn of [main.root,message]) {
   assert.equal(fn(sample.input,sample.input,'receipt'),expected);
   assert.equal(fn({primary:sample.input,value:sample.input,mode:'receipt'}),expected);
  }
 }
}
"#]).current_dir(root).output().unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let original = fs::read(root.join("generated/locales/en/_runtime.js")).unwrap();
    fs::write(
        root.join("schema/main.lgs"),
        schema.replace("yyyyMd", "yyyyMdHm"),
    )
    .unwrap();
    assert_cmd::cargo::cargo_bin_cmd!("linguini")
        .current_dir(root)
        .arg("build")
        .assert()
        .failure()
        .stderr(contains("skeleton"));
    assert_eq!(
        fs::read(root.join("generated/locales/en/_runtime.js")).unwrap(),
        original
    );
}

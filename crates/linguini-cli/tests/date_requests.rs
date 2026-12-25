use predicates::str::contains;
use std::fs;
use tempfile::TempDir;

#[test]
fn native_year_width_requests_build_preview_and_retain_output_on_missing_fields() {
    assert_date_requests(
        include_str!("../../../tests/fixtures/codegen/date-year-widths/schema.lgs"),
        include_str!("../../../tests/fixtures/codegen/date-year-widths/en.lgl"),
        include_str!("../../../tests/fixtures/codegen/date-year-widths.json"),
        r#"[{"skeleton":"yyyyMd"},{"skeleton":"yyMMM"},{"skeleton":"yyyyyyQQQQ"}]"#,
        ("yyyyMd", "yyyyMdP", "skeleton"),
    );
}

#[test]
fn native_calendar_requests_build_preview_and_retain_output_on_invalid_calendar() {
    assert_date_requests(
        include_str!("../../../tests/fixtures/codegen/date-calendars/schema.lgs"),
        include_str!("../../../tests/fixtures/codegen/date-calendars/en.lgl"),
        include_str!("../../../tests/fixtures/codegen/date-calendars.json"),
        r#"[{"calendar":"buddhist","skeleton":"GyyyyMMdd"},{"calendar":"roc","skeleton":"Gy"},{"calendar":"buddhist","skeleton":"GyyyyMMddHmsSSS"}]"#,
        ("buddhist", "not-a-calendar", "calendar"),
    );
}

#[test]
fn native_indian_calendar_defaults_and_week_forms_survive_invalid_rebuilds() {
    assert_date_requests_in_locales(
        include_str!("../../../tests/fixtures/codegen/date-indian/schema.lgs"),
        include_str!("../../../tests/fixtures/codegen/date-indian/en.lgl"),
        include_str!("../../../tests/fixtures/codegen/date-indian.json"),
        r#"[{"calendar":"indian","skeleton":"GyMd"},{"calendar":"indian","skeleton":"yw"},{"calendar":"indian","skeleton":"MMMMW"}]"#,
        ("indian", "unknown", "calendar"),
        &["en", "hi", "fr", "ar-EG"],
    );
}

#[test]
fn native_iso_requests_build_preview_and_retain_output_on_invalid_calendar() {
    assert_date_requests(
        include_str!("../../../tests/fixtures/codegen/date-iso/schema.lgs"),
        include_str!("../../../tests/fixtures/codegen/date-iso/en.lgl"),
        include_str!("../../../tests/fixtures/codegen/date-iso.json"),
        r#"[{"calendar":"iso8601","skeleton":"yMMM"},{"calendar":"gregory","skeleton":"yMMM"},{"calendar":"iso8601","style":"full"}]"#,
        ("iso8601", "not-a-calendar", "calendar"),
    );
}

#[test]
fn native_fixed_offsets_build_preview_and_retain_output_on_invalid_zone() {
    assert_date_requests_in_locales(
        include_str!("../../../tests/fixtures/codegen/date-offsets/schema.lgs"),
        include_str!("../../../tests/fixtures/codegen/date-offsets/en.lgl"),
        include_str!("../../../tests/fixtures/codegen/date-offsets.json"),
        r#"[{"calendar":"gregory","time_zone":"+05:30","skeleton":"Hm"},{"calendar":"buddhist","time_zone":"-00:30","skeleton":"GyyyyMMdd"},{"calendar":"iso8601","time_zone":"+23:59","skeleton":"yw"}]"#,
        ("+05:30", "America/Invalid", "time_zone"),
        &[
            "en", "ru", "gd", "ar-EG", "ff-Adlm", "fr", "ja", "zh", "en-GB",
        ],
    );
}

fn assert_date_requests(
    schema: &str,
    source: &str,
    corpus: &str,
    selectors: &str,
    invalid: (&str, &str, &str),
) {
    assert_date_requests_in_locales(
        schema,
        source,
        corpus,
        selectors,
        invalid,
        &["en", "ru", "gd", "ar-EG", "ff-Adlm", "ccp"],
    );
}

fn assert_date_requests_in_locales(
    schema: &str,
    source: &str,
    corpus: &str,
    selectors: &str,
    invalid: (&str, &str, &str),
    locales: &[&str],
) {
    let project = TempDir::new().unwrap();
    let root = project.path();
    fs::create_dir_all(root.join("schema")).unwrap();
    fs::create_dir_all(root.join("locales/main")).unwrap();
    fs::write(root.join("package.json"), "{\"type\":\"module\"}").unwrap();
    fs::write(root.join("linguini.toml"), format!(
        "[project]\nname=\"year-widths\"\ndefault_locale=\"en\"\nlocales={}\n[paths]\nschema=\"schema\"\nlocale=\"locales\"\n[targets.ts]\nout=\"generated\"\n", serde_json::to_string(locales).unwrap())).unwrap();
    fs::write(root.join("schema/main.lgs"), schema).unwrap();
    for locale in locales {
        fs::write(root.join(format!("locales/main/{locale}.lgl")), source).unwrap();
    }
    for action in ["check", "build", "generate"] {
        assert_cmd::cargo::cargo_bin_cmd!("linguini")
            .current_dir(root)
            .arg(action)
            .assert()
            .success();
    }
    fs::write(root.join("expected.json"), corpus).unwrap();
    fs::write(root.join("selectors.json"), selectors).unwrap();
    let result = std::process::Command::new("node").args(["--input-type=module","--eval",r#"
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
const {cases}=JSON.parse(readFileSync('./expected.json','utf8'));
const selectors=JSON.parse(readFileSync('./selectors.json','utf8'));
const manifest=JSON.parse(readFileSync('./generated/bundler/manifest.json','utf8'));
for(const locale of JSON.parse(process.argv[1])) {
 const {main}=await import('./generated/locales/'+locale+'.js');
 const {message}=await import('./generated/'+manifest.messages['main.root'].locales[locale].module);
 const selected=selectors.map(selector=>cases.find(sample=>sample.locale===locale&&Object.entries(selector).every(([key,value])=>(sample.arguments??sample)[key]===value)));
 assert.ok(selected.every(Boolean),locale);
 for(const [index,sample] of selected[0].samples.entries()) {
  const expected=selected.map(value=>value.samples[index].expected).join('|');
  for(const fn of [main.root,message]) {
   assert.equal(fn(sample.input,sample.input,'receipt'),expected);
   assert.equal(fn({primary:sample.input,value:sample.input,mode:'receipt'}),expected);
  }
 }
}
"#]).arg(serde_json::to_string(locales).unwrap()).current_dir(root).output().unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let original = fs::read(root.join("generated/locales/en/_runtime.js")).unwrap();
    fs::write(
        root.join("schema/main.lgs"),
        schema.replace(invalid.0, invalid.1),
    )
    .unwrap();
    assert_cmd::cargo::cargo_bin_cmd!("linguini")
        .current_dir(root)
        .arg("build")
        .assert()
        .failure()
        .stderr(contains(invalid.2));
    assert_eq!(
        fs::read(root.join("generated/locales/en/_runtime.js")).unwrap(),
        original
    );
}

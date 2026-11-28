use predicates::str::contains;
use std::fs;
use tempfile::TempDir;

#[test]
fn native_callable_intrinsic_fields_build_render_and_preview() {
    let project = TempDir::new().unwrap();
    let root = project.path();
    fs::create_dir_all(root.join("schema")).unwrap();
    fs::create_dir_all(root.join("locales/main")).unwrap();
    fs::write(root.join("package.json"), "{\"type\":\"module\"}").unwrap();
    fs::write(root.join("linguini.toml"),
        "[project]\nname=\"callable-fields\"\ndefault_locale=\"en\"\nlocales=[\"en\"]\n[paths]\nschema=\"schema\"\nlocale=\"locales\"\n[targets.ts]\nout=\"generated\"\n").unwrap();
    fs::write(
        root.join("schema/main.lgs"),
        include_str!("../../../tests/fixtures/codegen/callable-fields/schema.lgs"),
    )
    .unwrap();
    fs::write(
        root.join("locales/main/en.lgl"),
        include_str!("../../../tests/fixtures/codegen/callable-fields/en.lgl"),
    )
    .unwrap();
    for action in ["check", "build"] {
        assert_cmd::cargo::cargo_bin_cmd!("linguini")
            .current_dir(root)
            .arg(action)
            .assert()
            .success();
    }
    let result = std::process::Command::new("node")
        .args([
            "--input-type=module",
            "--eval",
            r#"
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
const {main}=await import('./generated/locales/en.js');
const manifest=JSON.parse(readFileSync('./generated/bundler/manifest.json','utf8'));
const {message}=await import('./generated/'+manifest.messages['main.root'].locales.en.module);
for(const fn of [main.root,message]) {
 assert.equal(fn('entry',1),'One|Name|Length|Caller|Arguments|Proto|Label');
 assert.equal(fn({item:'entry',count:2}),'Many|Name|Length|Caller|Arguments|Proto|Label');
}
"#,
        ])
        .current_dir(root)
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert_cmd::cargo::cargo_bin_cmd!("linguini")
        .current_dir(root)
        .arg("generate")
        .assert()
        .success()
        .stdout(contains("|Name|Length|Caller|Arguments|Proto|Label"));
}

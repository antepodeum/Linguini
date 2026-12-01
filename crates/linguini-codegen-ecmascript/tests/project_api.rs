//! The public project API owns pinned rules; independent classifiers remain separate.

use linguini_codegen_ecmascript::{
    compile_locale_runtime_artifact_module, generate_plural_function, EcmaLocaleModule,
    EcmaProjectOptions, EcmaSource, ValidatedEcmaProject,
};
use linguini_ir::{lower_locale_typed, lower_schema_typed};
use linguini_syntax::{parse_locale_in, parse_schema_in, SourceId};

#[test]
fn validated_project_rules_and_independent_classifiers_keep_separate_public_contracts() {
    let schema_source = "root(value: Number)\n";
    let locale_source =
        "fn Label(Plural) { one => ONE\n few => FEW\n _ => REST\n}\nroot = {Label(value)}\n";
    let schema = lower_schema_typed(&parse_schema_in(schema_source, SourceId(1)).unwrap());
    let locales = [EcmaLocaleModule {
        locale: "ru".into(),
        module: lower_locale_typed(&parse_locale_in(locale_source, SourceId(2)).unwrap()),
    }];
    let project = ValidatedEcmaProject::try_new(
        &schema,
        &locales,
        &EcmaProjectOptions {
            base_locale: Some("ru".into()),
            ..EcmaProjectOptions::default()
        },
    )
    .unwrap();
    let artifacts = project.locale_runtime_artifacts().unwrap();
    assert_eq!(artifacts.len(), 1);
    let compiled = compile_locale_runtime_artifact_module(
        &project,
        &artifacts[0],
        &[
            EcmaSource::new(SourceId(1), "schema.lgs", schema_source),
            EcmaSource::new(SourceId(2), "ru.lgl", locale_source),
        ],
    )
    .unwrap();
    let custom = generate_plural_function(
        "customPlural",
        &linguini_cldr::built_in_plural_rules("en").unwrap(),
    );
    let script = format!(
        r#"
import assert from 'node:assert/strict';
const project = await import('data:text/javascript,' + encodeURIComponent({project_source}));
const independent = await import('data:text/javascript,' + encodeURIComponent({custom_source}));
assert.equal(project.pluralRu(2), 'few');
assert.equal(independent.customPlural(2), 'other');
assert.equal(project.pluralRu(21), 'one');
assert.equal(independent.customPlural(21), 'other');
for(const classify of [project.pluralRu, independent.customPlural]) {{
 assert.equal(classify(1), 'one');
 assert.throws(() => classify('bad'), RangeError);
}}
console.log('ok');
"#,
        project_source = serde_json::to_string(&compiled.code).unwrap(),
        custom_source = serde_json::to_string(&custom).unwrap()
    );
    let output = std::process::Command::new("node")
        .args(["--input-type=module", "--eval", &script])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8(output.stdout).unwrap().trim(), "ok");
}

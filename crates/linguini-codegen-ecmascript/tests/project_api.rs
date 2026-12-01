//! Execute public project and structured-module API contracts.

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

#[test]
fn structured_module_edges_escape_export_names_and_preserve_live_bindings() {
    use linguini_codegen_ecmascript::{
        EcmaImport, EcmaModule, EcmaModuleKind, EcmaModuleOutput, EcmaNamedImport, EcmaReExport,
        EcmaStatement,
    };
    let names = [
        "display-name",
        "",
        "Café",
        "quote\"\n\\name",
        "__proto__",
        "default",
        "ordinary",
    ];
    let exports = names
        .iter()
        .map(|name| format!("value as {}", serde_json::to_string(name).unwrap()))
        .collect::<Vec<_>>()
        .join(", ");
    let dependency =
        format!("export let value=0;export function bump(){{value++;}}export{{{exports}}};");
    let url = format!(
        "data:text/javascript,{}",
        dependency
            .bytes()
            .map(|byte| format!("%{byte:02X}"))
            .collect::<String>()
    );
    let locals = names
        .iter()
        .enumerate()
        .map(|(index, name)| {
            if *name == "Café" {
                (*name).to_owned()
            } else {
                format!("selected{index}")
            }
        })
        .collect::<Vec<_>>();
    let mut javascript = None;
    for target in [EcmaModuleKind::JavaScript, EcmaModuleKind::Declaration] {
        let mut module = EcmaModule::new(EcmaModuleOutput::new(
            target,
            if target.is_declaration() {
                "entry.d.ts"
            } else {
                "entry.js"
            },
            None,
        ));
        module.push_import(EcmaImport::named(
            &url,
            names
                .iter()
                .zip(&locals)
                .map(|(name, local)| EcmaNamedImport::new(*name, local))
                .collect(),
        ));
        module.push_re_export(EcmaReExport::named(
            &url,
            names
                .iter()
                .enumerate()
                .map(|(index, name)| EcmaNamedImport::new(*name, format!("out-{index}")))
                .chain([
                    EcmaNamedImport::new("bump", "bump"),
                    EcmaNamedImport::new("display-name", "display-name"),
                ])
                .collect(),
        ));
        if !target.is_declaration() {
            module.push_statement(EcmaStatement::generated(format!(
                "export const observed=()=>[{}];",
                locals.join(",")
            )));
        }
        let code = module.render_code();
        assert!(code.contains("\"display-name\" as selected0"));
        assert!(code.contains("\"\" as selected1"));
        assert!(code.contains("\"Café\" as Café"));
        assert!(code.contains("ordinary as \"out-6\""));
        assert!(code.contains("\"display-name\" } from"));
        if !target.is_declaration() {
            javascript = Some(code);
        }
    }
    let script = format!(
        r#"
import assert from 'node:assert/strict';
const entry=await import('data:text/javascript,'+encodeURIComponent({source}));
assert.deepEqual(entry.observed(),Array({count}).fill(0));
for(let index=0;index<{count};index++)assert.equal(entry['out-'+index],0);
entry.bump();
assert.deepEqual(entry.observed(),Array({count}).fill(1));
for(let index=0;index<{count};index++)assert.equal(entry['out-'+index],1);
assert.equal(entry['display-name'],1);
console.log('ok');
"#,
        source = serde_json::to_string(&javascript.unwrap()).unwrap(),
        count = names.len()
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

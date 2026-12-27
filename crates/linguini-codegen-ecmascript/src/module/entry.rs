//! Project locale metadata and provider entry modules.

use linguini_cldr::built_in_text_direction;

use crate::ecmascript::{EcmaModule, EcmaModuleKind, EcmaModuleOutput, EcmaStatement};

pub(super) mod catalog;
mod index;
mod locale;

use super::names::safe_identifier;
use super::{EcmaLocaleModule, EcmaProjectArtifact, EcmaProjectArtifactKind, ValidatedEcmaProject};

/// One source-mapped project entry module.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompiledEcmaProjectModule {
    pub artifact: EcmaProjectArtifact,
    pub code: String,
    pub source_map: String,
}

pub fn compile_project_artifact_module(
    project: &ValidatedEcmaProject<'_>,
    artifact: &EcmaProjectArtifact,
) -> CompiledEcmaProjectModule {
    let output_path = artifact.module_path.clone();
    let module = project_module(
        &project.locales,
        project.options.base_locale.as_deref(),
        artifact.kind,
        EcmaModuleOutput::new(EcmaModuleKind::JavaScript, output_path, None),
    );
    let rendered = module.render(&[]);
    CompiledEcmaProjectModule {
        artifact: artifact.clone(),
        code: rendered.code,
        source_map: rendered.source_map,
    }
}

pub(super) fn generate_project_locale_declaration(
    locales: &[EcmaLocaleModule],
    base_locale: Option<&str>,
) -> String {
    locale::declaration(locales, base_locale)
}

pub(super) fn generate_project_index_declaration() -> String {
    index_declaration()
}

pub(super) fn project_module(
    locales: &[EcmaLocaleModule],
    base_locale: Option<&str>,
    kind: EcmaProjectArtifactKind,
    output: EcmaModuleOutput,
) -> EcmaModule {
    let code = if output.target().is_declaration() {
        match kind {
            EcmaProjectArtifactKind::Locale => {
                generate_project_locale_declaration(locales, base_locale)
            }
            EcmaProjectArtifactKind::Index => generate_project_index_declaration(),
        }
    } else {
        match kind {
            EcmaProjectArtifactKind::Locale => locale::render(locales, base_locale),
            EcmaProjectArtifactKind::Index => index::render(locales, base_locale),
        }
    };
    let mut module = EcmaModule::new(output);
    module.push_statement(EcmaStatement::generated(code));
    module
}

const JSDOC_SIGNATURES: &str = "project/jsdoc";
const DECLARATION_SIGNATURES: &str = "project/declaration";

fn index_declaration() -> String {
    crate::templates::render(
        "index_declarations",
        minijinja::context! {
            signature_syntax => DECLARATION_SIGNATURES,
        },
    )
}

fn locale_identifier(locale: &str) -> String {
    format!("locale_{}", safe_identifier(locale))
}

fn locale_direction(locale: &str) -> &'static str {
    built_in_text_direction(locale).unwrap_or("ltr")
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use linguini_ir::{lower_locale_typed as lower_locale, lower_schema_typed as lower_schema};
    use linguini_syntax::{parse_locale_in, parse_schema_in, SourceId};

    use super::compile_project_artifact_module;
    use crate::ecmascript::EcmaSource;
    use crate::module::{
        compile_locale_artifact_module, generate_project_files, generate_schema_files,
        EcmaLocaleModule, EcmaProjectArtifactKind, EcmaProjectOptions, ValidatedEcmaProject,
    };

    #[test]
    fn locale_resolution_rejects_inherited_names_without_reading_prototype_properties() {
        for locale in ["en", "ar", "en-US", "de", "pt", "zh", "zh-Hant", "sr"] {
            let (files, _) =
                crate::test_runtime::root_project_files(locale, "root\n", "root = READY\n");
            let script = r#"
import assert from 'node:assert/strict';
import {baseLocale,normalizeLocale,isLocale,getTextDirection,createLinguini,prepareLinguini,configureLinguini,createLinguiniProvider} from './index.js';
const base=createLinguini(baseLocale),direction=baseLocale==='ar'?'rtl':'ltr';
const key='zz-linguini',failure=new Error('inherited locale getter');
Object.defineProperty(Object.prototype,key,{configurable:true,get(){throw failure;}});
try {
  for (const value of ['constructor','CONSTRUCTOR','__proto__',key,key.toUpperCase(),'unknown',undefined,null,42,true,Symbol('locale'),{toString(){throw failure;}}]) {
    assert.equal(normalizeLocale(value),undefined);
    assert.equal(isLocale(value),false);
    assert.equal(getTextDirection(value),direction);
    assert.equal(createLinguini(value),base);
    assert.equal(await prepareLinguini(value),base);
    assert.equal(configureLinguini({language:value}),base);
    assert.equal(createLinguiniProvider({getLocale:()=>value}).root,'READY');
  }
  assert.equal(normalizeLocale(baseLocale.toUpperCase()),baseLocale);
  assert.equal(isLocale(baseLocale.toUpperCase()),false);
  if (baseLocale==='en') assert.equal(normalizeLocale('en-AU'),baseLocale);
  if (baseLocale==='en') assert.equal(isLocale('en-AU'),false);
  const regionalTags={en:['en-US','en-GB'],ar:['ar-EG','ar-AE','ar-001'],de:['de-DE'],pt:['pt-BR'],zh:['zh-Hans-CN'],'zh-Hant':['zh-Hant-TW'],sr:['sr-Cyrl-RS']};
  for (const regional of regionalTags[baseLocale]??[]) {
    assert.equal(normalizeLocale(regional),baseLocale);
    assert.equal(normalizeLocale(regional.toUpperCase()),baseLocale);
    assert.equal(isLocale(regional),false);
    assert.equal(createLinguini(regional),base);
    assert.equal(await prepareLinguini(regional),base);
    assert.equal(configureLinguini({language:regional}),base);
    assert.equal(createLinguiniProvider({getLocale:()=>regional}).root,'READY');
  }
  assert.equal(isLocale(baseLocale),true);
} finally {delete Object.prototype[key];}
console.log('ok');
"#;
            assert_eq!(crate::test_runtime::execute_project(&files, script), "ok");
        }
    }

    #[test]
    fn identity_checks_avoid_alias_lookup_but_mixed_directions_still_resolve_aliases() {
        let locales = ["en", "ar", "fr"].map(|locale| EcmaLocaleModule {
            locale: locale.into(),
            module: Default::default(),
        });
        let options = EcmaProjectOptions {
            base_locale: Some("en".to_owned()),
            ..Default::default()
        };
        let schema = Default::default();
        let project = ValidatedEcmaProject::try_new(&schema, &locales, &options).unwrap();
        let files = generate_project_files(&project).unwrap();
        let script = r#"
import assert from 'node:assert/strict';
import {isLocale, getTextDirection} from './locale.js';
const lower = String.prototype.toLowerCase;
try {
  String.prototype.toLowerCase = () => { throw new Error('unexpected alias resolution'); };
  for (const tag of ['en', 'ar', 'fr']) assert.equal(isLocale(tag), true);
  for (const input of ['EN', 'ar-EG', 'eng', null, Symbol(), {}]) assert.equal(isLocale(input), false);
} finally {
  String.prototype.toLowerCase = lower;
}
assert.equal(getTextDirection('ar-EG'), 'rtl');
assert.equal(getTextDirection('fr'), 'ltr');
assert.equal(getTextDirection('unknown'), 'ltr');
console.log('ok');
"#;
        assert_eq!(crate::test_runtime::execute_project(&files, script), "ok");
    }

    #[test]
    fn project_artifacts_share_target_aware_entry_emission() {
        let schema_text = "hello(name: String)\n";
        let english_text = "hello = Hello {name}\n";
        let french_text = "hello = Salut {name}\n";
        let schema =
            lower_schema(&parse_schema_in(schema_text, SourceId(201)).expect("schema parses"));
        let locales = [
            EcmaLocaleModule {
                locale: "en".into(),
                module: lower_locale(
                    &parse_locale_in(english_text, SourceId(202)).expect("English"),
                ),
            },
            EcmaLocaleModule {
                locale: "fr".into(),
                module: lower_locale(&parse_locale_in(french_text, SourceId(203)).expect("French")),
            },
        ];
        let options = EcmaProjectOptions {
            base_locale: Some("en".into()),
            ..EcmaProjectOptions::default()
        };
        let project = ValidatedEcmaProject::try_new(&schema, &locales, &options).expect("project");
        let artifacts = project.project_artifacts();
        assert_eq!(
            artifacts
                .iter()
                .map(|artifact| artifact.module_path.as_str())
                .collect::<Vec<_>>(),
            ["locale.js", "index.js"]
        );
        assert_eq!(artifacts, project.project_artifacts());
        let project_files = generate_project_files(&project).expect("project files");

        for artifact in &artifacts {
            let javascript = compile_project_artifact_module(&project, artifact);
            let project_file = project_files
                .iter()
                .find(|file| file.path == artifact.module_path)
                .expect("project module");
            let map_name = format!("{}.map", artifact.module_path);
            assert_eq!(
                javascript
                    .code
                    .strip_suffix(&format!("//# sourceMappingURL={map_name}\n"))
                    .expect("JavaScript source-map trailer"),
                project_file.contents
            );
            assert!(javascript
                .code
                .ends_with(&format!("//# sourceMappingURL={}\n", map_name)));
            assert!(javascript
                .source_map
                .contains(&format!("\"file\":\"{}\"", artifact.module_path)));
            assert!(!javascript.code.contains(" as const"));
            assert!(!javascript.code.contains("import type"));
            assert!(!javascript.code.contains("export type"));
        }

        let locale = compile_project_artifact_module(&project, &artifacts[0]);
        assert_eq!(artifacts[0].kind, EcmaProjectArtifactKind::Locale);
        assert!(locale.code.contains("@returns {locale is Locale}"));
        assert!(locale.code.contains("\"fr\": \"fr\""));

        let index = compile_project_artifact_module(&project, &artifacts[1]);
        assert_eq!(artifacts[1].kind, EcmaProjectArtifactKind::Index);
        assert!(index.code.contains("import(\"./locales/fr.js\")"));
        assert!(index.code.contains("const pendingLocales = new Map();"));
        assert!(index
            .code
            .contains("export async function prepareLinguini(language)"));

        let snapshot_root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../tests/fixtures/golden/snapshots/js-project");
        let sources = [
            EcmaSource::new(SourceId(201), "schema.lgs", schema_text),
            EcmaSource::new(SourceId(202), "en.lgl", english_text),
            EcmaSource::new(SourceId(203), "fr.lgl", french_text),
        ];
        let mut snapshots = generate_schema_files(&schema)
            .into_iter()
            .filter(|file| file.path.ends_with(".js"))
            .map(|file| (snapshot_root.join(file.path), file.contents))
            .collect::<Vec<_>>();
        for artifact in project.locale_artifacts().expect("locale artifacts") {
            let compiled = compile_locale_artifact_module(&project, &artifact, &sources)
                .expect("JavaScript locale");
            snapshots.push((snapshot_root.join(&artifact.module_path), compiled.code));
            snapshots.push((
                snapshot_root.join(&artifact.source_map_path),
                compiled.source_map,
            ));
        }
        for artifact in &artifacts {
            let compiled = compile_project_artifact_module(&project, artifact);
            snapshots.push((snapshot_root.join(&artifact.module_path), compiled.code));
            snapshots.push((
                snapshot_root.join(&artifact.source_map_path),
                compiled.source_map,
            ));
        }
        if std::env::var_os("LINGUINI_UPDATE_SNAPSHOTS").is_some() {
            for (path, contents) in &snapshots {
                std::fs::create_dir_all(path.parent().expect("snapshot parent"))
                    .expect("create snapshot directory");
                std::fs::write(path, contents).expect("write project snapshot");
            }
        }
        for (path, contents) in snapshots {
            assert_eq!(
                contents,
                std::fs::read_to_string(path).expect("read project snapshot")
            );
        }
    }
}

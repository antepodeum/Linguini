use super::*;
use crate::test_runtime::root_project_artifacts;
use linguini_syntax::{parse_locale_in, parse_schema_in, SourceId};

#[test]
fn equal_plural_outcomes_keep_validation_and_calls_in_every_module_shape() {
    for locale in ["ru", "en", "ar", "ja"] {
        let schema_source =
            include_str!("../../../../tests/fixtures/codegen/plural-equal/schema.lgs");
        let locale_source = include_str!("../../../../tests/fixtures/codegen/plural-equal/en.lgl");
        let schema = lower_schema(&parse_schema_in(schema_source, SourceId(1)).unwrap());
        let locales = [EcmaLocaleModule {
            locale: locale.into(),
            module: lower_locale(&parse_locale_in(locale_source, SourceId(2)).unwrap()),
        }];
        let project =
            ValidatedEcmaProject::try_new(&schema, &locales, &project_options(locale)).unwrap();
        let sources = [
            crate::EcmaSource::new(SourceId(1), "schema.lgs", schema_source),
            crate::EcmaSource::new(SourceId(2), format!("{locale}.lgl"), locale_source),
        ];
        let (files, physical) = root_project_artifacts(locale, &project, &sources);
        for artifact in project.locale_runtime_artifacts().unwrap() {
            let plan =
                crate::compile_plural_runtime_variants(&project, &artifact, &["root".into()])
                    .unwrap();
            if locale == "ja" {
                assert!(plan.is_none());
            } else {
                let plan = plan.unwrap();
                assert_eq!(plan.messages["root"], Some(vec![]));
                assert_eq!(plan.variants.len(), 1);
                assert!(plan.variants[0].categories.is_empty());
                assert!(plan.variants[0].file.path.ends_with("/fallback.js"));
                assert!(!plan.variants[0].file.contents.contains("% 10"));
            }
        }
        let code = &files
            .iter()
            .find(|file| file.path == "standalone.js")
            .unwrap()
            .contents;
        for absent in ["% 10", "% 100", "modulo10", "modulo100", "let i", "let v"] {
            assert!(!code.contains(absent), "{locale}/{absent}");
        }
        let script = format!(
            r#"
import assert from 'node:assert/strict';
const ordinary=(await import('./locales/{locale}.js')).root;
const physical=(await import({physical:?})).message;
const standalone=(await import('./standalone.js')).message;
const observe=(fn,value)=>{{try{{return ['value',fn(value,'entry','male')]}}catch(error){{return [error.constructor.name,error.message]}}}};
for(const value of [...Array.from({{length:401}},(_,i)=>i-200),-0,0.5,1.2,Number.MAX_VALUE,
 '0.0','1.00','1c6','1.2c6','1'.repeat(8192),'1'.repeat(8193),100000000000000000000001n,
 NaN,Infinity,null,undefined,true,'bad','one','two','zero','few','many','other']){{
 const expected=observe(ordinary,value);assert.deepEqual(observe(physical,value),expected);assert.deepEqual(observe(standalone,value),expected);
}}
for(const fn of [ordinary,physical,standalone]){{
 for(const choice of ['male','female']){{
  assert.equal(fn(1,'entry',choice),'Stable|Nested|Item');
  assert.equal(fn({{value:21,item:'entry',choice}}),'Stable|Nested|Item');
 }}
 let reads=0;const value={{toString(){{reads++;return '21'}}}};
 assert.equal(fn(value,'entry','male'),'Stable|Nested|Item');assert.equal(reads,3);
 let choiceReads=0;
 assert.equal(fn(21,'entry',{{toString(){{choiceReads++;return 'male'}}}}),'Stable|Nested|Item');assert.equal(choiceReads,1);
 const failure=new Error('coercion');assert.throws(()=>fn({{toString(){{throw failure}}}},'entry','male'),error=>error===failure);
 assert.throws(()=>fn(21,'entry',{{toString(){{throw failure}}}}),error=>error===failure);
}}
console.log('ok');
"#
        );
        assert_eq!(execute_project(&files, &script), "ok");
        if locale == "ru" {
            let directory = Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../tests/fixtures/golden/snapshots/js-plural-equal");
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

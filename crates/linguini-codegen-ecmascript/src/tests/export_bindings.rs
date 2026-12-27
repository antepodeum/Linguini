use super::*;
use linguini_ir::{IrModuleBuilder, IrTextPart, LocaleIr, SchemaIr};

#[test]
fn namespace_loaders_preserve_callable_then_and_skip_unselected_modules() {
    let schema =
        lower_schema(&parse_schema("group { then(value: String) }\nother { label }\n").unwrap());
    let locales = [("en", "Hello"), ("fr-CA", "Allô")].map(|(locale, greeting)| {
        let text =
            format!("group {{\n then = {greeting} {{value}}\n}}\nother {{ label = Hidden }}\n");
        EcmaLocaleModule {
            locale: locale.into(),
            module: lower_locale(&parse_locale(&text).unwrap()),
        }
    });
    let mut options = project_options("fr-CA");
    options.tree_shaking = true;
    options.included_messages = vec!["group.then".into()];
    let mut files = generate_project_files(&schema, &locales, &options).unwrap();
    assert!(
        !files
            .iter()
            .any(|file| file.path.starts_with("catalogs/other."))
    );
    assert_eq!(
        execute_project(
            &files,
            r#"
import assert from "node:assert/strict";
import messages from "./catalogs/group.static.js";
assert.deepEqual(Object.keys(messages).sort(), ["en", "fr-CA"]);
assert.equal(messages.en.then("Ada"), "Hello Ada");
assert.equal(messages["fr-CA"].then("Ada"), "Allô Ada");
console.log("verified");
"#
        ),
        "verified"
    );
    // Omit every other locale and the main provider to catch eager dependencies.
    files.retain(|file| file.path != "index.js" && !file.path.starts_with("locales/en/"));
    assert_eq!(
        execute_project(
            &files,
            r#"
import assert from "node:assert/strict";
import catalog from "./catalogs/group.js";
assert.equal(catalog.baseLocale, "fr-CA");
assert.deepEqual(Object.keys(catalog.sources).sort(), ["en", "fr-CA"]);
assert.equal(catalog.sources.es, undefined);
const {default: messages} = await catalog.sources["fr-CA"]();
assert.equal(messages.group.then("Ada"), "Allô Ada");
console.log("verified");
"#
        ),
        "verified"
    );
}

#[test]
fn selected_callable_root_then_is_rejected_before_catalog_emission() {
    let schema = lower_schema(&parse_schema("root\nthen(value: String)\n").unwrap());
    let locales = [EcmaLocaleModule {
        locale: "en".into(),
        module: lower_locale(&parse_locale("root = Ready\nthen = {value}\n").unwrap()),
    }];
    let mut options = project_options("en");
    for included in [vec![], vec!["then".into()], vec!["root".into()]] {
        options.included_messages = included;
        let error = ValidatedEcmaProject::try_new(&schema, &locales, &options).unwrap_err();
        assert_eq!(error, EcmaCodegenError::CallableRootThen);
        assert_eq!(
            error.to_string(),
            "ECMAScript catalogs cannot expose a callable root message `then`: JavaScript treats it as a Promise callback; place the message in a namespace"
        );
    }
    options.tree_shaking = true;
    options.included_messages = vec!["then".into()];
    assert_eq!(
        ValidatedEcmaProject::try_new(&schema, &locales, &options).unwrap_err(),
        EcmaCodegenError::CallableRootThen,
    );
    options.included_messages = vec!["root".into()];
    let project = ValidatedEcmaProject::try_new(&schema, &locales, &options).unwrap();
    let files = crate::generate_project_files(&project).unwrap();
    assert_eq!(
        execute_project(
            &files,
            r#"
import assert from 'node:assert/strict';
const {prepareLinguini}=await import('./index.js');
const catalog=await prepareLinguini('en');
assert.equal(catalog.root,'Ready');
assert.equal(Object.hasOwn(catalog,'then'),false);
console.log('verified');
"#
        ),
        "verified"
    );
}

#[test]
fn noncallable_and_namespaced_then_catalogs_prepare_eager_and_lazy_locales() {
    for (schema_text, locale_text, expression) in [
        ("then\n", "then = Later\n", "catalog.then"),
        (
            "group { then(value: String) }\n",
            "group { then = {value} }\n",
            "catalog.group.then('Later')",
        ),
        (
            "then { message(value: String) }\n",
            "then { message = {value} }\n",
            "catalog.then.message('Later')",
        ),
    ] {
        let schema = lower_schema(&parse_schema(schema_text).unwrap());
        let locale = lower_locale(&parse_locale(locale_text).unwrap());
        let locales = ["en", "fr"].map(|name| EcmaLocaleModule {
            locale: name.into(),
            module: locale.clone(),
        });
        let options = project_options("en");
        let project = ValidatedEcmaProject::try_new(&schema, &locales, &options).unwrap();
        let files = crate::generate_project_files(&project).unwrap();
        let script = format!(
            r#"
import assert from 'node:assert/strict';
const {{createLinguini,prepareLinguini}}=await import('./index.js');
let timer;
try {{
  await Promise.race([
    (async()=>{{
      for(const locale of ['en','fr']) {{
        const catalog=await prepareLinguini(locale);
        assert.equal(catalog,createLinguini(locale));
        assert.equal({expression},'Later');
      }}
    }})(),
    new Promise((_,reject)=>{{timer=setTimeout(()=>reject(new Error('catalog preparation did not settle')),2000);}}),
  ]);
}} finally {{ clearTimeout(timer); }}
console.log('verified');
"#
        );
        assert_eq!(execute_project(&files, &script), "verified");
    }
}

fn public_models() -> (SchemaIr, LocaleIr) {
    let numeric = lower_schema(&parse_schema("root(value: Number)\n").unwrap());
    let formatted = lower_locale(&parse_locale("root = {value @number}\n").unwrap());
    let choices =
        lower_schema(&parse_schema("enum Choice { first }\nroot(value: Choice)\n").unwrap());
    let choice = lower_locale(&parse_locale("root = {value}\n").unwrap());
    let literal = lower_locale(&parse_locale("root = Catalog\n").unwrap());
    let mut schema = IrModuleBuilder::new().push_enum(choices.enums()[0].clone());
    let mut locale = IrModuleBuilder::new();
    for name in [
        "formatNumber",
        "normalizeMessageArgs",
        "namedMessageArgs",
        "message",
    ] {
        let mut signature = numeric.messages()[0].clone();
        signature.name = name.into();
        let mut implementation = formatted.messages()[0].clone();
        implementation.name = name.into();
        schema = schema.push_message(signature);
        locale = locale.push_message(implementation);
    }
    let mut signature = choices.messages()[0].clone();
    signature.name = "String".into();
    let mut implementation = choice.messages()[0].clone();
    implementation.name = "String".into();
    schema = schema.push_message(signature);
    locale = locale.push_message(implementation);
    let mut signature = numeric.messages()[0].clone();
    signature.name = "lgl".into();
    signature.parameters.clear();
    let mut implementation = literal.messages()[0].clone();
    implementation.name = "lgl".into();
    (
        SchemaIr::try_from_module(schema.push_message(signature).build().unwrap()).unwrap(),
        LocaleIr::try_from_module(locale.push_message(implementation).build().unwrap()).unwrap(),
    )
}

#[test]
fn public_value_exports_preserve_names_without_shadowing_compiler_bindings() {
    let (schema, locale) = public_models();
    let locales = [EcmaLocaleModule {
        locale: "en".into(),
        module: locale,
    }];
    let options = project_options("en");
    let project = ValidatedEcmaProject::try_new(&schema, &locales, &options).unwrap();
    let files = crate::generate_project_files(&project).unwrap();
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/fixtures/golden/snapshots/js-complete-project/bindings/public-values");
    for file in files
        .iter()
        .filter(|file| file.path.starts_with("locales/") || file.path.starts_with("shared."))
    {
        let path = root.join(&file.path);
        if std::env::var_os("LINGUINI_UPDATE_SNAPSHOTS").is_some() {
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(&path, &file.contents).unwrap();
        }
        assert_eq!(file.contents, fs::read_to_string(path).unwrap());
    }
    assert_eq!(
        execute_project(
            &files,
            r#"
import assert from 'node:assert/strict';
const module=await import('./locales/en.js');
const {createLinguini}=await import('./index.js');
assert.deepEqual(Object.keys(module).sort(),['String','default','formatNumber','lgl','message','normalizeMessageArgs','namedMessageArgs'].sort());
assert.equal(module.formatNumber({value:1234.5}),'1,234.5');
assert.equal(module.normalizeMessageArgs(2n),'2');
assert.equal(module.namedMessageArgs(2n),'2');
assert.equal(module.message(2),'2');
assert.equal(module.String('first'),'first');
assert.equal(module.lgl,'Catalog');
for(const name of ['formatNumber','normalizeMessageArgs','namedMessageArgs','message','String','lgl']) assert.equal(module[name],module.default[name]);
assert.equal(createLinguini('en'),module.default);
console.log('verified');
"#
        ),
        "verified"
    );
}

#[test]
fn private_source_functions_cannot_redeclare_generated_helpers() {
    for name in [
        "formatNumber",
        "formatNumber_style_engineering",
        "engineeringWith3IntegerDigits",
        "normalizeMessageArgs",
        "namedMessageArgs",
        "parseGeneratedDecimal",
        "roundTo3FractionDigits",
        "throwInvalidNumber",
        "MAX_GENERATED_DECIMAL_DIGITS",
        "japaneseEra",
        "japaneseYearOffsets",
        "createUTCDate", // Retired helper: accepted SDK IR should retain its readable name.
        "lgl",
        "message",
    ] {
        let schema = lower_schema(&parse_schema("root(value: Number)\n").unwrap());
        let sources = [crate::EcmaSource::new(
            linguini_syntax::SourceId(0),
            "schema.lgs",
            "root(value: Number)\n",
        )];
        let engineering = matches!(
            name,
            "formatNumber_style_engineering" | "engineeringWith3IntegerDigits"
        );
        let formatter = if engineering {
            "@number(style = \"engineering\")"
        } else {
            "@number"
        };
        let parsed = lower_locale(&parse_locale(&format!("fn Helper(value: Number) {{ _ => USER {{value}} }}\nroot = {{Helper(value)}} {{value {formatter}}}\n")).unwrap());
        let mut function = parsed.functions()[0].clone();
        function.name = name.into();
        let mut message = parsed.messages()[0].clone();
        for part in &mut message.body.as_mut().unwrap().parts {
            if let IrTextPart::Placeholder(expression) = part {
                if expression.path == ["Helper"] {
                    expression.path[0] = name.into();
                }
            }
        }
        let locale = LocaleIr::try_from_module(
            IrModuleBuilder::new()
                .push_function(function)
                .push_message(message)
                .build()
                .unwrap(),
        )
        .unwrap();
        let locales = [EcmaLocaleModule {
            locale: "en".into(),
            module: locale,
        }];
        let options = project_options("en");
        let project = ValidatedEcmaProject::try_new(&schema, &locales, &options).unwrap();
        let mut files = crate::generate_project_files(&project).unwrap();
        for artifact in project.semantic_artifacts().unwrap() {
            let compiled =
                crate::compile_bundler_semantic_module(&project, &artifact, &sources).unwrap();
            files.push(EcmaGeneratedFile {
                path: artifact.module_path,
                contents: compiled.code,
            });
        }
        let artifact = project.message_artifacts().unwrap().remove(0);
        let physical =
            crate::compile_bundler_message_artifact_module(&project, &artifact, &sources).unwrap();
        files.push(EcmaGeneratedFile {
            path: artifact.module_path.clone(),
            contents: physical.code,
        });
        let standalone = crate::compile_message_module(
            &project,
            "en",
            "root",
            "standalone.js",
            "./shared.js",
            &sources,
        )
        .unwrap();
        if name == "createUTCDate" {
            assert!(standalone.code.contains("function createUTCDate("));
            assert!(!standalone.code.contains("__lgl_name_$createUTCDate"));
        }
        files.push(EcmaGeneratedFile {
            path: "standalone.js".into(),
            contents: standalone.code,
        });
        let physical = format!("./{}", artifact.module_path);
        let expected = if engineering {
            "USER 2 2E0"
        } else {
            "USER 2 2"
        };
        let script = format!(
            r#"
import assert from 'node:assert/strict';
const ordinary=await import('./locales/en.js');
const physical=await import({physical:?});
const standalone=await import('./standalone.js');
for(const root of [ordinary.root,physical.message,standalone.message]) {{
  assert.equal(root({{value:2n}}),{expected:?});
  assert.equal(root(NaN),'USER NaN NaN');
  assert.throws(()=>root('invalid'),RangeError);
}}
console.log('verified');
"#
        );
        assert_eq!(execute_project(&files, &script), "verified", "{name}");
    }
}

#[test]
fn sdk_source_functions_cannot_redeclare_selected_iso_helpers() {
    for (name, zone) in [
        ("getWeekYearSunday4Days", ""),
        (
            "getWeekYearSunday4DaysFromParts",
            ", time_zone = \"+05:30\"",
        ),
        ("daysInGregorianMonth", ", time_zone = \"+05:30\""),
        ("readDateInput", ", time_zone = \"Europe/Berlin\""),
        ("zoneMarchDay", ", time_zone = \"Europe/Berlin\""),
        ("dateTimestamp", ", time_zone = \"Europe/Berlin\""),
    ] {
        let schema_source = "root(value: Date)\n";
        let schema = lower_schema(&parse_schema(schema_source).unwrap());
        let parsed = lower_locale(&parse_locale(&"fn Helper(value: Date) { _ => USER }\nroot = {Helper(value)} {value @date(calendar = \"iso8601\", skeleton = \"yMMM\")}\n".replace("skeleton = \"yMMM\"", &format!("skeleton = \"yMMM\"{zone}"))).unwrap());

        let mut function = parsed.functions()[0].clone();
        function.name = name.into();
        let mut message = parsed.messages()[0].clone();
        for part in &mut message.body.as_mut().unwrap().parts {
            if let IrTextPart::Placeholder(expression) = part {
                if expression.path == ["Helper"] {
                    expression.path[0] = name.into();
                }
            }
        }
        let locales = [EcmaLocaleModule {
            locale: "gd-u-rg-uszzzz".into(),
            module: LocaleIr::try_from_module(
                IrModuleBuilder::new()
                    .push_function(function)
                    .push_message(message)
                    .build()
                    .unwrap(),
            )
            .unwrap(),
        }];
        let options = project_options("gd-u-rg-uszzzz");
        let project = ValidatedEcmaProject::try_new(&schema, &locales, &options).unwrap();
        let sources = [crate::EcmaSource::new(
            linguini_syntax::SourceId(0),
            "schema.lgs",
            schema_source,
        )];
        let (files, physical) =
            crate::test_runtime::root_project_artifacts("gd-u-rg-uszzzz", &project, &sources);
        let script = format!(
            r#"
import assert from 'node:assert/strict';
const ordinary=(await import('./locales/gd-u-rg-uszzzz.js')).root;
const physical=(await import({physical:?})).message;
const standalone=(await import('./standalone.js')).message;
for(const root of [ordinary,physical,standalone]) assert.equal(root(1609459200000),'USER Faoi 2020');
console.log('ok');
"#
        );
        assert_eq!(execute_project(&files, &script), "ok");
    }
}

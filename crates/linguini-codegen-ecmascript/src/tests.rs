mod argument_records;
use crate::test_runtime::execute_project;
use crate::{
    EcmaCodegenError, EcmaGeneratedFile, EcmaLocaleModule, EcmaProjectOptions, ValidatedEcmaProject,
};
use linguini_ir::{lower_locale_typed as lower_locale, lower_schema_typed as lower_schema};
use linguini_syntax::{parse_locale, parse_schema};
use std::fs;
use std::path::Path;

mod bindings;
mod callable_fields;
mod constant_week_dates;
mod currency_display;
mod currency_usage;
mod date_defaults;
mod date_types;
mod export_bindings;
mod form_demand;
mod number_styles;
mod plural_demand;
mod plural_equal;
mod skeleton_widths;
mod type_keywords;
mod year_width;

#[test]
fn local_overrides_fail_before_fallback_composition() {
    let schema = lower_schema(&parse_schema("message\n").unwrap());
    let source =
        "fn Label() { _ => First }\noverride fn Label() { _ => Second }\nmessage = {Label()}\n";
    let locales = [EcmaLocaleModule {
        locale: "en".into(),
        module: lower_locale(&parse_locale(source).unwrap()),
    }];
    let error = ValidatedEcmaProject::try_new(&schema, &locales, &project_options("en"))
        .expect_err("a local override cannot be resolved as fallback");
    let EcmaCodegenError::InvalidIr { errors, .. } = error else {
        panic!("{error:?}");
    };
    assert_eq!(errors[0].code, "IR000");
    assert!(errors[0].message.contains("Label"));
    assert_eq!(errors[0].related.len(), 1);
}

fn generate_project_files(
    schema: &linguini_ir::SchemaIr,
    locales: &[EcmaLocaleModule],
    options: &EcmaProjectOptions,
) -> Result<Vec<EcmaGeneratedFile>, EcmaCodegenError> {
    let project = ValidatedEcmaProject::try_new(schema, locales, options)?;
    crate::generate_project_files(&project)
}

fn project_options(base_locale: &str) -> EcmaProjectOptions {
    EcmaProjectOptions {
        base_locale: Some(base_locale.to_owned()),
        ..EcmaProjectOptions::default()
    }
}

#[test]
fn locale_generation_requires_plural_data_only_for_plural_operations() {
    use linguini_syntax::{parse_locale_in, parse_schema_in, SourceId};
    let schema_source = "number(value: Number)\nplain\n";
    let locale_source = "let prefix = Total\nnumber = {prefix} {value @number}\nplain = Ready\n";
    let schema = lower_schema(&parse_schema_in(schema_source, SourceId(1)).unwrap());
    let locales = [EcmaLocaleModule {
        locale: "ccp".into(),
        module: lower_locale(&parse_locale_in(locale_source, SourceId(2)).unwrap()),
    }];
    let options = project_options("ccp");
    let project = ValidatedEcmaProject::try_new(&schema, &locales, &options).unwrap();
    let mut files = crate::generate_project_files(&project).unwrap();
    let sources = [
        crate::EcmaSource::new(SourceId(1), "schema.lgs", schema_source),
        crate::EcmaSource::new(SourceId(2), "ccp.lgl", locale_source),
    ];
    for artifact in project.semantic_artifacts().unwrap() {
        let compiled =
            crate::compile_bundler_semantic_module(&project, &artifact, &sources).unwrap();
        files.push(EcmaGeneratedFile {
            path: artifact.module_path,
            contents: compiled.code,
        });
    }
    let artifact = project
        .message_artifacts()
        .unwrap()
        .into_iter()
        .find(|artifact| artifact.message == "number")
        .unwrap();
    let physical =
        crate::compile_bundler_message_artifact_module(&project, &artifact, &sources).unwrap();
    files.push(EcmaGeneratedFile {
        path: artifact.module_path.clone(),
        contents: physical.code,
    });
    files.push(EcmaGeneratedFile {
        path: "physical.js".into(),
        contents: format!(
            "export {{message}} from {:?};",
            format!("./{}", artifact.module_path)
        ),
    });
    let standalone = crate::compile_message_module(
        &project,
        "ccp",
        "number",
        "standalone.js",
        "./shared.js",
        &sources,
    )
    .unwrap();
    files.push(EcmaGeneratedFile {
        path: "standalone.js".into(),
        contents: standalone.code,
    });
    assert!(files
        .iter()
        .filter(|file| file.path.ends_with(".js"))
        .all(|file| !file.contents.contains("pluralCcp")));
    assert_eq!(
        execute_project(
            &files,
            r#"
import assert from 'node:assert/strict';
const ordinary = await import('./locales/ccp.js');
const physical = await import('./physical.js');
const standalone = await import('./standalone.js');
assert.equal(ordinary.plain, 'Ready');
for (const number of [ordinary.number,physical.message,standalone.message]) {
  for (let digit = 0; digit < 10; digit++) {
    assert.equal(number(digit), 'Total ' + String.fromCodePoint(0x11136 + digit));
    assert.equal(number({value: BigInt(digit)}), 'Total ' + String.fromCodePoint(0x11136 + digit));
  }
}
console.log('ok');
"#
        ),
        "ok"
    );

    for source in [
        "number = {Plural(value)}\nplain = Ready\n",
        "number = {fn(Plural(value)) {\none => One\n_ => Other\n}}\nplain = Ready\n",
        "fn Label(Plural) {\none => One\n_ => Other\n}\nnumber = {Label(value)}\nplain = Ready\n",
    ] {
        let plural_locales = [EcmaLocaleModule {
            locale: "ccp".into(),
            module: lower_locale(&parse_locale(source).unwrap()),
        }];
        assert_eq!(
            ValidatedEcmaProject::try_new(&schema, &plural_locales, &options).unwrap_err(),
            EcmaCodegenError::MissingPluralRules {
                locale: "ccp".into()
            },
        );
    }
}

#[test]
fn generated_text_references_skip_coercion_in_project_and_physical_modules() {
    use linguini_syntax::{parse_locale_in, parse_schema_in, SourceId};
    let schema_source = concat!(
        "enum Item { entry }\nroot\npayload(value: String)\n",
        "render(item: Item, count: Number)\nnested { label }\n"
    );
    let locale_source = concat!(
        "let product = Brand\nlet alias = {product}\n",
        "fn Echo(value: String) {\n_ => {alias} / {value}\n}\n",
        "impl Item { entry { form title(Plural) {\none => {alias}\n_ => {product}\n} } }\n",
        "root = {alias}: {Echo(alias)}\npayload = {value}\n",
        "render = {item.title(count)}\nnested { label = {alias}\n}\n"
    );
    let schema = lower_schema(&parse_schema_in(schema_source, SourceId(1)).unwrap());
    let locales = [EcmaLocaleModule {
        locale: "en".into(),
        module: lower_locale(&parse_locale_in(locale_source, SourceId(2)).unwrap()),
    }];
    let options = project_options("en");
    let project = ValidatedEcmaProject::try_new(&schema, &locales, &options).unwrap();
    let mut files = crate::generate_project_files(&project).unwrap();
    let sources = [
        crate::EcmaSource::new(SourceId(1), "schema.lgs", schema_source),
        crate::EcmaSource::new(SourceId(2), "en.lgl", locale_source),
    ];
    for artifact in project.semantic_artifacts().unwrap() {
        let compiled =
            crate::compile_bundler_semantic_module(&project, &artifact, &sources).unwrap();
        files.push(EcmaGeneratedFile {
            path: artifact.module_path,
            contents: compiled.code,
        });
    }
    let mut physical_exports = String::new();
    for artifact in project.message_artifacts().unwrap() {
        let compiled =
            crate::compile_bundler_message_artifact_module(&project, &artifact, &sources).unwrap();
        physical_exports.push_str(&format!(
            "export {{message as {}}} from {:?};\n",
            artifact.message.replace('.', "_"),
            format!("./{}", artifact.module_path)
        ));
        files.push(EcmaGeneratedFile {
            path: artifact.module_path.clone(),
            contents: compiled.code,
        });
    }
    files.push(EcmaGeneratedFile {
        path: "physical.js".into(),
        contents: physical_exports,
    });
    assert_eq!(
        execute_project(
            &files,
            r#"
import assert from 'node:assert/strict';
const nativeString = globalThis.String;
const conversions = [];
globalThis.String = value => { conversions.push(value); return nativeString(value); };
const ordinary = await import('./locales/en.js');
const physical = await import('./physical.js');
// Each root calls Echo(alias). Its raw parameter still requires one coercion.
assert.deepEqual(conversions.splice(0), ['Brand', 'Brand']);
const modules = [
  {root: ordinary.root, label: ordinary.nested.label, payload: ordinary.payload, render: ordinary.render},
  {root: physical.root, payload: physical.payload, render: physical.render, label: physical.nested_label},
];
for (const output of modules) {
  assert.equal(output.root, 'Brand: Brand / Brand');
  assert.equal(output.label, 'Brand');
  assert.equal(output.render('entry', 1), 'Brand');
  assert.equal(output.render({item: 'entry', count: 2}), 'Brand');
  // English compares native counts directly. User-provided conversions stay observable.
  assert.deepEqual(conversions.splice(0), []);
  const count = {toString() { return '1'; }};
  assert.equal(output.render('entry', count), 'Brand');
  assert.deepEqual(conversions.splice(0), [count]);
  const hints = [];
  const raw = {[Symbol.toPrimitive](hint) { hints.push(hint); return 'Caller'; }};
  assert.equal(output.payload(raw), 'Caller');
  assert.equal(output.payload({value: raw}), 'Caller');
  assert.deepEqual(conversions.splice(0), [raw, raw]);
  assert.deepEqual(hints, ['string', 'string']);
  const failure = new Error('raw conversion failed');
  const invalid = {[Symbol.toPrimitive]() { throw failure; }};
  assert.throws(() => output.payload({value: invalid}), error => error === failure);
  assert.deepEqual(conversions.splice(0), [invalid]);
}
console.log('ok');
"#
        ),
        "ok"
    );
}

#[test]
fn unnamed_form_selectors_do_not_shadow_text_variables() {
    use linguini_syntax::{parse_locale_in, parse_schema_in, SourceId};
    let schema_source = "enum Fruit { apple }\nroot(count: Number, fruit: Fruit)\n";
    let locale_source = concat!(
        "let value = Global label\n",
        "let value2 = Second label\n",
        "impl Fruit { apple { form label(Plural) {\n",
        "one => {value} / {value2}\n_ => {value2} / {value}\n} } }\n",
        "root = {fruit.label(count)}\n"
    );
    let schema = lower_schema(&parse_schema_in(schema_source, SourceId(1)).unwrap());
    let locales = [EcmaLocaleModule {
        locale: "en".into(),
        module: lower_locale(&parse_locale_in(locale_source, SourceId(2)).unwrap()),
    }];
    let options = project_options("en");
    let project = ValidatedEcmaProject::try_new(&schema, &locales, &options).unwrap();
    let mut files = crate::generate_project_files(&project).unwrap();
    let sources = [
        crate::EcmaSource::new(SourceId(1), "schema.lgs", schema_source),
        crate::EcmaSource::new(SourceId(2), "en.lgl", locale_source),
    ];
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
    files.push(EcmaGeneratedFile {
        path: "physical.js".into(),
        contents: format!(
            "export {{message}} from {:?};",
            format!("./{}", artifact.module_path)
        ),
    });
    assert_eq!(
        execute_project(
            &files,
            r#"
import assert from 'node:assert/strict';
const {root} = await import('./locales/en.js');
const {message} = await import('./physical.js');
for (const render of [root,message]) {
  assert.equal(render(1, 'apple'), 'Global label / Second label');
  assert.equal(render({count:2,fruit:'apple'}), 'Second label / Global label');
}
console.log('ok');
"#
        ),
        "ok"
    );
}

#[test]
fn exact_date_skeletons_compile_defaults_names_and_time_without_runtime_patterns() {
    let schema = lower_schema(&parse_schema("type ReceiptDate = Date @date(skeleton = \"yMMMd\")\nreceipt(value: ReceiptDate)\nclock(value: Date)\nera(value: Date)\nquarter(value: Date)\n").unwrap());
    let text = "receipt = {value}\nclock = {value @date(skeleton = \"Hm\")}\nera = {value @date(skeleton = \"GyMMMd\")}\nquarter = {value @date(skeleton = \"yQQQ\")}\n";
    let locales = ["en", "ru", "fr", "zh"].map(|locale| EcmaLocaleModule {
        locale: locale.to_owned(),
        module: lower_locale(&parse_locale(text).unwrap()),
    });
    let files = generate_project_files(&schema, &locales, &project_options("en")).unwrap();
    assert_snapshot(
        "tests/fixtures/golden/snapshots/js-date/skeletons.js",
        &files
            .iter()
            .find(|file| file.path == "locales/en/_runtime.js")
            .unwrap()
            .contents,
    );
    for file in files
        .iter()
        .filter(|file| file.path.ends_with("/_runtime.js"))
    {
        assert!(file.contents.contains("formatDate_skeleton_yMMMd"));
        for forbidden in [
            "Intl.",
            "availableFormats",
            "\"yMMMd\"",
            "\"GyMMMd\"",
            "skeletons",
        ] {
            assert!(
                !file.contents.contains(forbidden),
                "{} contains {forbidden}",
                file.path
            );
        }
    }
    let output = execute_project(
        &files,
        r#"
globalThis.Intl.DateTimeFormat = class {constructor(){throw Error('host date formatting must not run');}};
const values=[];
for (const locale of ['en','ru','fr','zh']) {
  const {receipt,clock,era,quarter}=await import(`./locales/${locale}.js`);
  values.push([receipt({value:'2024-01-02T13:04:05Z'}),clock('2024-01-02T13:04:05Z'),quarter('2024-01-02T13:04:05Z')]);
  if(locale==='en') {
    if(era('2024-01-02')!=='Jan 2, 2024 AD') throw Error(era('2024-01-02'));
    if(era('0000-01-02')!=='Jan 2, 1 BC') throw Error(era('0000-01-02'));
  }
}
console.log(JSON.stringify(values));
"#,
    );
    assert_eq!(
        output,
        r#"[["Jan 2, 2024","13:04","Q1 2024"],["2 янв. 2024 г.","13:04","1-й кв. 2024 г."],["2 janv. 2024","13:04","T1 2024"],["2024年1月2日","13:04","2024年第1季度"]]"#
    );
}

#[test]
fn pinned_scottish_gaelic_skeleton_compiles_week_year_semantics() {
    let schema = lower_schema(&parse_schema("week(value: Date)\ncalendar(value: Date)\n").unwrap());
    let locale = lower_locale(
        &parse_locale(
            r#"week = {value @date(skeleton = "yMMM")}
calendar = {value @date(skeleton = "yMMMd")}
"#,
        )
        .unwrap(),
    );
    let files = generate_project_files(
        &schema,
        &[EcmaLocaleModule {
            locale: "gd".into(),
            module: locale,
        }],
        &project_options("gd"),
    )
    .unwrap();
    assert_eq!(
        execute_project(
            &files,
            r#"
Intl.DateTimeFormat = class {constructor(){throw Error('no host date formatting');}};
const {week,calendar}=await import('./locales/gd.js');
console.log([week('2021-01-01'),week('2021-01-04'),week('0000-01-01'),calendar('2021-01-01')].join('|'));
"#
        ),
        "Faoi 2020|Faoi 2021|Faoi -1|1 Faoi 2021"
    );
}

#[test]
fn unknown_and_invalid_skeleton_requests_fail_validation() {
    let schema = lower_schema(&parse_schema("message(value: Date)\n").unwrap());
    for (locale_name, skeleton, unknown) in
        [("en", "notASkeleton", true), ("en", "yw-count-one", false)]
    {
        let locale = lower_locale(
            &parse_locale(&format!(
                "message = {{value @date(skeleton = {skeleton:?})}}\n"
            ))
            .unwrap(),
        );
        let error = generate_project_files(
            &schema,
            &[EcmaLocaleModule {
                locale: locale_name.to_owned(),
                module: locale,
            }],
            &project_options(locale_name),
        )
        .unwrap_err();
        match error {
            EcmaCodegenError::InvalidDatePattern {
                error: linguini_codegen::DatePatternError::MissingSkeleton { .. },
                ..
            } if unknown => {}
            EcmaCodegenError::InvalidIr { errors, .. } if !unknown => {
                assert_eq!(errors.len(), 1);
                assert_eq!(errors[0].code, "IR031");
                assert!(errors[0].message.contains("ASCII field letters"));
            }
            error => panic!("{skeleton}: {error:?}"),
        }
    }
}

#[test]
fn generated_module_snapshot_is_stable() {
    let schema = parse_schema(include_str!(
        "../../../tests/fixtures/golden/schema/shop.lgs"
    ))
    .expect("schema");
    let locale =
        parse_locale(include_str!("../../../tests/fixtures/golden/locale/ru.lgl")).expect("locale");

    let files = generate_project_files(
        &lower_schema(&schema),
        &[EcmaLocaleModule {
            locale: "ru".to_owned(),
            module: lower_locale(&locale),
        }],
        &EcmaProjectOptions {
            declaration: true,
            tree_shaking: false,
            included_messages: Vec::new(),
            base_locale: Some("ru".to_owned()),
            ..EcmaProjectOptions::default()
        },
    )
    .expect("project files");

    for file in files {
        if file.path == ".gitignore" {
            assert_eq!(file.contents, "# Generated by Linguini. Do not edit.\n*\n");
            continue;
        }
        let snapshot_path = format!("tests/fixtures/golden/snapshots/js-baseline/{}", file.path);
        assert_snapshot(&snapshot_path, &file.contents);
    }
}

#[test]
fn project_codegen_emits_dedented_and_raw_semantic_text_exactly() {
    let schema = lower_schema(
        &parse_schema("receipt(order_id: String, item_count: Number)\nwire\n").expect("schema"),
    );
    let locale = lower_locale(
        &parse_locale(concat!(
            "receipt = \"\"\"\r\n",
            "\tOrder {order_id}\r\n",
            "\t  {item_count} items  \r\n",
            "\tThank you.\r\n",
            "\"\"\"\n",
            "wire = raw\"\"\"  leading\r\n",
            "\tindentation is data\r\n",
            "trailing spaces stay  \"\"\"\n",
        ))
        .expect("locale"),
    );
    assert_eq!(
        locale.messages()[0].body.as_ref().expect("receipt").mode,
        linguini_ir::IrTextBlockMode::Dedented
    );
    assert_eq!(
        locale.messages()[1].body.as_ref().expect("wire").mode,
        linguini_ir::IrTextBlockMode::Raw
    );

    let files = generate_project_files(
        &schema,
        &[EcmaLocaleModule {
            locale: "en".to_owned(),
            module: locale,
        }],
        &project_options("en"),
    )
    .expect("codegen");
    let generated = files
        .iter()
        .find(|file| file.path == "locales/en.js")
        .expect("locale module");

    assert!(generated.contents.contains(
        "return \"Order \" + String(order_id) + \"\\n  \" + formatNumber(item_count) + \" items  \\nThank you.\";"
    ));
    assert!(
        generated.contents.contains(
            r#"export const wire = "  leading\r\n\tindentation is data\r\ntrailing spaces stay  ";"#
        ),
        "{}",
        generated.contents
    );
}

#[test]
fn parsed_text_modes_execute_with_exact_quotes_escapes_and_whitespace() {
    let schema = lower_schema(
        &parse_schema("plain\njoined(name: String)\nescaped\nblock(name: String)\nwire\n")
            .expect("schema"),
    );
    let locale = lower_locale(
        &parse_locale(concat!(
            "plain = He said \"hello\" and measured 6\"\n",
            "joined = Hello {name}, \"friend\".\n",
            "escaped = \"  \\\"hello\\\"\\n\\t\\\\\\u{1F34E}\\0  \"\n",
            "block = \"\"\"\r\n",
            "  He said \"hello\", {name}.\r\n",
            "    C:\\new\\test  \r\n",
            "  \"\"\"\n",
            "wire = raw\"\"\"\r\n  He said \"hello\".\r\n  \"\"\"\n",
        ))
        .expect("text-mode locale"),
    );
    let files = generate_project_files(
        &schema,
        &[EcmaLocaleModule {
            locale: "en".to_owned(),
            module: locale,
        }],
        &project_options("en"),
    )
    .expect("codegen");
    let output = execute_project(
        &files,
        r#"const {default: l} = await import('./locales/en.js'); console.log(JSON.stringify([l.plain, l.joined('Ada'), l.escaped, l.block('Ada'), l.wire]));"#,
    );
    assert_eq!(
        output,
        r#"["He said \"hello\" and measured 6\"","Hello Ada, \"friend\".","  \"hello\"\n\t\\🍎\u0000  ","He said \"hello\", Ada.\n  C:\\new\\test  ","\r\n  He said \"hello\".\r\n  "]"#
    );
}

#[test]
fn message_argument_normalization_reuses_positional_arrays_and_preserves_named_observations() {
    let schema = lower_schema(
        &parse_schema(concat!(
            "greeting(first: String, second: String)\naccount { greet(first: String) }\n",
            "__lgl_keys_greeting(__lgl_keys_greeting: String)\n",
        ))
        .expect("schema"),
    );
    let locale = lower_locale(
        &parse_locale(concat!(
            "greeting = {first}/{second}\naccount { greet = Hello {first} }\n",
            "__lgl_keys_greeting = Safe {__lgl_keys_greeting}\n",
        ))
        .expect("locale"),
    );
    let files = generate_project_files(
        &schema,
        &[EcmaLocaleModule {
            locale: "en".to_owned(),
            module: locale,
        }],
        &project_options("en"),
    )
    .expect("codegen");
    for file in files.iter().filter(|file| file.path.ends_with(".js")) {
        assert!(
            !file.contents.contains("normalizeMessageArgs(__lgl_args, ["),
            "{}",
            file.path
        );
    }
    let output = execute_project(
        &files,
        r#"
import assert from 'node:assert/strict';
import {normalizeMessageArgs} from './shared.js';
import {greeting, __lgl_name_5F5F6C676C5F6B6579735F6772656574696E67 as prefixMessage} from './locales/en.js';
assert.equal(prefixMessage('prefix'), 'Safe prefix');
assert.equal(prefixMessage({__lgl_keys_greeting:'named'}), 'Safe named');
import {account} from './locales/en/account.js';
for (const values of [[], ['Ada'], [null], [new Date(0)], [{other:'value'}], ['Ada','Lovelace'], [{first:'Ada'},'tail']]) {
  assert.equal(normalizeMessageArgs(values, ['first','second']), values);
}
const trace = [];
const named = new Proxy({get first(){trace.push('first');return 'Ada'}, get second(){trace.push('second');return 'Lovelace'}}, {
  getOwnPropertyDescriptor(target,key){trace.push('own:'+key);return Reflect.getOwnPropertyDescriptor(target,key)},
  ownKeys(target){trace.push('keys');return Reflect.ownKeys(target)},
});
assert.equal(greeting(named), 'Ada/Lovelace');
assert.deepEqual(trace, ['own:first','own:second','keys','first','second']);
assert.equal(greeting('Ada','Lovelace'), 'Ada/Lovelace');
assert.equal(account.greet({first:'Ada'}), 'Hello Ada');
const inherited = Object.create({first:'Ada',second:'Lovelace'});
const positional = [inherited];
assert.equal(normalizeMessageArgs(positional,['first','second']), positional);
const hostile = Object.create(null);
Object.defineProperty(hostile,'__proto__',{value:'safe',enumerable:true});
assert.deepEqual(normalizeMessageArgs([hostile],['__proto__']),['safe']);
let reads = 0;
const invalid = {get first(){reads++;throw Error('must validate before reading')},second:'B',z:1,a:2};
Object.defineProperty(invalid,'hidden',{value:3});
invalid[Symbol('extra')] = 4;
assert.throws(()=>greeting(invalid), {name:'TypeError',message:'Linguini message arguments contain unknown keys: Symbol(extra), a, hidden, z'});
assert.equal(reads,0);
// Count temporary collection operations only while normalizing, before assertions run.
const nativeOperations = Object.fromEntries(['filter','map','sort'].map(name => [name, Array.prototype[name]]));
const operations = {filter:0,map:0,sort:0};
function observeNormalization(values, keys) {
  for (const name of Object.keys(operations)) {
    operations[name] = 0;
    Array.prototype[name] = function(...args) { operations[name]++; return Reflect.apply(nativeOperations[name], this, args); };
  }
  try { return normalizeMessageArgs(values, keys); }
  finally { for (const name of Object.keys(operations)) Array.prototype[name] = nativeOperations[name]; }
}
for (const arity of [0,1,2,8,32,128]) {
  const keys = Array.from({length:arity}, (_, index) => 'key'+index);
  const record = Object.fromEntries(keys.map(key => [key,key]));
  assert.deepEqual(observeNormalization([record], keys), keys);
  assert.deepEqual(operations, {filter:0,map:1,sort:0}, 'valid named arguments only allocate the result map');
}
const classifications = [];
const checkedKeys = ['first','second'];
checkedKeys.includes = function(key) { classifications.push(key); return Array.prototype.includes.call(this,key); };
const observedString = globalThis.String;
globalThis.String = function(value) { classifications.push('string:'+observedString(value)); return observedString(value); };
try {
  assert.throws(() => normalizeMessageArgs([{first:'A',second:'B',z:0,a:0}], checkedKeys), TypeError);
} finally { globalThis.String = observedString; }
assert.deepEqual(classifications, ['first','second','z','a','string:z','string:a']);
const frozen = Object.freeze(['Ada']);
assert.equal(normalizeMessageArgs(frozen,['first']),frozen);
console.log('ok');
"#,
    );
    assert_eq!(output, "ok");
}

fn assert_snapshot(path: &str, snapshot: &str) {
    if std::env::var_os("LINGUINI_UPDATE_SNAPSHOTS").is_some() {
        let path = repo_root().join(path);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).expect("create snapshot dir");
        }
        fs::write(path, snapshot).expect("write snapshot");
    }

    let expected = fs::read_to_string(repo_root().join(path)).expect("read snapshot");
    assert_eq!(snapshot, expected);
}

fn repo_root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("repo root")
}

#[test]
fn project_codegen_owns_multilocale_index_files() {
    use crate::{EcmaLocaleModule, EcmaProjectOptions};

    let files = generate_project_files(
        &Default::default(),
        &[
            EcmaLocaleModule {
                locale: "en".to_owned(),
                module: Default::default(),
            },
            EcmaLocaleModule {
                locale: "ru".to_owned(),
                module: Default::default(),
            },
        ],
        &EcmaProjectOptions {
            declaration: true,
            tree_shaking: false,
            included_messages: Vec::new(),
            base_locale: Some("en".to_owned()),
            ..EcmaProjectOptions::default()
        },
    )
    .expect("project codegen");

    let index = files
        .iter()
        .find(|file| file.path == "index.js")
        .expect("index.js");
    assert!(index
        .contents
        .contains("import locale_en from \"./locales/en.js\";"));
    assert!(!index
        .contents
        .contains("import locale_ru from \"./locales/ru.js\";"));
    assert!(index
        .contents
        .contains("ru: () => import(\"./locales/ru.js\").then((module) => module.default)"));
    assert!(index.contents.contains("prepareLinguini"));
    assert!(index.contents.contains("from \"./locale.js\""));
    let index_declaration = files
        .iter()
        .find(|file| file.path == "index.d.ts")
        .expect("index declarations");
    assert!(index_declaration
        .contents
        .contains("export type { Locale, TextDirection }"));
    assert!(!index.contents.contains("export type"));
    let locale = files
        .iter()
        .find(|file| file.path == "locale.js")
        .expect("locale.js");
    assert!(locale
        .contents
        .contains("export const locales = /** @type {const} */ ([\"en\", \"ru\"])"));
    assert!(!locale.contents.contains("./locales/"));
    assert!(!locale.contents.contains("./messages"));
    let gitignore = files
        .iter()
        .find(|file| file.path == ".gitignore")
        .expect("generated gitignore");
    assert_eq!(
        gitignore.contents,
        "# Generated by Linguini. Do not edit.\n*\n"
    );
    assert_eq!(
        files
            .iter()
            .map(|file| file.path.as_str())
            .collect::<Vec<_>>(),
        [
            "shared.js",
            "messages.js",
            ".gitignore",
            "shared.d.ts",
            "messages.d.ts",
            "locales/en/_runtime.js",
            "locales/en.js",
            "locales/en.d.ts",
            "locales/ru/_runtime.js",
            "locales/ru.js",
            "locales/ru.d.ts",
            "locale.js",
            "locale.d.ts",
            "index.js",
            "index.d.ts",
        ]
    );
    for forbidden in [
        ["coo", "kie"].concat(),
        ["localize", "Href"].concat(),
        ["Middle", "ware"].concat(),
    ] {
        assert!(!index.contents.contains(&forbidden));
    }
}

#[test]
fn project_codegen_can_omit_generated_gitignore() {
    let files = generate_project_files(
        &Default::default(),
        &[EcmaLocaleModule {
            locale: "en".to_owned(),
            module: Default::default(),
        }],
        &EcmaProjectOptions {
            gitignore: false,
            ..project_options("en")
        },
    )
    .expect("project codegen");

    assert!(!files.iter().any(|file| file.path == ".gitignore"));
}

#[test]
fn project_codegen_always_emits_schema_owned_messages_type_module() {
    let schema = lower_schema(&parse_schema("title\n").expect("schema"));
    let locale = lower_locale(&parse_locale("title = Title\n").expect("locale"));

    let without_declarations = generate_project_files(
        &schema,
        &[EcmaLocaleModule {
            locale: "en".to_owned(),
            module: locale.clone(),
        }],
        &EcmaProjectOptions {
            declaration: false,
            ..project_options("en")
        },
    )
    .expect("source project");
    assert!(without_declarations
        .iter()
        .any(|file| file.path == "messages.js"));
    assert!(!without_declarations
        .iter()
        .any(|file| file.path == "messages.d.ts"));

    let with_declarations = generate_project_files(
        &schema,
        &[EcmaLocaleModule {
            locale: "en".to_owned(),
            module: locale,
        }],
        &project_options("en"),
    )
    .expect("declaration project");
    for file in crate::generate_schema_files(&schema) {
        assert!(with_declarations.contains(&file), "{}", file.path);
        assert_eq!(
            without_declarations.contains(&file),
            file.path.ends_with(".js"),
            "{}",
            file.path
        );
    }
    assert!(with_declarations
        .iter()
        .any(|file| file.path == "messages.js"));
    assert!(with_declarations
        .iter()
        .any(|file| file.path == "messages.d.ts"));
}

#[test]
fn javascript_schema_codegen_owns_jsdoc_and_declaration_companions() {
    let schema = lower_schema(
        &parse_schema(
            "/// Tone docs\nenum Tone { warm, cool }\ntype Amount = Number\nhello(tone: Tone)\n",
        )
        .expect("schema"),
    );

    let files = crate::generate_schema_files(&schema);
    assert_eq!(
        files
            .iter()
            .map(|file| file.path.as_str())
            .collect::<Vec<_>>(),
        ["shared.js", "messages.js", "shared.d.ts", "messages.d.ts"]
    );
    for file in &files {
        assert_snapshot(
            &format!("tests/fixtures/golden/snapshots/js-schema/{}", file.path),
            &file.contents,
        );
    }

    let shared = files
        .iter()
        .find(|file| file.path == "shared.js")
        .expect("shared JavaScript");
    assert!(shared.contents.contains("Tone docs"));
    let declarations = files
        .iter()
        .find(|file| file.path == "shared.d.ts")
        .unwrap();
    for (name, ty) in [
        ("Tone", "\"warm\" | \"cool\""),
        ("Amount", "number | bigint | string"),
    ] {
        assert!(shared
            .contents
            .contains(&format!("@typedef {{{ty}}} {name}")));
        assert!(declarations
            .contents
            .contains(&format!("export type {name} = {ty};")));
    }
    assert!(!shared.contents.contains("selectBranch"));
    assert!(!declarations.contents.contains("selectBranch"));
    assert!(!shared.contents.contains("export type"));
    assert!(!shared.contents.contains(" as Record"));

    let messages = files
        .iter()
        .find(|file| file.path == "messages.d.ts")
        .expect("message declarations");
    assert!(messages.contents.contains("import type { Tone }"));
    assert!(messages.contents.contains("export type LinguiniMessages"));
    assert!(messages.contents.contains("(tone: Tone): string"));
}

#[test]
fn project_codegen_emits_complete_recursive_schema_namespace_type() {
    let schema = lower_schema(
        &parse_schema(
            "/// Root docs\nroot {\n  /// Nested docs\n  nested {\n    /// Leaf docs\n    title\n    count(value: Number)\n  }\n  empty {}\n}\n",
        )
        .expect("schema"),
    );
    let locale = lower_locale(
        &parse_locale("root { nested { title = Title\ncount = Count {value} } }\n")
            .expect("locale"),
    );
    let files = generate_project_files(
        &schema,
        &[EcmaLocaleModule {
            locale: "en".to_owned(),
            module: locale,
        }],
        &project_options("en"),
    )
    .expect("project files");
    let messages = files
        .iter()
        .find(|file| file.path == "messages.d.ts")
        .expect("messages type module")
        .contents
        .clone();
    assert!(messages.contains("/** Root docs */"));
    assert!(messages.contains("/** Nested docs */"));
    assert!(messages.contains("/** Leaf docs */"));
    assert!(messages.contains("readonly title: string;"));
    assert!(messages.contains("(value: number | bigint | string): string;"));
    assert!(messages.contains("(args: { value: number | bigint | string }): string;"));
    assert!(!messages.contains("empty"));
}

#[test]
fn project_codegen_escapes_recursive_namespace_docs_and_keys() {
    use linguini_ir::{
        IrGroup, IrMessage, IrModuleBuilder, IrParameter, IrText, IrTextBlockMode, IrTextPart,
    };
    use linguini_syntax::Span;

    let names = [
        "top.class.foo-bar.deep.leaf-value",
        "top.class.foo-bar.deep.invoke",
    ];
    let schema = IrModuleBuilder::new()
        .push_message(IrMessage {
            name: names[0].to_owned(),
            docs: vec!["Value leaf\nsecond */ terminator".to_owned()],
            parameters: Vec::new(),
            body: None,
        })
        .push_message(IrMessage {
            name: names[1].to_owned(),
            docs: vec!["Callable leaf".to_owned()],
            parameters: vec![IrParameter {
                name: "count".to_owned(),
                ty: "Number".to_owned(),
            }],
            body: None,
        })
        .push_group(IrGroup {
            name: "top".to_owned(),
            docs: vec!["Top group\nline */ terminator".to_owned()],
            span: Span::new(0, 1),
        })
        .push_group(IrGroup {
            name: "top.class".to_owned(),
            docs: vec!["Reserved class".to_owned()],
            span: Span::new(0, 1),
        })
        .push_group(IrGroup {
            name: "top.class.foo-bar".to_owned(),
            docs: vec!["Unsafe namespace".to_owned()],
            span: Span::new(0, 1),
        })
        .push_group(IrGroup {
            name: "top.class.foo-bar.deep".to_owned(),
            docs: vec!["Deep namespace".to_owned()],
            span: Span::new(0, 1),
        })
        .push_group(IrGroup {
            name: "top.class.foo-bar.deep.empty".to_owned(),
            docs: vec!["Empty namespace".to_owned()],
            span: Span::new(0, 1),
        })
        .build()
        .expect("fixture schema is unique by construction");
    let locale = names
        .iter()
        .fold(IrModuleBuilder::new(), |builder, name| {
            builder.push_message(IrMessage {
                name: (*name).to_owned(),
                docs: Vec::new(),
                parameters: Vec::new(),
                body: Some(IrText {
                    parts: vec![IrTextPart::Text("ok".to_owned())],
                    mode: IrTextBlockMode::Inline,
                    span: Span::new(0, 2),
                }),
            })
        })
        .build()
        .expect("fixture locale is unique by construction");
    let schema = linguini_ir::SchemaIr::try_from_module(schema)
        .expect("fixture contains only schema declarations");
    let locale = linguini_ir::LocaleIr::try_from_module(locale)
        .expect("fixture contains only locale declarations");
    let files = generate_project_files(
        &schema,
        &[EcmaLocaleModule {
            locale: "en".to_owned(),
            module: locale,
        }],
        &project_options("en"),
    )
    .expect("project files");
    let messages = files
        .iter()
        .find(|file| file.path == "messages.d.ts")
        .expect("messages type module")
        .contents
        .clone();

    assert_eq!(
        messages,
        r#"export type LinguiniMessages = {
  /**
   * Top group
   * line * / terminator
   */
  readonly top: {
    /** Reserved class */
    readonly "class": {
      /** Unsafe namespace */
      readonly "foo-bar": {
        /** Deep namespace */
        readonly deep: {
          /**
           * Value leaf
           * second * / terminator
           */
          readonly "leaf-value": string;
          readonly invoke: {
            /**
             * Callable leaf
             *
             * @param {number | bigint | string} count
             * @returns {string}
             */
            (count: number | bigint | string): string;
            /**
             * Callable leaf
             *
             * @param {{ count: number | bigint | string }} args
             * @returns {string}
             */
            (args: { count: number | bigint | string }): string;
          };
        };
      };
    };
  };
};
"#
    );
    assert!(!messages.contains("empty"));
}

#[test]
fn project_runtime_index_snapshot_is_stable() {
    let files = generate_project_files(
        &Default::default(),
        &[
            EcmaLocaleModule {
                locale: "en".to_owned(),
                module: Default::default(),
            },
            EcmaLocaleModule {
                locale: "ru".to_owned(),
                module: Default::default(),
            },
        ],
        &EcmaProjectOptions {
            declaration: true,
            tree_shaking: false,
            included_messages: Vec::new(),
            base_locale: Some("en".to_owned()),
            ..EcmaProjectOptions::default()
        },
    )
    .expect("project codegen");

    let index = files
        .iter()
        .find(|file| file.path == "index.js")
        .expect("index.js");
    assert_snapshot(
        "tests/fixtures/golden/snapshots/js-baseline-runtime/index.js",
        &index.contents,
    );
}

#[test]
fn project_codegen_filters_messages_in_tree_shaking_mode() {
    use crate::{EcmaLocaleModule, EcmaProjectOptions};

    let schema = lower_schema(&parse_schema("keep\ndrop\ngroup { label help }\n").expect("schema"));
    let locale = lower_locale(
        &parse_locale("keep = Keep\ndrop = Drop\ngroup {\n  label = Label\n  help = Help\n}\n")
            .expect("locale"),
    );

    let files = generate_project_files(
        &schema,
        &[EcmaLocaleModule {
            locale: "en".to_owned(),
            module: locale.clone(),
        }],
        &EcmaProjectOptions {
            declaration: true,
            tree_shaking: true,
            included_messages: vec!["keep".to_owned(), "group.label".to_owned()],
            base_locale: Some("en".to_owned()),
            ..EcmaProjectOptions::default()
        },
    )
    .expect("project codegen");

    let locale_module = files
        .iter()
        .find(|file| file.path == "locales/en.js")
        .expect("locale module");
    let messages_type = files
        .iter()
        .find(|file| file.path == "messages.js")
        .expect("messages type module");
    assert!(messages_type.contents.contains("readonly keep: string;"));
    assert!(messages_type.contents.contains("readonly group:"));
    assert!(messages_type.contents.contains("readonly label: string;"));
    assert!(!messages_type.contents.contains("readonly drop: string;"));
    assert!(!messages_type.contents.contains("readonly help: string;"));
    assert!(locale_module
        .contents
        .contains("export const keep = \"Keep\";"));
    assert!(!locale_module.contents.contains("export const drop"));
    assert!(locale_module
        .contents
        .contains("import { group } from \"./en/group.js\";"));

    let group_module = files
        .iter()
        .find(|file| file.path == "locales/en/group.js")
        .expect("group locale module");
    assert!(group_module.contents.contains("label: \"Label\""));
    assert!(!group_module.contents.contains("help: \"Help\""));
    assert!(!locale_module.contents.contains("help: \"Help\""));

    let full_files = generate_project_files(
        &schema,
        &[EcmaLocaleModule {
            locale: "en".to_owned(),
            module: locale,
        }],
        &EcmaProjectOptions {
            declaration: true,
            tree_shaking: false,
            base_locale: Some("en".to_owned()),
            ..EcmaProjectOptions::default()
        },
    )
    .expect("full project codegen");
    for path in ["locale.js", "locale.d.ts"] {
        let selected = files.iter().find(|file| file.path == path).expect(path);
        let full = full_files
            .iter()
            .find(|file| file.path == path)
            .expect(path);
        assert_eq!(selected.contents, full.contents);
    }
}

#[test]
fn project_codegen_emits_parameterless_messages_as_values() {
    let schema = lower_schema(
        &parse_schema(
            r#"
title
account {
  label
  personalized(name: String)
}
"#,
        )
        .expect("schema"),
    );
    let locale = lower_locale(
        &parse_locale(
            r#"
let product = Linguini
title = Welcome to {product}
account {
  label = Your {product} account
  personalized = Hello {name}
}
"#,
        )
        .expect("locale"),
    );

    let files = generate_project_files(
        &schema,
        &[EcmaLocaleModule {
            locale: "en".to_owned(),
            module: locale,
        }],
        &EcmaProjectOptions {
            declaration: true,
            ..project_options("en")
        },
    )
    .expect("project codegen");

    let locale_module = files
        .iter()
        .find(|file| file.path == "locales/en.js")
        .expect("locale module");
    assert!(locale_module
        .contents
        .contains("export const title = \"Welcome to \" + product;"));
    assert!(!locale_module.contents.contains("function title("));

    let account_module = files
        .iter()
        .find(|file| file.path == "locales/en/account.js")
        .expect("account locale module");
    assert!(account_module
        .contents
        .contains("label: \"Your \" + product + \" account\","));
    assert!(!account_module.contents.contains("label: () =>"));
    assert!(account_module
        .contents
        .contains("personalized: /** @type {((name: string) => string) & ((args: { name: string }) => string)} */ ((...__lgl_args) => { const [name] = /** @type {[name: string]} */ (normalizeMessageArgs(__lgl_args, __lgl_keys_account$personalized)); return \"Hello \" + String(name); }),"));

    let locale_declaration = files
        .iter()
        .find(|file| file.path == "locales/en.d.ts")
        .expect("locale declaration");
    assert!(locale_declaration
        .contents
        .contains("export declare const title: string;"));
    assert!(!locale_declaration.contents.contains("function title("));
    let account_declaration = files
        .iter()
        .find(|file| file.path == "locales/en/account.d.ts")
        .expect("account locale declaration");
    assert!(account_declaration
        .contents
        .contains("readonly label: string;"));
    assert!(account_declaration
        .contents
        .contains("(args: { name: string }): string;"));
}

#[test]
fn project_codegen_applies_schema_formatter_aliases() {
    let schema = lower_schema(
        &parse_schema(
            r#"
type Price = Number @currency(code = "EUR")
type ShortDate = Date @date(style = "short")
total(price: Price, created: ShortDate)
plain(price: Price)
"#,
        )
        .expect("schema"),
    );
    let locale = lower_locale(
        &parse_locale(
            r#"
total = Total {price} on {created}
plain = Raw {price @number}
"#,
        )
        .expect("locale"),
    );

    let files = generate_project_files(
        &schema,
        &[EcmaLocaleModule {
            locale: "en".to_owned(),
            module: locale,
        }],
        &project_options("en"),
    )
    .expect("project codegen");

    let locale_module = files
        .iter()
        .find(|file| file.path == "locales/en.js")
        .expect("locale module");
    assert!(!locale_module.contents.contains("FORMATTER_DATA"));
    assert!(!locale_module.contents.contains("GeneratedNumberPattern"));
    assert!(!locale_module.contents.contains("Intl.DateTimeFormat"));
    assert!(!locale_module.contents.contains("replace(/[#0"));
    assert!(locale_module.contents.contains(
        "import { formatCurrency_code_EUR, formatDate_style_short, formatNumber } from \"./en/_runtime.js\";"
    ));
    assert!(!locale_module.contents.contains("function formatCurrency("));
    assert!(locale_module
        .contents
        .contains("formatCurrency_code_EUR(price)"));
    assert!(!locale_module.contents.contains("function formatDate("));
    assert!(locale_module
        .contents
        .contains("formatDate_style_short(created)"));
    let shared_module = files
        .iter()
        .find(|file| file.path == "shared.js")
        .expect("shared module");
    assert!(shared_module
        .contents
        .contains("@typedef {globalThis.Date | number | string} ShortDate"));
    assert!(locale_module.contents.contains("export function plain()"));
    assert!(locale_module.contents.contains("formatNumber(price)"));
    let runtime = files
        .iter()
        .find(|file| file.path == "locales/en/_runtime.js")
        .expect("locale runtime");
    assert!(runtime.contents.contains("export function formatNumber("));
    assert!(runtime
        .contents
        .contains("export function formatCurrency_code_EUR("));
    assert!(runtime
        .contents
        .contains("export function formatDate_style_short("));
    assert!(runtime.contents.contains("const date = coerceDate(value);"));
    assert_eq!(
        files
            .iter()
            .filter(|file| file.path.ends_with("/_runtime.js"))
            .count(),
        1
    );
}

#[test]
fn project_namespace_modules_share_the_locale_runtime() {
    let schema = lower_schema(
        &parse_schema("account { total(value: Number) }\nstatus { ready }\n").expect("schema"),
    );
    let locale = lower_locale(
        &parse_locale(
            "let prefix = Total\n\
             form Amount(Plural) { one => item\n_ => items }\n\
             fn Render(value: String) { _ => {value} }\n\
             account { total = {prefix} {Render(Amount(value))}: {value @number} }\n\
             status { ready = Ready }\n",
        )
        .expect("locale"),
    );
    let files = generate_project_files(
        &schema,
        &[EcmaLocaleModule {
            locale: "en".to_owned(),
            module: locale,
        }],
        &project_options("en"),
    )
    .expect("project codegen");

    let namespace = files
        .iter()
        .find(|file| file.path == "locales/en/account.js")
        .expect("namespace module");
    assert!(namespace
        .contents
        .contains("import { formatNumber } from \"./_runtime.js\";"));
    assert!(namespace
        .contents
        .contains("import { prefix, Amount, Render } from \"./_globals.js\";"));
    assert!(!namespace.contents.contains("function formatNumber("));
    assert!(!namespace.contents.contains("const prefix ="));
    assert!(!namespace.contents.contains("function Amount("));
    assert!(!namespace.contents.contains("function Render("));
    assert!(namespace.contents.contains("Render(Amount(value))"));
    let barrel = files
        .iter()
        .find(|file| file.path == "locales/en.js")
        .expect("locale barrel");
    assert!(!barrel.contents.contains("formatNumber"));
    assert!(!barrel.contents.contains("_globals.js"));
    assert!(!barrel.contents.contains("const prefix ="));
    let static_namespace = files
        .iter()
        .find(|file| file.path == "locales/en/status.js")
        .expect("static namespace");
    assert!(!static_namespace.contents.contains("_globals.js"));
    assert!(!static_namespace.contents.contains("_runtime.js"));
    let runtime = files
        .iter()
        .find(|file| file.path == "locales/en/_runtime.js")
        .expect("locale runtime");
    assert_eq!(
        runtime
            .contents
            .matches("export function formatNumber(")
            .count(),
        1
    );
    let globals = files
        .iter()
        .find(|file| file.path == "locales/en/_globals.js")
        .expect("locale globals");
    assert_eq!(globals.contents.matches("const prefix =").count(), 1);
    assert_eq!(globals.contents.matches("function Amount(").count(), 1);
    assert_eq!(globals.contents.matches("function Render(").count(), 1);
    assert!(globals
        .contents
        .contains("export { prefix, Amount, Render };"));
    assert_eq!(
        execute_project(
            &files,
            r#"const { account, status } = await import('./locales/en.js'); console.log(JSON.stringify([account.total(1), account.total({value: 2}), status.ready]));"#
        ),
        r#"["Total item: 1","Total items: 2","Ready"]"#
    );
}

#[test]
fn project_global_imports_follow_direct_edges_and_lexical_scope() {
    let schema_text = concat!(
        "enum Fruit { apple }\ntype Item = Fruit\n",
        "shop { fruit(item: Item, other: String, count: Number) }\n",
    );
    let locale_text = concat!(
        "let unused = Unused global\nlet base = Fresh\nlet leaf = {base}\n",
        "fn Render(value: String) { _ => {leaf} {value} }\n",
        "impl Fruit { apple { form nom(Plural) {\n one => apple\n _ => apples\n} } }\n",
        "shop { fruit = {Render(fn(item: other, next: item) { _ => {next.nom(count)} })} }\n",
    );
    let schema_id = linguini_syntax::SourceId(11);
    let locale_id = linguini_syntax::SourceId(12);
    let schema = lower_schema(&linguini_syntax::parse_schema_in(schema_text, schema_id).unwrap());
    let locale = lower_locale(&linguini_syntax::parse_locale_in(locale_text, locale_id).unwrap());
    let options = project_options("en");
    let locales = [
        EcmaLocaleModule {
            locale: "en".to_owned(),
            module: locale,
        },
        EcmaLocaleModule {
            locale: "en-US".to_owned(),
            module: Default::default(),
        },
    ];
    let project = ValidatedEcmaProject::try_new(&schema, &locales, &options).unwrap();
    let mut files = crate::generate_project_files(&project).unwrap();
    let namespace = files
        .iter()
        .find(|file| file.path == "locales/en/shop.js")
        .unwrap();
    assert!(namespace
        .contents
        .contains("import { Render, fruit_inline } from \"./_globals.js\";"));
    assert!(!namespace.contents.contains("unused"));
    let closure = project
        .message_dependency_closure("en", "shop.fruit")
        .unwrap();
    assert_eq!(
        closure
            .locale_module()
            .variables()
            .iter()
            .map(|item| item.name.as_str())
            .collect::<Vec<_>>(),
        ["base", "leaf"]
    );
    assert_eq!(
        execute_project(
            &files,
            r#"const { shop } = await import('./locales/en.js'); const regional = await import('./locales/en-US.js'); console.log(JSON.stringify([shop.fruit('apple', 'ignored', 1), shop.fruit({item: 'apple', other: 'ignored', count: 2}), regional.shop.fruit('apple', 'ignored', 2)]));"#,
        ),
        r#"["Fresh apple","Fresh apples","Fresh apples"]"#
    );
    let sources = [
        crate::EcmaSource::new(schema_id, "schema.lgs", schema_text),
        crate::EcmaSource::new(locale_id, "en.lgl", locale_text),
    ];
    for artifact in project.semantic_artifacts().unwrap() {
        assert_ne!(artifact.name, "unused");
        let compiled =
            crate::compile_bundler_semantic_module(&project, &artifact, &sources).unwrap();
        files.push(EcmaGeneratedFile {
            path: artifact.module_path,
            contents: compiled.code,
        });
    }
    let artifact = project.message_artifacts().unwrap().remove(0);
    assert_eq!(
        artifact
            .semantic_imports
            .iter()
            .map(|import| import.name.as_str())
            .collect::<Vec<_>>(),
        ["Render", "fruit_inline"]
    );
    let compiled =
        crate::compile_bundler_message_artifact_module(&project, &artifact, &sources).unwrap();
    files.push(EcmaGeneratedFile {
        path: artifact.module_path.clone(),
        contents: compiled.code,
    });
    assert_eq!(
        execute_project(
            &files,
            &format!(
                "const {{ message: fruit }} = await import('./{}'); console.log(JSON.stringify([fruit('apple', 'ignored', 1), fruit({{item: 'apple', other: 'ignored', count: 2}})]));",
                artifact.module_path
            ),
        ),
        r#"["Fresh apple","Fresh apples"]"#
    );
}

#[test]
fn project_literal_helper_names_do_not_require_runtime_exports() {
    use linguini_syntax::{parse_locale_in, parse_schema_in, SourceId};
    let schema_source = "literal\nglobal\ncalled\n";
    let locale_source = concat!(
        "let label = selectBranch( formatNumber( pluralEn(\n",
        "fn Ready() {\n _ => selectBranch( formatNumber( pluralEn(\n}\n",
        "literal = selectBranch( formatNumber( pluralEn(\n",
        "global = {label}\ncalled = {Ready()}\n",
    );
    let schema = lower_schema(&parse_schema_in(schema_source, SourceId(1)).unwrap());
    let locales = [EcmaLocaleModule {
        locale: "en".into(),
        module: lower_locale(&parse_locale_in(locale_source, SourceId(2)).unwrap()),
    }];
    let options = project_options("en");
    let project = ValidatedEcmaProject::try_new(&schema, &locales, &options).unwrap();
    let mut files = crate::generate_project_files(&project).unwrap();
    let sources = [
        crate::EcmaSource::new(SourceId(1), "schema.lgs", schema_source),
        crate::EcmaSource::new(SourceId(2), "en.lgl", locale_source),
    ];
    for artifact in project.semantic_artifacts().unwrap() {
        let compiled =
            crate::compile_bundler_semantic_module(&project, &artifact, &sources).unwrap();
        assert!(
            !compiled
                .code
                .lines()
                .any(|line| line.starts_with("import ")),
            "{}",
            compiled.code
        );
        files.push(EcmaGeneratedFile {
            path: artifact.module_path,
            contents: compiled.code,
        });
    }
    let mut facade = String::new();
    for artifact in project.message_artifacts().unwrap() {
        let compiled =
            crate::compile_bundler_message_artifact_module(&project, &artifact, &sources).unwrap();
        assert!(
            !compiled
                .code
                .lines()
                .any(|line| line.starts_with("import ") && line.contains("selectBranch")),
            "{}",
            compiled.code
        );
        facade.push_str(&format!(
            "export {{message as {}}} from \"./{}\";\n",
            artifact.message, artifact.module_path
        ));
        files.push(EcmaGeneratedFile {
            path: artifact.module_path,
            contents: compiled.code,
        });
    }
    files.push(EcmaGeneratedFile {
        path: "physical.js".into(),
        contents: facade,
    });
    let runtime = files
        .iter()
        .find(|file| file.path == "locales/en/_runtime.js")
        .unwrap();
    assert!(runtime.contents.is_empty());
    assert_eq!(
        execute_project(
            &files,
            r#"
import assert from 'node:assert/strict';
const ordinary=await import('./locales/en.js');
const physical=await import('./physical.js');
for(const messages of [ordinary,physical]) {
  for(const name of ['literal','global','called']) {
    assert.equal(messages[name],'selectBranch( formatNumber( pluralEn(');
  }
}
console.log('ok');
"#
        ),
        "ok"
    );
}

#[test]
fn project_codegen_applies_cldr_currency_minor_units() {
    let schema = lower_schema(
        &parse_schema("dollar(value: Decimal)\nyen(value: Decimal)\nlowercase(value: Decimal)\ndinar(value: Decimal)\nuf(value: Decimal)\n")
            .expect("schema"),
    );
    let locale = lower_locale(
        &parse_locale(
            "dollar = {value @currency(code = \"USD\")}\n\
yen = {value @currency(code = \"JPY\")}\n\
lowercase = {value @currency(code = \"jpy\")}\n\
dinar = {value @currency(code = \"KWD\")}\n\
uf = {value @currency(code = \"CLF\")}\n",
        )
        .expect("locale"),
    );

    let files = generate_project_files(
        &schema,
        &[EcmaLocaleModule {
            locale: "en".to_owned(),
            module: locale,
        }],
        &project_options("en"),
    )
    .expect("project codegen");
    let module = files
        .iter()
        .find(|file| file.path == "locales/en.js")
        .expect("locale module");

    assert!(module.contents.contains("formatCurrency_code_JPY(value)"));
    assert!(module.contents.contains("formatCurrency_code_KWD(value)"));
    assert!(module.contents.contains("formatCurrency_code_CLF(value)"));
    assert_eq!(
        execute_project(
            &files,
            r#"const { yen, dinar, uf } = await import('./locales/en.js'); console.log(JSON.stringify([yen('1234.56789'),dinar('1234.56789'),uf('1234.56789')]));"#
        ),
        r#"["¥1,235","KWD 1,234.568","CLF 1,234.5679"]"#
    );
    assert_eq!(
        execute_project(
            &files,
            r#"const { dollar, yen, lowercase, dinar, uf } = await import('./locales/en.js'); console.log(JSON.stringify([dollar('1.005'),yen('1.25'),lowercase('1.25'),dinar('1.2345'),uf('1.23456')]));"#
        ),
        r#"["$1.01","¥1","¥1","KWD 1.235","CLF 1.2346"]"#
    );
}

#[test]
fn project_inline_dispatch_keeps_unselected_formatter_results_lazy() {
    let schema = lower_schema(
        &parse_schema("enum Choice { safe, format }\nrender(choice: Choice, value: Number)\n")
            .unwrap(),
    );
    let locale = lower_locale(
        &parse_locale("render = {fn(choice) {\n  safe => Safe\n  _ => {value}\n}}\n").unwrap(),
    );
    let files = generate_project_files(
        &schema,
        &[EcmaLocaleModule {
            locale: "en".to_owned(),
            module: locale,
        }],
        &project_options("en"),
    )
    .unwrap();
    assert_eq!(
        execute_project(
            &files,
            r#"const { render } = await import('./locales/en.js'); const result = [render('safe', 'invalid'), render('format', '1234.5')]; try { render('format', 'invalid'); throw new Error('selected formatter did not run'); } catch(error) { if (!(error instanceof RangeError)) throw error; result.push(error.name); } console.log(JSON.stringify(result));"#
        ),
        r#"["Safe","1,234.5","RangeError"]"#
    );
}

#[test]
fn project_validation_rejects_missing_required_formatter_data() {
    let schema = lower_schema(&parse_schema("dated(value: Date)\n").expect("schema"));
    let locale = lower_locale(&parse_locale("dated = {value}\n").expect("locale"));

    let error = ValidatedEcmaProject::try_new(
        &schema,
        &[EcmaLocaleModule {
            locale: "haw".to_owned(),
            module: locale,
        }],
        &project_options("haw"),
    )
    .expect_err("Hawaiian date data is intentionally absent from the compiled CLDR artifact");

    assert_eq!(
        error,
        EcmaCodegenError::MissingDateFormatting {
            locale: "haw".to_owned(),
        }
    );
}

#[test]
fn project_codegen_applies_primitive_schema_formatters() {
    let schema = lower_schema(
        &parse_schema("summary(count: Number, amount: Decimal, created: Date)\n").expect("schema"),
    );
    let locale =
        lower_locale(&parse_locale("summary = {count} / {amount} / {created}\n").expect("locale"));

    let files = generate_project_files(
        &schema,
        &[EcmaLocaleModule {
            locale: "en".to_owned(),
            module: locale,
        }],
        &project_options("en"),
    )
    .expect("project codegen");

    let locale_module = files
        .iter()
        .find(|file| file.path == "locales/en.js")
        .expect("locale module");
    assert!(locale_module.contents.contains("formatNumber(count)"));
    assert!(locale_module.contents.contains("formatNumber(amount)"));
    assert!(locale_module.contents.contains("formatDate(created"));
}

#[test]
fn project_codegen_emits_locale_default_numbering_digits() {
    let schema = lower_schema(
        &parse_schema("summary(count: Number, amount: Decimal, created: Date)\n").expect("schema"),
    );
    let locale =
        lower_locale(&parse_locale("summary = {count} / {amount} / {created}\n").expect("locale"));

    let files = generate_project_files(
        &schema,
        &[EcmaLocaleModule {
            locale: "fa".to_owned(),
            module: locale,
        }],
        &project_options("fa"),
    )
    .expect("Persian project codegen");
    let runtime = files
        .iter()
        .find(|file| file.path == "locales/fa/_runtime.js")
        .expect("Persian locale runtime");

    assert!(runtime.contents.contains("۰۱۲۳۴۵۶۷۸۹"));
    assert!(!runtime.contents.contains("formatGeneratedNumber"));
    assert_eq!(
        execute_project(
            &files,
            r#"const { summary } = await import('./locales/fa.js'); console.log(summary('1234.5','67.89','2024-01-02'));"#
        ),
        "۱٬۲۳۴٫۵ / ۶۷٫۸۹ / ۲ ژانویه ۲۰۲۴"
    );
}

#[test]
fn project_codegen_preserves_localized_negative_decimal_and_currency_affixes() {
    let schema = lower_schema(
        &parse_schema(
            "decimal(value: Number)\ncurrency(value: Decimal)\naccounting(value: Decimal)\n",
        )
        .unwrap(),
    );
    let locale = lower_locale(&parse_locale("decimal = {value}\ncurrency = {value @currency(code = \"USD\")}\naccounting = {value @currency(code = \"USD\", accounting = \"true\")}\n").unwrap());
    let files = generate_project_files(
        &schema,
        &[EcmaLocaleModule {
            locale: "fa".into(),
            module: locale,
        }],
        &project_options("fa"),
    )
    .unwrap();
    assert_eq!(
        execute_project(
            &files,
            r#"
Intl.NumberFormat = class {constructor(){throw Error('no host formatter');}};
const {decimal,currency,accounting}=await import('./locales/fa.js');
console.log([decimal('-1234.5'),decimal(-0),currency('-1234.5'),accounting('-1234.5')].join('|'));
"#
        ),
        [
            "\u{200e}−۱٬۲۳۴٫۵",
            "\u{200e}−۰",
            "\u{200e}−\u{200e}$۱٬۲۳۴٫۵۰",
            "\u{200e}($\u{a0}۱٬۲۳۴٫۵۰)"
        ]
        .join("|")
    );
}

#[test]
fn project_codegen_emits_inline_function_dispatch_with_captured_values() {
    let schema = lower_schema(
        &parse_schema(
            "enum Gender { masculine, feminine, other }\ngreeting(name: String, gender: Gender)\n",
        )
        .expect("schema"),
    );
    let locale = lower_locale(
        &parse_locale(
            "greeting = Hello {fn(gender) {\n\
               masculine => dear {name}\n\
               feminine => kind {name}\n\
               _ => friend {name}\n\
             }}!\n",
        )
        .expect("locale"),
    );

    let files = generate_project_files(
        &schema,
        &[EcmaLocaleModule {
            locale: "en".to_owned(),
            module: locale,
        }],
        &project_options("en"),
    )
    .expect("project codegen");
    let module = files
        .iter()
        .find(|file| file.path == "locales/en.js")
        .expect("locale module");

    assert!(module.contents.contains("greeting_inline(gender, name)"));
    assert!(!files
        .iter()
        .filter(|file| file.path.starts_with("locales/"))
        .any(|file| file.contents.contains("selectBranch(")));
    assert_eq!(
        execute_project(
            &files,
            r#"const { greeting } = await import('./locales/en.js'); console.log(JSON.stringify(['masculine', 'feminine', 'other'].map(gender => greeting({name:'Alex', gender}))));"#
        ),
        r#"["Hello dear Alex!","Hello kind Alex!","Hello friend Alex!"]"#
    );
}

#[test]
fn project_codegen_normalizes_inferred_plural_inline_selectors() {
    let schema = lower_schema(&parse_schema("summary(count: Number)\n").expect("schema"));
    let locale = lower_locale(
        &parse_locale(
            "fn Render(category: Plural) {\n  _ => {fn(category) {\n    one => one\n    _ => other\n  }}\n}\nsummary = {Render(count)}\n",
        )
        .expect("locale"),
    );

    let files = generate_project_files(
        &schema,
        &[EcmaLocaleModule {
            locale: "en".to_owned(),
            module: locale,
        }],
        &project_options("en"),
    )
    .expect("project codegen");
    let module = files
        .iter()
        .find(|file| file.path == "locales/en/_globals.js")
        .expect("locale globals module");

    assert!(module.contents.contains("pluralEn(plural)"));
    assert!(!module.contents.contains("selectBranch("));
    assert_eq!(
        execute_project(
            &files,
            r#"const { summary } = await import('./locales/en.js'); console.log(JSON.stringify([1,2,'one','other'].map(summary)));"#
        ),
        r#"["one","other","one","other"]"#
    );
}

#[test]
fn project_codegen_keeps_form_parameter_types_in_inline_branches() {
    let schema = lower_schema(
        &parse_schema("enum Fruit { apple }\nsummary(fruit: Fruit, count: Number)\n")
            .expect("schema"),
    );
    let locale = lower_locale(
        &parse_locale(
            "impl Fruit {\n  apple {\n    form label(count: Plural) {\n      one => {fn(count) {\n        one => one\n        _ => other\n      }}\n      _ => fallback\n    }\n  }\n}\nsummary = {fruit.label(count)}\n",
        )
        .expect("locale"),
    );

    let files = generate_project_files(
        &schema,
        &[EcmaLocaleModule {
            locale: "en".to_owned(),
            module: locale,
        }],
        &project_options("en"),
    )
    .expect("project codegen");
    let module = files
        .iter()
        .find(|file| file.path == "locales/en/_globals.js")
        .expect("locale globals module");

    assert!(module
        .contents
        .contains("@type {(count: number | bigint | string) => string}"));
    assert!(module.contents.contains("pluralEn(plural)"));
    assert!(!module.contents.contains("selectBranch("));
    assert_eq!(
        execute_project(
            &files,
            r#"const { summary } = await import('./locales/en.js'); console.log(JSON.stringify([1,2,'one','other'].map(count => summary('apple', count))));"#
        ),
        r#"["one","fallback","one","fallback"]"#
    );
}

#[test]
fn project_codegen_internal_parameters_do_not_collide_with_source_names() {
    let schema = lower_schema(
        &parse_schema("enum Tone { formal, casual }\nsummary(tone: Tone, value: String)\n")
            .expect("schema"),
    );
    let locale = lower_locale(
        &parse_locale(
            "fn Wrap(Tone, __lgl_p0: String) {\n  formal => {__lgl_p0}\n  _ => {__lgl_p0}\n}\nsummary = {fn(tone, __lgl_inline_selector_0: Wrap(tone, value)) {\n  formal => {__lgl_inline_selector_0}\n  _ => {__lgl_inline_selector_0}\n}}\n",
        )
        .expect("locale"),
    );

    let files = generate_project_files(
        &schema,
        &[EcmaLocaleModule {
            locale: "en".to_owned(),
            module: locale,
        }],
        &project_options("en"),
    )
    .expect("project codegen");
    let module = files
        .iter()
        .find(|file| file.path == "locales/en.js")
        .expect("locale module");

    assert!(module
        .contents
        .contains("summary_inline(tone, Wrap(tone, value))"));
    assert_eq!(
        execute_project(
            &files,
            r#"const { summary } = await import('./locales/en.js'); console.log(JSON.stringify(['formal','casual'].map(tone => summary(tone,'Kept'))));"#
        ),
        r#"["Kept","Kept"]"#
    );
}

#[test]
fn single_dispatch_key_checks_the_selector_once_even_without_a_default() {
    let schema = lower_schema(&parse_schema("enum Tone { formal }\nlabel(tone: Tone)\n").unwrap());
    let locale = lower_locale(
        &parse_locale("fn Label(Tone) {\n formal => Dear\n}\nlabel = {Label(tone)}\n").unwrap(),
    );
    let files = generate_project_files(
        &schema,
        &[EcmaLocaleModule {
            locale: "en".to_owned(),
            module: locale,
        }],
        &project_options("en"),
    )
    .unwrap();
    let globals = files
        .iter()
        .find(|file| file.path == "locales/en/_globals.js")
        .unwrap();
    assert!(
        !globals.contents.contains("switch ("),
        "{}",
        globals.contents
    );
    assert_eq!(
        execute_project(
            &files,
            r#"
import assert from "node:assert/strict";
const { label } = await import("./locales/en.js");
let reads = 0;
const key = (name) => ({ toString() { reads++; return name; } });
assert.equal(label({ tone: key("formal") }), "Dear");
assert.throws(() => label({ tone: key("absent") }), { message: 'Linguini dispatch has no branch for key "absent"' });
assert.equal(reads, 2);
console.log("ok");
"#
        ),
        "ok"
    );
}

#[test]
fn project_codegen_emits_nested_anonymous_function_dispatch() {
    let schema = lower_schema(
        &parse_schema(
            "enum Gender { masculine, feminine, other }\nsummary(gender: Gender, count: Number, name: String)\n",
        )
        .expect("schema"),
    );
    let locale = lower_locale(
        &parse_locale(
            "summary = {fn(gender, Plural(count)) {\n\
               masculine {\n\
                 one => One {name}\n\
                 other => Many {name}\n\
               }\n\
               feminine {\n\
                 one => One {name}\n\
                 other => Many {name}\n\
               }\n\
               other {\n\
                 one => One {name}\n\
                 other => Many {name}\n\
               }\n\
             }}\n",
        )
        .expect("locale"),
    );

    let files = generate_project_files(
        &schema,
        &[EcmaLocaleModule {
            locale: "en".to_owned(),
            module: locale,
        }],
        &project_options("en"),
    )
    .expect("project codegen");
    let module = files
        .iter()
        .find(|file| file.path == "locales/en.js")
        .expect("locale module");

    assert!(module
        .contents
        .contains("summary_inline(gender, pluralEn(count), name)"));
    assert!(!files
        .iter()
        .filter(|file| file.path.starts_with("locales/"))
        .any(|file| file.contents.contains("selectBranch(")));
    assert_eq!(
        execute_project(
            &files,
            r#"const { summary } = await import('./locales/en.js'); console.log(JSON.stringify(['masculine','feminine','other'].flatMap(gender => [1,2].map(count => summary(gender,count,'Alex')))));"#
        ),
        r#"["One Alex","Many Alex","One Alex","Many Alex","One Alex","Many Alex"]"#
    );
}

#[test]
fn project_codegen_uses_a_data_property_for_proto_inline_branch() {
    let schema = lower_schema(
        &parse_schema("enum Key { __proto__, other }\nlabel(key: Key)\n").expect("schema"),
    );
    let locale = lower_locale(
        &parse_locale("label = {fn(key) {\n  __proto__ => Safe\n  _ => Fallback\n}}\n")
            .expect("locale"),
    );

    let files = generate_project_files(
        &schema,
        &[EcmaLocaleModule {
            locale: "en".to_owned(),
            module: locale,
        }],
        &project_options("en"),
    )
    .expect("project codegen");
    let module = files
        .iter()
        .find(|file| file.path == "locales/en.js")
        .expect("locale module");

    assert!(module.contents.contains("label_inline(key)"));
    assert!(!files
        .iter()
        .filter(|file| file.path.starts_with("locales/"))
        .any(|file| file.contents.contains("selectBranch(")));
    assert_eq!(
        execute_project(
            &files,
            r#"const { label } = await import('./locales/en.js'); console.log(JSON.stringify(['__proto__','other','unknown'].map(label)));"#
        ),
        r#"["Safe","Fallback","Fallback"]"#
    );
}

#[test]
fn project_codegen_named_and_anonymous_functions_share_dispatch_semantics() {
    let schema = lower_schema(
        &parse_schema(
            "enum Tone { __proto__, formal, casual }\n\
             named(name: String, tone: Tone, count: Number)\n\
             anonymous(name: String, tone: Tone, count: Number)\n",
        )
        .expect("schema"),
    );
    let locale = lower_locale(
        &parse_locale(
            "fn Echo(value: String) {\n\
               _ => {value}\n\
             }\n\
             fn Choose(Tone, Plural, name: String) {\n\
               __proto__ {\n\
                 one => One {name}\n\
                 other => Many {name}\n\
               }\n\
               formal {\n\
                 one => One {name}\n\
                 other => Many {name}\n\
               }\n\
               casual {\n\
                 one => One {name}\n\
                 other => Many {name}\n\
               }\n\
             }\n\
             named = {Choose(tone, count, name)}\n\
             anonymous = {fn(tone, Plural(count), copy: Echo(name)) {\n\
               __proto__ {\n\
                 one => One {copy}\n\
                 other => Many {name}\n\
               }\n\
               formal {\n\
                 one => One {copy}\n\
                 other => Many {name}\n\
               }\n\
               casual {\n\
                 one => One {copy}\n\
                 other => Many {name}\n\
               }\n\
             }}\n",
        )
        .expect("locale"),
    );

    let files = generate_project_files(
        &schema,
        &[EcmaLocaleModule {
            locale: "en".to_owned(),
            module: locale,
        }],
        &project_options("en"),
    )
    .expect("project codegen");
    let module = files
        .iter()
        .find(|file| file.path == "locales/en.js")
        .expect("locale module");

    let globals = files
        .iter()
        .find(|file| file.path == "locales/en/_globals.js")
        .expect("locale globals module");
    assert!(globals
        .contents
        .contains("function Choose(tone, plural, name)"));
    assert!(module
        .contents
        .contains("anonymous_inline(tone, pluralEn(count), Echo(name), name)"));
    assert!(!globals.contents.contains("selectBranch("));
    assert_eq!(
        execute_project(
            &files,
            r#"const { named, anonymous } = await import('./locales/en.js'); const results = ['__proto__','formal','casual'].flatMap(tone => [1,2].map(count => [named('Alex',tone,count), anonymous('Alex',tone,count)])); let errors=0; for (const fn of [named,anonymous]) {try {fn('Alex','unknown',1)} catch(error) {if (!error.message.includes('no branch for key')) throw error; errors++}} console.log(JSON.stringify([results,errors]));"#
        ),
        r#"[[["One Alex","One Alex"],["Many Alex","Many Alex"],["One Alex","One Alex"],["Many Alex","Many Alex"],["One Alex","One Alex"],["Many Alex","Many Alex"]],2]"#
    );
}

#[test]
fn project_codegen_types_numeric_and_locale_enum_function_parameters() {
    let schema = lower_schema(
        &parse_schema(
            "enum Fruit { apple }\ndelivery(label: String, count: Number, fruit: Fruit)\n",
        )
        .expect("schema"),
    );
    let locale = lower_locale(
        &parse_locale(
            "enum Gender { male, other }\n\
             impl Fruit { apple { Gender = male } }\n\
             fn choose(Number, Gender, value: String) {\n\
               _ {\n\
                 male => {value}\n\
                 other => {value}\n\
               }\n\
             }\n\
             delivery = {choose(count, fruit.Gender, label)}\n",
        )
        .expect("locale"),
    );

    let files = generate_project_files(
        &schema,
        &[EcmaLocaleModule {
            locale: "en".to_owned(),
            module: locale,
        }],
        &project_options("en"),
    )
    .expect("project codegen");
    let module = files
        .iter()
        .find(|file| file.path == "locales/en/_globals.js")
        .expect("locale globals module");

    assert!(module
        .contents
        .contains("@typedef {\"male\" | \"other\"} Gender"));
    assert!(module
        .contents
        .contains("function choose(number, gender, value)"));
}

#[test]
fn project_codegen_normalizes_a_numeric_value_for_a_plural_form() {
    let schema = lower_schema(
        &parse_schema("enum Tone { formal, casual }\ngreeting(tone: Tone, count: Number)\n")
            .expect("schema"),
    );
    let locale = lower_locale(
        &parse_locale(
            "form Greeting(Tone, Plural) {\n\
               formal { one => Formal one\nother => Formal many }\n\
               casual { one => Casual one\nother => Casual many }\n\
             }\n\
             greeting = {Greeting(tone, count)}\n",
        )
        .expect("locale"),
    );

    let files = generate_project_files(
        &schema,
        &[EcmaLocaleModule {
            locale: "en".to_owned(),
            module: locale,
        }],
        &project_options("en"),
    )
    .expect("project codegen");
    let module = files
        .iter()
        .find(|file| file.path == "locales/en.js")
        .expect("locale module");

    assert!(module.contents.contains("Greeting(tone, count)"));
}

#[test]
fn project_codegen_emits_callable_form_variants_with_attributes() {
    let schema = lower_schema(
        &parse_schema("enum Fruit { apple }\nlabel(fruit: Fruit, count: Number)\n")
            .expect("schema"),
    );
    let locale = lower_locale(
        &parse_locale(
            r#"
impl Fruit {
  apple {
    one => apple
    _ => apples
    label = Apple
  }
}
label = {fruit(count)}: {fruit.label}
"#,
        )
        .expect("locale"),
    );

    let files = generate_project_files(
        &schema,
        &[EcmaLocaleModule {
            locale: "en".into(),
            module: locale,
        }],
        &project_options("en"),
    )
    .expect("project");
    assert!(!files
        .iter()
        .filter(|file| file.path.starts_with("locales/"))
        .any(|file| file.contents.contains("selectBranch(")));
    assert_eq!(
        execute_project(
            &files,
            r#"const { label } = await import('./locales/en.js'); console.log(JSON.stringify([1,2].map(count => label('apple',count))));"#
        ),
        r#"["apple: Apple","apples: Apple"]"#
    );
}

#[test]
fn project_codegen_preserves_every_multi_key_branch() {
    let schema = lower_schema(
        &parse_schema("enum Fruit { apple }\nlabel(fruit: Fruit, count: Number)\n")
            .expect("schema"),
    );
    let locale = lower_locale(
        &parse_locale(
            r#"
impl Fruit {
  apple {
    one, few, many => apples
    _ => fruit
  }
}
label = {fruit(count)}
"#,
        )
        .expect("locale"),
    );

    let files = generate_project_files(
        &schema,
        &[EcmaLocaleModule {
            locale: "en".into(),
            module: locale,
        }],
        &project_options("en"),
    )
    .expect("project");
    assert!(!files
        .iter()
        .filter(|file| file.path.starts_with("locales/"))
        .any(|file| file.contents.contains("selectBranch(")));
    assert_eq!(
        execute_project(
            &files,
            r#"const { label } = await import('./locales/en.js'); console.log(JSON.stringify(['one','few','many','other'].map(count => label('apple',count))));"#
        ),
        r#"["apples","apples","apples","fruit"]"#
    );
}

#[test]
fn project_validation_rejects_an_empty_locale_set() {
    let error = ValidatedEcmaProject::try_new(&Default::default(), &[], &project_options("en"))
        .expect_err("an empty locale set must be rejected");

    assert_eq!(error, EcmaCodegenError::EmptyLocaleSet);
}

#[test]
fn project_validation_rejects_duplicate_and_case_folded_locales() {
    for conflicting_locale in ["en", "EN"] {
        let error = ValidatedEcmaProject::try_new(
            &Default::default(),
            &[
                EcmaLocaleModule {
                    locale: "en".to_owned(),
                    module: Default::default(),
                },
                EcmaLocaleModule {
                    locale: conflicting_locale.to_owned(),
                    module: Default::default(),
                },
            ],
            &project_options("en"),
        )
        .expect_err("case-folded locale collisions must be rejected");

        assert_eq!(
            error,
            EcmaCodegenError::DuplicateLocale {
                locale: conflicting_locale.to_owned(),
                conflicts_with: "en".to_owned(),
            }
        );
    }
}

#[test]
fn project_validation_rejects_unsafe_locale_filenames() {
    for locale in [
        "",
        ".",
        "..",
        "../en",
        "en/us",
        r"en\us",
        "name.",
        "name ",
        "a:b",
        "CON",
        "LPT9",
        "日本語",
    ] {
        let error = ValidatedEcmaProject::try_new(
            &Default::default(),
            &[EcmaLocaleModule {
                locale: locale.to_owned(),
                module: Default::default(),
            }],
            &project_options(locale),
        )
        .expect_err("unsafe locale filename must be rejected");

        assert!(
            matches!(
                error,
                EcmaCodegenError::InvalidLocalePathComponent {
                    locale: ref rejected,
                    ..
                } if rejected == locale
            ),
            "{locale:?}: {error:?}"
        );
    }
}

#[test]
fn project_validation_rejects_namespace_filenames_beyond_portable_limits() {
    use linguini_ir::{IrMessage, IrModuleBuilder};

    let namespace = "x".repeat(241);
    let schema = IrModuleBuilder::new()
        .push_message(IrMessage {
            name: format!("{namespace}.title"),
            docs: Vec::new(),
            parameters: Vec::new(),
            body: None,
        })
        .build()
        .expect("fixture schema is unique by construction");
    let schema = linguini_ir::SchemaIr::try_from_module(schema)
        .expect("fixture contains only schema declarations");
    let error = ValidatedEcmaProject::try_new(
        &schema,
        &[EcmaLocaleModule {
            locale: "en".to_owned(),
            module: Default::default(),
        }],
        &project_options("en"),
    )
    .expect_err("oversized namespace filename must be rejected");

    assert_eq!(
        error,
        EcmaCodegenError::InvalidNamespacePathComponent {
            namespace,
            reason: "component exceeds the portable 240-byte limit",
        }
    );
}

#[test]
fn project_codegen_encodes_unsafe_namespace_filenames_and_imports() {
    use linguini_ir::{IrMessage, IrModuleBuilder, IrText, IrTextBlockMode, IrTextPart};
    use linguini_syntax::Span;

    let names = [
        "admin/path.ready",
        "CON.status",
        "日本語.title",
        "__lgl_path_434F4E.literal",
    ];
    let schema = names
        .iter()
        .fold(IrModuleBuilder::new(), |builder, name| {
            builder.push_message(IrMessage {
                name: (*name).to_owned(),
                docs: Vec::new(),
                parameters: Vec::new(),
                body: None,
            })
        })
        .build()
        .expect("fixture schema is unique by construction");
    let locale = names
        .iter()
        .fold(IrModuleBuilder::new(), |builder, name| {
            builder.push_message(IrMessage {
                name: (*name).to_owned(),
                docs: Vec::new(),
                parameters: Vec::new(),
                body: Some(IrText {
                    parts: vec![IrTextPart::Text("ok".to_owned())],
                    mode: IrTextBlockMode::Inline,
                    span: Span::new(0, 2),
                }),
            })
        })
        .build()
        .expect("fixture locale is unique by construction");
    let schema = linguini_ir::SchemaIr::try_from_module(schema)
        .expect("fixture contains only schema declarations");
    let locale = linguini_ir::LocaleIr::try_from_module(locale)
        .expect("fixture contains only locale declarations");

    let files = generate_project_files(
        &schema,
        &[EcmaLocaleModule {
            locale: "en".to_owned(),
            module: locale,
        }],
        &project_options("en"),
    )
    .expect("unsafe logical namespaces are encoded");
    let paths = files
        .iter()
        .map(|file| file.path.as_str())
        .collect::<Vec<_>>();
    for expected in [
        "locales/en/__lgl_path_61646D696E2F70617468.js",
        "locales/en/__lgl_path_434F4E.js",
        "locales/en/__lgl_path_E697A5E69CACE8AA9E.js",
        "locales/en/__lgl_path_5F5F6C676C5F706174685F343334463445.js",
    ] {
        assert!(paths.contains(&expected), "missing {expected}: {paths:#?}");
    }
    assert!(paths
        .iter()
        .all(|path| !path.contains("admin/path") && !path.contains("日本語")));

    let barrel = files
        .iter()
        .find(|file| file.path == "locales/en.js")
        .expect("locale barrel");
    assert!(barrel
        .contents
        .contains("from \"./en/__lgl_path_61646D696E2F70617468.js\";"));
    assert!(barrel
        .contents
        .contains("from \"./en/__lgl_path_434F4E.js\";"));

    let declarations = files
        .iter()
        .find(|file| file.path == "locales/en.d.ts")
        .expect("locale declaration barrel");
    assert!(declarations
        .contents
        .contains("from \"./en/__lgl_path_61646D696E2F70617468.js\";"));
}

#[test]
fn project_validation_rejects_case_insensitive_namespace_file_collisions() {
    use linguini_ir::{IrMessage, IrModuleBuilder, IrText, IrTextBlockMode, IrTextPart};
    use linguini_syntax::Span;

    let fixture_messages = ["Shop.title", "shop.subtitle"];
    let schema = fixture_messages
        .into_iter()
        .fold(IrModuleBuilder::new(), |builder, name| {
            builder.push_message(IrMessage {
                name: name.to_owned(),
                docs: Vec::new(),
                parameters: Vec::new(),
                body: None,
            })
        })
        .build()
        .expect("fixture schema is unique by construction");
    let locale = fixture_messages
        .into_iter()
        .fold(IrModuleBuilder::new(), |builder, name| {
            builder.push_message(IrMessage {
                name: name.to_owned(),
                docs: Vec::new(),
                parameters: Vec::new(),
                body: Some(IrText {
                    parts: vec![IrTextPart::Text("ok".to_owned())],
                    mode: IrTextBlockMode::Inline,
                    span: Span::new(0, 2),
                }),
            })
        })
        .build()
        .expect("fixture locale is unique by construction");
    let schema = linguini_ir::SchemaIr::try_from_module(schema)
        .expect("fixture contains only schema declarations");
    let locale = linguini_ir::LocaleIr::try_from_module(locale)
        .expect("fixture contains only locale declarations");

    let error = generate_project_files(
        &schema,
        &[EcmaLocaleModule {
            locale: "en".to_owned(),
            module: locale,
        }],
        &project_options("en"),
    )
    .expect_err("case-insensitive namespace collision must be rejected");

    assert_eq!(
        error,
        EcmaCodegenError::OutputPathCollision {
            path: "locales/en/shop.js".to_owned(),
            conflicts_with: "locales/en/Shop.js (namespace `Shop`)".to_owned(),
        }
    );
}

#[test]
fn project_validation_requires_an_explicit_base_locale() {
    let error = ValidatedEcmaProject::try_new(
        &Default::default(),
        &[EcmaLocaleModule {
            locale: "en".to_owned(),
            module: Default::default(),
        }],
        &EcmaProjectOptions::default(),
    )
    .expect_err("a missing base locale must not fall back to the first locale");

    assert_eq!(error, EcmaCodegenError::MissingBaseLocale);
}

#[test]
fn project_validation_rejects_an_unknown_base_locale() {
    let error = ValidatedEcmaProject::try_new(
        &Default::default(),
        &[EcmaLocaleModule {
            locale: "en".to_owned(),
            module: Default::default(),
        }],
        &project_options("fr"),
    )
    .expect_err("an unknown base locale must not fall back to the first locale");

    assert_eq!(
        error,
        EcmaCodegenError::UnknownBaseLocale {
            base_locale: "fr".to_owned(),
        }
    );
}

#[test]
fn project_validation_rejects_unknown_included_messages() {
    let schema = lower_schema(&parse_schema("known\naccount { title }\n").expect("schema"));
    let options = EcmaProjectOptions {
        tree_shaking: true,
        included_messages: vec!["missing".to_owned()],
        ..project_options("en")
    };
    let error = ValidatedEcmaProject::try_new(
        &schema,
        &[EcmaLocaleModule {
            locale: "en".to_owned(),
            module: Default::default(),
        }],
        &options,
    )
    .expect_err("unknown tree-shaking roots must be rejected");

    assert_eq!(
        error,
        EcmaCodegenError::UnknownIncludedMessage {
            message: "missing".to_owned(),
        }
    );
}

#[test]
fn project_validation_rejects_locales_without_cldr_text_direction() {
    let error = ValidatedEcmaProject::try_new(
        &Default::default(),
        &[EcmaLocaleModule {
            locale: "zz-ZZ".to_owned(),
            module: Default::default(),
        }],
        &project_options("zz-ZZ"),
    )
    .expect_err("an unknown text direction must not be coerced to LTR");

    assert_eq!(
        error,
        EcmaCodegenError::MissingTextDirection {
            locale: "zz-ZZ".to_owned(),
        }
    );
}

#[test]
fn project_validation_rejects_formatter_alias_cycles() {
    let schema = lower_schema(
        &parse_schema("type First = Second\ntype Second = First\nlabel(value: First)\n")
            .expect("schema"),
    );
    let locale = lower_locale(&parse_locale("label = {value}\n").expect("locale implementation"));

    let error = ValidatedEcmaProject::try_new(
        &schema,
        &[EcmaLocaleModule {
            locale: "en".to_owned(),
            module: locale,
        }],
        &project_options("en"),
    )
    .expect_err("cyclic aliases must be rejected before codegen");

    let EcmaCodegenError::InvalidIr { errors, .. } = error else {
        panic!("expected invalid IR error");
    };
    assert!(errors.iter().any(|error| error.code == "IR008"));
}

#[test]
fn project_validation_rejects_unresolved_locale_messages() {
    let schema = lower_schema(&parse_schema("known\n").expect("schema"));
    let locale = lower_locale(&parse_locale("unknown = Unknown\n").expect("locale"));

    let error = ValidatedEcmaProject::try_new(
        &schema,
        &[EcmaLocaleModule {
            locale: "en".to_owned(),
            module: locale,
        }],
        &project_options("en"),
    )
    .expect_err("unresolved locale message must be rejected");

    let EcmaCodegenError::InvalidIr { scope, errors } = error else {
        panic!("expected invalid IR error");
    };
    assert_eq!(scope, "locale `en`");
    assert!(errors.iter().any(|error| error.code == "IR010"));
}

#[test]
fn project_validation_rejects_missing_base_locale_messages() {
    let schema = lower_schema(&parse_schema("known\n").expect("schema"));

    let error = ValidatedEcmaProject::try_new(
        &schema,
        &[EcmaLocaleModule {
            locale: "en".to_owned(),
            module: Default::default(),
        }],
        &project_options("en"),
    )
    .expect_err("every visible schema message needs a base-locale implementation");

    assert_eq!(
        error,
        EcmaCodegenError::MissingMessageImplementation {
            locale: "en".to_owned(),
            message: "known".to_owned(),
        }
    );
}

#[test]
fn project_validation_accepts_sparse_regional_locale_with_base_fallback() {
    let schema = lower_schema(&parse_schema("greeting\n").expect("schema"));
    let base = lower_locale(&parse_locale("greeting = Hello\n").expect("base locale"));

    ValidatedEcmaProject::try_new(
        &schema,
        &[
            EcmaLocaleModule {
                locale: "en".to_owned(),
                module: base,
            },
            EcmaLocaleModule {
                locale: "en-US".to_owned(),
                module: Default::default(),
            },
        ],
        &project_options("en"),
    )
    .expect("the regional locale inherits the base implementation");
}

#[test]
fn project_validation_checks_only_visible_tree_shaken_messages() {
    let schema = lower_schema(&parse_schema("keep\ndrop\n").expect("schema"));
    let keep = lower_locale(&parse_locale("keep = Keep\n").expect("locale"));

    let visible = EcmaProjectOptions {
        tree_shaking: true,
        included_messages: vec!["keep".to_owned()],
        ..project_options("en")
    };
    ValidatedEcmaProject::try_new(
        &schema,
        &[EcmaLocaleModule {
            locale: "en".to_owned(),
            module: keep.clone(),
        }],
        &visible,
    )
    .expect("tree-shaken messages outside the visible schema are not required");

    let missing = EcmaProjectOptions {
        included_messages: vec!["drop".to_owned()],
        ..visible
    };
    let error = ValidatedEcmaProject::try_new(
        &schema,
        &[EcmaLocaleModule {
            locale: "en".to_owned(),
            module: keep,
        }],
        &missing,
    )
    .expect_err("a visible tree-shaken message still needs an implementation");
    assert_eq!(
        error,
        EcmaCodegenError::MissingMessageImplementation {
            locale: "en".to_owned(),
            message: "drop".to_owned(),
        }
    );
}

#[test]
fn project_validation_checks_fallback_composed_modules() {
    let schema = lower_schema(&parse_schema("greeting\n").expect("schema"));
    let base = lower_locale(
        &parse_locale(
            r#"
let name = Base
fn Wrap(value: String) {
  _ => {value}
}
greeting = {Wrap(name)}
"#,
        )
        .expect("base locale"),
    );
    let regional = lower_locale(
        &parse_locale(
            r#"
fn Wrap(value: Number) {
  _ => {value}
}
"#,
        )
        .expect("regional locale"),
    );
    linguini_ir::validate_ir(&schema, &base).expect("base locale is independently valid");
    linguini_ir::validate_ir(&schema, &regional).expect("regional locale is independently valid");

    let error = ValidatedEcmaProject::try_new(
        &schema,
        &[
            EcmaLocaleModule {
                locale: "en".to_owned(),
                module: base,
            },
            EcmaLocaleModule {
                locale: "en-US".to_owned(),
                module: regional,
            },
        ],
        &EcmaProjectOptions {
            base_locale: Some("en".to_owned()),
            ..EcmaProjectOptions::default()
        },
    )
    .expect_err("invalid fallback composition must be rejected");

    let EcmaCodegenError::InvalidIr { scope, errors } = error else {
        panic!("expected invalid IR error");
    };
    assert_eq!(scope, "locale `en-US`");
    assert!(errors.iter().any(|error| error.code == "IR027"));
}

#[test]
fn project_fallback_chain_uses_cldr_parent_locales() {
    use crate::module::locale_fallback_chain;

    let locales = ["en", "en-001", "en-AU"]
        .map(|locale| EcmaLocaleModule {
            locale: locale.to_owned(),
            module: Default::default(),
        })
        .to_vec();

    assert_eq!(
        locale_fallback_chain(&locales, "en-AU", Some("en")),
        ["en-AU", "en-001", "en"]
    );
}

#[test]
fn project_fallback_chain_uses_likely_scripts_and_aliases() {
    use crate::module::locale_fallback_chain;

    let locales = ["en", "zh-Hant", "zh-TW", "he-IL", "iw-IL", "he"]
        .map(|locale| EcmaLocaleModule {
            locale: locale.to_owned(),
            module: Default::default(),
        })
        .to_vec();

    assert_eq!(
        locale_fallback_chain(&locales, "zh-TW", Some("en")),
        ["zh-TW", "zh-Hant", "en"]
    );
    assert_eq!(
        locale_fallback_chain(&locales, "iw-IL", Some("en")),
        ["iw-IL", "he", "en"]
    );
}

#[test]
fn project_runtime_embeds_complete_cldr_resolution() {
    let locales = ["en", "en-001", "zh-Hant"]
        .map(|locale| EcmaLocaleModule {
            locale: locale.to_owned(),
            module: Default::default(),
        })
        .to_vec();
    let files = generate_project_files(
        &Default::default(),
        &locales,
        &EcmaProjectOptions {
            base_locale: Some("en".to_owned()),
            ..EcmaProjectOptions::default()
        },
    )
    .expect("project codegen");
    let locale = files
        .iter()
        .find(|file| file.path == "locale.js")
        .expect("runtime locale");

    assert!(locale.contents.contains(r#""en-au": "en-001""#));
    assert!(locale.contents.contains(r#""zh-tw": "zh-Hant""#));
    assert!(locale.contents.contains(r#""en": "en""#));
    assert!(!locale.contents.contains("localeFallbackTags"));
    assert!(!locale.contents.contains("isLanguageScriptTag"));
    assert!(!locale.contents.contains("localeResolutionOverrides"));
    assert!(locale
        .contents
        .contains("return localeResolution[locale.toLowerCase()];"));

    for candidate in linguini_cldr::locale_resolution_candidates() {
        let Some(resolved) = crate::module::locale_fallback_chain(&locales, candidate, None)
            .into_iter()
            .next()
        else {
            continue;
        };
        let entry = format!(r#""{}": "{}""#, candidate.to_ascii_lowercase(), resolved);
        assert!(
            locale.contents.contains(&entry),
            "missing generated CLDR resolution entry {entry}"
        );
    }
}

#[test]
fn project_codegen_emits_schema_namespace_objects() {
    use linguini_ir::{IrMessage, IrModuleBuilder, IrText, IrTextBlockMode, IrTextPart};
    use linguini_syntax::Span;

    fn schema_message(name: &str) -> IrMessage {
        IrMessage {
            name: name.to_owned(),
            docs: Vec::new(),
            parameters: Vec::new(),
            body: None,
        }
    }

    fn locale_message(name: &str, segments: &[&str]) -> IrMessage {
        IrMessage {
            name: name.to_owned(),
            docs: Vec::new(),
            parameters: Vec::new(),
            body: Some(IrText {
                parts: segments
                    .iter()
                    .map(|text| IrTextPart::Text((*text).to_owned()))
                    .collect(),
                mode: IrTextBlockMode::Inline,
                span: Span::new(0, segments.iter().map(|text| text.len()).sum()),
            }),
        }
    }

    let schema = IrModuleBuilder::new()
        .push_message(schema_message("checkout.order_ready"))
        .push_message(schema_message("checkout.cart_summary"))
        .build()
        .expect("fixture schema is unique by construction");
    let locale = IrModuleBuilder::new()
        .push_message(locale_message("checkout.order_ready", &["Re", "", "ady"]))
        .push_message(locale_message("checkout.cart_summary", &["Cart"]))
        .build()
        .expect("fixture locale is unique by construction");
    let schema = linguini_ir::SchemaIr::try_from_module(schema)
        .expect("fixture contains only schema declarations");
    let locale = linguini_ir::LocaleIr::try_from_module(locale)
        .expect("fixture contains only locale declarations");

    let files = generate_project_files(
        &schema,
        &[EcmaLocaleModule {
            locale: "en".to_owned(),
            module: locale,
        }],
        &project_options("en"),
    )
    .expect("project codegen");

    let locale_module = files
        .iter()
        .find(|file| file.path == "locales/en.js")
        .expect("locale module");
    assert!(locale_module
        .contents
        .contains("import { checkout } from \"./en/checkout.js\";"));
    assert!(locale_module.contents.contains("  checkout,"));

    let checkout_module = files
        .iter()
        .find(|file| file.path == "locales/en/checkout.js")
        .expect("checkout locale module");
    assert!(checkout_module.contents.contains("order_ready: \"Ready\""));
    assert!(checkout_module.contents.contains("cart_summary: \"Cart\""));

    let declaration = files
        .iter()
        .find(|file| file.path == "locales/en.d.ts")
        .expect("locale declaration");
    assert!(declaration.contents.contains("export { checkout };"));
}

#[test]
fn project_codegen_uses_cldr_text_direction_metadata() {
    use crate::{EcmaLocaleModule, EcmaProjectOptions};

    let files = generate_project_files(
        &Default::default(),
        &[
            EcmaLocaleModule {
                locale: "en".to_owned(),
                module: Default::default(),
            },
            EcmaLocaleModule {
                locale: "ar".to_owned(),
                module: Default::default(),
            },
        ],
        &EcmaProjectOptions {
            base_locale: Some("en".to_owned()),
            ..EcmaProjectOptions::default()
        },
    )
    .expect("project codegen");

    let locale = files
        .iter()
        .find(|file| file.path == "locale.js")
        .expect("locale module");
    assert!(locale.contents.contains(r#"en: "ltr""#));
    assert!(locale.contents.contains(r#"ar: "rtl""#));
}

#[test]
fn formatter_results_skip_redundant_coercion_and_preserve_input_evaluation() {
    let schema = lower_schema(
        &parse_schema(concat!(
            "type Money = Decimal @currency(code = \"USD\")\n",
            "type Day = Date @date(style = \"short\")\n",
            "numeric(value: Number)\nmoney(value: Money)\nday(value: Day)\n",
            "mixed(label: String, value: Number)\nplain(value: String)\n",
        ))
        .expect("formatter schema"),
    );
    let locale = lower_locale(
        &parse_locale(concat!(
            "numeric = {value}\nmoney = {value}\nday = {value}\n",
            "mixed = {label} / {value}\nplain = {value}\n",
        ))
        .expect("formatter locale"),
    );
    let files = generate_project_files(
        &schema,
        &[EcmaLocaleModule {
            locale: "en".to_owned(),
            module: locale,
        }],
        &project_options("en"),
    )
    .expect("codegen");
    let code = &files
        .iter()
        .find(|file| file.path == "locales/en.js")
        .expect("locale")
        .contents;
    assert!(code.contains("return formatNumber(value);"));
    assert!(code.contains("return formatCurrency_code_USD(value);"));
    assert!(code.contains("return formatDate_style_short(value);"));
    assert!(code.contains("return String(value);"));
    assert!(!code.contains("String(format"));
    assert_eq!(
        execute_project(
            &files,
            r#"
import assert from 'node:assert/strict';
const {default: l} = await import('./locales/en.js');
const events = [];
const number = { [Symbol.toPrimitive](hint) { events.push(`number:${hint}`); return '1234.5'; } };
const raw = { [Symbol.toPrimitive](hint) { events.push(`raw:${hint}`); return 'raw'; } };
assert.equal(l.numeric(number), '1,234.5');
assert.deepEqual(events.splice(0), ['number:string']);
assert.equal(l.numeric({value: number}), '1,234.5');
assert.deepEqual(events.splice(0), ['number:string']);
assert.equal(l.money(number), '$1,234.50');
assert.deepEqual(events.splice(0), ['number:string']);
assert.equal(l.mixed(raw, number), 'raw / 1,234.5');
assert.deepEqual(events.splice(0), ['raw:string', 'number:string']);
assert.equal(l.plain(raw), 'raw');
assert.deepEqual(events.splice(0), ['raw:string']);
const date = new Date('2024-01-02T12:34:56Z');
date.getTime = () => { events.push('getTime'); return Date.prototype.getTime.call(date); };
assert.equal(l.day(date), '1/2/24');
assert.deepEqual(events.splice(0), ['getTime']);
for (const value of [NaN, Infinity, -Infinity, -0, 12345678901234567890n, '1.2300']) {
  assert.equal(typeof l.numeric(value), 'string');
  assert.equal(typeof l.money(value), 'string');
}

assert.throws(() => l.numeric('invalid'), {name: 'RangeError', message: 'Linguini: invalid numeric value'});
assert.throws(() => l.day('invalid'), {name: 'RangeError', message: 'Linguini: invalid date value'});
const failure = new Error('input coercion failed');
const throwing = { [Symbol.toPrimitive]() { events.push('throw'); throw failure; } };
assert.throws(() => l.mixed(raw, throwing), error => error === failure);
assert.deepEqual(events, ['raw:string', 'throw']);
console.log('formatter-coercion-ok');
"#
        ),
        "formatter-coercion-ok"
    );
}

#[test]
fn generated_call_results_omit_coercion_without_changing_raw_inputs_or_eager_inline_captures() {
    let schema = lower_schema(
        &parse_schema(concat!(
            "enum Item { apple }\n",
            "called(value: String, item: Item, count: Number)\n",
            "inline(value: String, key: String)\nplain(value: String)\n",
        ))
        .unwrap(),
    );
    let locale = lower_locale(
        &parse_locale(concat!(
            "fn Ready() { _ => ready }\nfn Echo(value: String) { _ => {value} }\n",
            "impl Item { apple { form nom(Plural) {\n one => apple\n _ => apples\n} } }\n",
            "called = {Ready()}:{Echo(value)}:{item.nom(count)}:{Plural(count)}\n",
            "inline = {fn(key, copy: Echo(value)) {\n a => {copy}\n _ => {Ready()}\n}}\n",
            "plain = {value}\n",
        ))
        .unwrap(),
    );
    let files = generate_project_files(
        &schema,
        &[EcmaLocaleModule {
            locale: "en".to_owned(),
            module: locale,
        }],
        &project_options("en"),
    )
    .unwrap();
    let module = &files
        .iter()
        .find(|file| file.path == "locales/en.js")
        .unwrap()
        .contents;
    for redundant in [
        "String(Ready(",
        "String(Echo(",
        "String(__lgl_form_Item[",
        "String(pluralEn(",
        "String(inline_inline(",
    ] {
        assert!(!module.contains(redundant), "{redundant}: {module}");
    }
    assert!(module.contains("return String(value);"));
    assert_eq!(
        execute_project(
            &files,
            r#"
import assert from 'node:assert/strict';
const {default:l} = await import('./locales/en.js');
const trace = [];
const raw = {[Symbol.toPrimitive](hint){trace.push(hint);return 'Ada'}};
const original = String;
globalThis.String = new Proxy(original, {apply(target, receiver, args){
  if (['ready','Ada','apples','other'].includes(args[0])) throw Error('redundant string-result coercion');
  return Reflect.apply(target, receiver, args);
}});
try {
  assert.equal(l.called(raw,'apple',2), 'ready:Ada:apples:other');
  assert.deepEqual(trace.splice(0), ['string']);
  assert.equal(l.called({value:raw,item:'apple',count:2}), 'ready:Ada:apples:other');
  assert.deepEqual(trace.splice(0), ['string']);
  assert.equal(l.inline(raw,'unknown'), 'ready');
  assert.deepEqual(trace.splice(0), ['string']);
  assert.equal(l.plain(raw), 'Ada');
  assert.deepEqual(trace.splice(0), ['string']);
  const failure = new Error('input failure');
  const throwing = {[Symbol.toPrimitive](){throw failure}};
  assert.throws(()=>l.inline(throwing,'unknown'), error=>error===failure);
} finally {globalThis.String = original;}
console.log('ok');
"#
        ),
        "ok"
    );
}

#[test]
fn empty_namespace_reservations_create_no_runtime_values_or_transit_modules() {
    let schema = lower_schema(
        &parse_schema("used { title }\nempty { nested {} }\nroot_empty {}\n").unwrap(),
    );
    let locales = [EcmaLocaleModule {
        locale: "en".into(),
        module: lower_locale(&parse_locale("used { title = Ready }\n").unwrap()),
    }];
    for declaration in [false, true] {
        for tree_shaking in [false, true] {
            let options = EcmaProjectOptions {
                declaration,
                tree_shaking,
                included_messages: if tree_shaking {
                    vec!["used".into(), "empty".into(), "root_empty".into()]
                } else {
                    Vec::new()
                },
                ..project_options("en")
            };
            let files = generate_project_files(&schema, &locales, &options).unwrap();
            for file in &files {
                assert!(
                    !["locales/en/empty.js", "locales/en/root_empty.js"]
                        .contains(&file.path.as_str()),
                    "empty schema objects do not need separate namespace modules"
                );
            }
            if declaration {
                for file in files.iter().filter(|file| file.path.ends_with(".d.ts")) {
                    assert!(!file.contents.contains("root_empty"), "{}", file.path);
                    assert!(!file.contents.contains("nested:"), "{}", file.path);
                }
            }
            assert_eq!(
                execute_project(
                    &files,
                    r#"
import assert from 'node:assert/strict';
const en=await import('./locales/en.js');
assert.equal(en.used.title,'Ready');
assert.equal(Object.hasOwn(en,'empty'),false);
assert.equal(Object.hasOwn(en,'root_empty'),false);
const {createLinguini}=await import('./index.js');
const messages=createLinguini('en');
assert.equal(Object.hasOwn(messages,'empty'),false);
assert.equal(Object.hasOwn(messages,'root_empty'),false);
console.log('ok');
"#
                ),
                "ok",
                "declaration={declaration}, tree_shaking={tree_shaking}"
            );
        }
    }
}

mod locale_aliases;
mod nested_formatters;

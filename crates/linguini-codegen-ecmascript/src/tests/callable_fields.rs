use super::*;
use crate::test_runtime::root_project_files;

#[test]
fn each_intrinsic_callable_field_selects_definitions_without_changing_ordinary_fields() {
    for field in [
        "name",
        "length",
        "caller",
        "arguments",
        "__proto__",
        "label",
    ] {
        let source = format!("impl Item {{ entry {{\n _ => Many\n{field} = Value\n}} }}\nroot = {{item(count)}}|{{item.{field}}}\n");
        let (files, _) = root_project_files(
            "en",
            include_str!("../../../../tests/fixtures/codegen/callable-fields/schema.lgs"),
            &source,
        );
        let code = &files
            .iter()
            .find(|file| file.path == "standalone.js")
            .unwrap()
            .contents;
        assert_eq!(
            code.contains("Object.defineProperties"),
            field != "label",
            "{field}"
        );
        assert_eq!(
            execute_project(
                &files,
                r#"
import assert from 'node:assert/strict';
const {message}=await import('./standalone.js');
assert.equal(message('entry',2),'Many|Value');
console.log('ok');
"#
            ),
            "ok",
            "{field}"
        );
    }
}

#[test]
fn callable_form_fields_can_use_intrinsic_function_property_names() {
    let (files, physical) = root_project_files(
        "en",
        include_str!("../../../../tests/fixtures/codegen/callable-fields/schema.lgs"),
        include_str!("../../../../tests/fixtures/codegen/callable-fields/en.lgl"),
    );
    let directory = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/fixtures/golden/snapshots/js-callable-fields");
    if std::env::var_os("LINGUINI_UPDATE_SNAPSHOTS").is_some() {
        fs::create_dir_all(&directory).unwrap();
    }
    for path in ["shared.js", "shared.d.ts", "standalone.js"] {
        let contents = &files
            .iter()
            .find(|file| file.path == path)
            .unwrap()
            .contents;
        if std::env::var_os("LINGUINI_UPDATE_SNAPSHOTS").is_some() {
            fs::write(directory.join(path), contents).unwrap();
        }
        assert_eq!(&fs::read_to_string(directory.join(path)).unwrap(), contents);
    }
    let script = format!(
        r#"
import assert from 'node:assert/strict';
const original=globalThis.String;
const conversions=[];
globalThis.String=value=>{{conversions.push(value);return original(value);}};
let ordinary,physical,standalone;
try {{
 ordinary=(await import('./locales/en.js')).root;
 assert.deepEqual(conversions.splice(0),['Name']);
 physical=(await import({physical:?})).message;
 assert.deepEqual(conversions.splice(0),['Name']);
 standalone=(await import('./standalone.js')).message;
 assert.deepEqual(conversions.splice(0),['Name']);
}} finally {{globalThis.String=original;}}
for(const root of [ordinary,physical,standalone]){{
 assert.equal(root('entry',1),'One|Name|Length|Caller|Arguments|Proto|Label');
 assert.equal(root({{item:'entry',count:2}}),'Many|Name|Length|Caller|Arguments|Proto|Label');
}}
const globals=await import('./locales/en/_globals.js');
const row=Object.values(globals).find(value=>typeof value==='object'&&typeof value?.entry==='function').entry;
assert.equal(Object.getPrototypeOf(row),Function.prototype);
for(const key of ['name','length','caller','arguments','__proto__']){{
 const property=Object.getOwnPropertyDescriptor(row,key);
 assert.equal(property.writable,true);assert.equal(property.enumerable,true);assert.equal(property.configurable,true);
}}
const failure=new Error('initializer');
globalThis.String=()=>{{throw failure;}};
try {{await assert.rejects(import('./standalone.js?failed'),error=>error===failure);}}
finally {{globalThis.String=original;}}
console.log('ok');
"#
    );
    assert_eq!(execute_project(&files, &script), "ok");
}

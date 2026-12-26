use super::*;
use crate::test_runtime::root_project_files;

#[test]
fn direct_message_arguments_preserve_validation_observation_and_function_shape() {
    let schema = "root(value: String, __proto__: String, named_message_args: String, arguments: String, __lgl_named_args: String, unused: String)\n";
    let locale = "root = {value}|{__proto__}|{named_message_args}|{arguments}|{__lgl_named_args}\n";
    let (files, physical) = root_project_files("en", schema, locale);
    let standalone = &files
        .iter()
        .find(|file| file.path == "standalone.js")
        .unwrap()
        .contents;
    assert!(standalone.contains("function message()"));
    assert!(!standalone.contains("...__lgl_args"));
    assert!(standalone.contains("namedMessageArgs(arguments.length, arguments[0],"));
    assert_eq!(
        execute_project(
            &files,
            &format!(
                r#"
import assert from 'node:assert/strict';
import {{normalizeMessageArgs,namedMessageArgs}} from './shared.js';
const ordinary=(await import('./locales/en.js')).root;
const physical=(await import({physical:?})).message;
const standalone=(await import('./standalone.js')).message;
const keys=['value','__proto__','named_message_args','arguments','__lgl_named_args','unused'];
const reference=(...values)=>{{const args=normalizeMessageArgs(values,keys);return args.slice(0,5).map(String).join('|');}};
function observed(fn) {{
 const events=[];
 const values=keys.map(key=>({{toString(){{events.push('convert:'+key);return key;}}}}));
 const record=new Proxy(Object.fromEntries(keys.map((key,index)=>[key,values[index]])),{{
  getOwnPropertyDescriptor(target,key){{events.push('own:'+String(key));return Reflect.getOwnPropertyDescriptor(target,key);}},
  ownKeys(target){{events.push('keys');return Reflect.ownKeys(target);}},
  get(target,key){{events.push('get:'+String(key));return Reflect.get(target,key);}}
 }});
 const text=fn(record);
 return {{events,text}};
}}
const expected=observed(reference);
assert.deepEqual(expected.events,[...keys.map(key=>'own:'+key),'keys',...keys.map(key=>'get:'+key),...keys.slice(0,5).map(key=>'convert:'+key)]);
for(const [index,fn] of [ordinary,physical,standalone].entries()) {{
 assert.equal(fn.length,0);assert.equal(fn.name,index?'message':'root');
 assert.ok(Object.hasOwn(fn,'prototype'),'ordinary message declarations retain constructor shape');
 assert.deepEqual(observed(fn),expected);
 const values=keys.map(key=>key);
 assert.equal(fn(...values),expected.text);
 const record=Object.freeze(Object.fromEntries(keys.map((key,index)=>[key,values[index]])));
 assert.equal(fn(record),expected.text);
 assert.equal(namedMessageArgs(1,record,keys),record,'validation returns the original record');
 const nullPrototype=Object.assign(Object.create(null),record);
 assert.equal(fn(nullPrototype),expected.text);
 const extra=Object.defineProperty({{...record,extra:'invalid'}},Symbol('extra'),{{value:'invalid'}});
 const invalid=new Proxy(extra,{{get(){{throw Error('invalid records must not read values');}}}});
 assert.throws(()=>fn(invalid),{{name:'TypeError',message:'Linguini message arguments contain unknown keys: Symbol(extra), extra'}});
 const failure=Error('caller getter');
 const throwing=Object.defineProperty({{...record}},'unused',{{get(){{throw failure;}}}});
 assert.throws(()=>fn(throwing),error=>error===failure,'unused parameters retain their eager named read');
 const ownKeysFailure=Error('caller ownKeys');
 assert.throws(()=>fn(new Proxy(record,{{ownKeys(){{throw ownKeysFailure;}}}})),error=>error===ownKeysFailure);
 const fallback={{toString:()=> 'positional'}};
 assert.equal(fn(fallback),'positional|undefined|undefined|undefined|undefined');
 const namedLooking={{...record,toString:()=> 'positional'}};
 assert.equal(fn(namedLooking,'second'),'positional|second|undefined|undefined|undefined');
 const nativeMap=Array.prototype.map;
 try {{
  Array.prototype.map=function(){{throw Error('named message calls must not construct a mapped result array');}};
  assert.equal(fn(record),expected.text);
 }} finally {{Array.prototype.map=nativeMap;}}
}}
const positional=new Proxy(['first','second'],{{get(target,key){{if(key==='0')throw Error('positional normalization must not read elements');return Reflect.get(target,key);}}}});
assert.equal(normalizeMessageArgs(positional,keys),positional);
console.log('ok');
"#
            )
        ),
        "ok"
    );
}

#[test]
fn argument_keys_are_shared_by_ordered_source_names_within_each_module() {
    let schema = "root(left: String, right: String)\ncopy(left: Number, right: String)\nreverse(right: String, left: String)\naccount {\n first(left: String, right: String)\n second(left: String, right: String)\n}\n";
    let locale = "root = {left}|{right}\ncopy = {left}|{right}\nreverse = {left}|{right}\naccount {\n first = {left}|{right}\n second = {right}|{left}\n}\n";
    let (files, _) = root_project_files("en", schema, locale);
    let module = |path: &str| &files.iter().find(|f| f.path == path).unwrap().contents;
    for path in ["locales/en.js", "locales/en/account.js", "standalone.js"] {
        let code = module(path);
        assert_eq!(code.matches(r#"= ["left", "right"];"#).count(), 1, "{path}");
    }
    assert!(module("locales/en.js").contains(r#"= ["right", "left"];"#));
    assert!(module("locales/en.js").contains("const __lgl_shared_keys_left$right ="));
    assert_eq!(
        execute_project(
            &files,
            r#"
import assert from 'node:assert/strict';
import {root, copy, reverse, account} from './locales/en.js';
const order = [];
const args = {get left(){order.push('left'); return 7;},get right(){order.push('right'); return 'r';}};
for(const fn of [root, copy, reverse, account.first, account.second]){
  order.length = 0;
  assert.equal(fn(args),fn === account.second ? 'r|7' : '7|r');
  assert.deepEqual(order,fn === reverse ? ['right','left'] : ['left','right']);
  assert.throws(()=>fn({...args,extra:1}),/unknown keys: extra/);
}
assert.equal(reverse('r','l'),'l|r');
assert.equal(account.second('l','r'),'r|l');
console.log('ok');
"#
        ),
        "ok"
    );
}

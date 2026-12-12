use super::*;
use crate::test_runtime::root_project_files;

#[test]
fn delivery_shares_decimal_parsing_without_reordering_dispatch_or_form_reads() {
    let (files, physical) = crate::test_runtime::message_project_files(
        "ru",
        "delivery",
        include_str!("../../../../tests/fixtures/golden/schema/shop.lgs"),
        include_str!("../../../../tests/fixtures/golden/locale/ru.lgl"),
    );
    let script = r#"
import assert from 'node:assert/strict';
const ordinary = (await import('./locales/ru.js')).delivery;
const physical = (await import(PHYSICAL)).message;
const standalone = (await import('./standalone.js')).message;
for (const render of [ordinary, physical, standalone]) {
  const exec = RegExp.prototype.exec;
  let parses = 0;
  let result;
  try {
    RegExp.prototype.exec = function (source) {
      if (source === '000021') parses++;
      return exec.call(this, source);
    };
    result = render({fruit:'pear', size:'small', count:'000021'});
  } finally { RegExp.prototype.exec = exec; }
  assert.equal(result,'Доставлена маленькая груша');
  assert.equal(parses,1);
  assert.equal(render('apple','big',22n),'Доставлены больших яблока');
  assert.equal(render('orange','big','1.0'),'Доставлены больших апельсинов');
  const log = [];
  const fruit = {toString() {log.push('fruit'); return 'pear';}};
  const count = {toString() {log.push('count'); return values.shift();}};
  const values = ['1','2','5'];
  assert.equal(render(fruit,'small',count),'Доставлена маленьких груш');
  assert.deepEqual(log,['fruit','count','fruit','count','fruit','count']);
  log.length = 0;
  values.push('1','2');
  assert.equal(render(fruit,'unmatched',count),'Доставлена обычные груши');
  assert.deepEqual(log,['fruit','count','fruit','fruit','count']);
  const failure = new Error('key');
  assert.throws(() => render({toString(){throw failure;}},'big','bad'), e => e === failure);
}
console.log('verified');
"#
    .replace("PHYSICAL", &format!("{physical:?}"));
    assert_eq!(execute_project(&files, &script), "verified");
}

#[test]
fn repeated_plural_calls_keep_evaluation_order_and_per_argument_identity() {
    let (files, physical) = root_project_files(
        "ru",
        "root(left_category: String, left: Number, right: Number)\n",
        concat!(
            "let right_is_primitive = suffix\n",
            "fn Echo(value: Plural) { _ => {value} }\n",
            "root = {left_category}|{Plural(left)}|{Echo(Plural(right))}|",
            "{Plural(left)}|{Plural(right)}|{right_is_primitive}\n",
        ),
    );
    let script = format!(
        r#"
import assert from 'node:assert/strict';
const ordinary = (await import('./locales/ru.js')).root;
const physical = (await import({physical:?})).message;
const standalone = (await import('./standalone.js')).message;
for (const render of [ordinary, physical, standalone]) {{
  assert.equal(render('test', '21', 32n), 'test|one|few|one|few|suffix');
  assert.equal(render({{left_category:'next', left:'1.0', right:'many'}}), 'next|other|many|other|many|suffix');
  const expected = new Error('first coercion');
  assert.throws(() => render({{toString() {{ throw expected; }}}}, 'invalid', 2), e => e === expected);
  const order = [];
  const left = Object.assign(() => {{}}, {{toString() {{ order.push('left'); return '1'; }}}});
  const right = {{toString() {{ order.push('right'); if (order.length === 4) throw expected; return '2'; }}}};
  assert.throws(() => render('test', left, right), e => e === expected);
  assert.deepEqual(order,['left','right','left','right']);
}}
console.log('verified');
"#
    );
    assert_eq!(execute_project(&files, &script), "verified");
}

#[test]
fn standalone_plural_closures_share_demand_and_preserve_full_module_observations() {
    for locale in ["ru", "en", "ja", "da", "lt", "lv", "mk", "sr", "is"] {
        for (body, root, reduced) in [
            ("fn A(Plural) {\n one => One\n _ => Rest\n}\n", "{A(value)}", true),
            ("fn A(Plural) {\n one => One\n _ => Rest\n}\n", "{A(Plural(value))}", true),
            ("", "{fn(Plural(value)) {\n one => One\n _ => Rest\n}}", true),
            ("fn Echo(payload: Plural) { _ => {payload} }\n", "{Echo(Plural(value))}", false),
            ("fn A(Plural) {\n one => One\n _ => Rest\n}\nfn B(Plural) {\n few => Few\n _ => Rest\n}\n", "{A(value)}|{B(value)}", true),
            ("fn A(Plural) {\n one => One\n other => Other\n _ => Default\n}\n", "{A(value)}", false),
            ("fn A(Plural) {\n one => One\n _ => Rest\n}\n", "{A(value)}|{Plural(value)}", false),
        ] {
            let (files, physical) = root_project_files(locale, "root(value: Number)\n", &format!("{body}root = {root}\n"));
            let standalone = &files.iter().find(|file| file.path == "standalone.js").unwrap().contents;
            let classifier = format!("function plural{}(", locale[..1].to_uppercase() + &locale[1..]);
            assert_eq!(standalone.matches(&classifier).count(), 1);
            if ["da","lt","lv","mk","sr","is"].contains(&locale) {assert!(!standalone.contains("BigInt("));}
            if reduced && locale == "ru" { assert!(!standalone.contains("return \"many\"")); }
            let script = format!(r#"
import assert from 'node:assert/strict';
const ordinary=(await import('./locales/{locale}.js')).root;
const physical=(await import({physical:?})).message;
const standalone=(await import('./standalone.js')).message;
const fractional=ordinary('0.01');
const originalBigInt=globalThis.BigInt;
if({bounded}) globalThis.BigInt=()=>{{throw Error('unnecessary fractional constructor');}};
for(const fn of [ordinary,physical,standalone]) assert.equal(fn('0.01'),fractional);
const observe=(fn,value)=>{{try{{return ['value',fn(value)]}}catch(error){{return [error.constructor.name,error.message]}}}};
const inputs=[...Array.from({{length:401}},(_,i)=>i-200),-0,0.5,Number.MIN_VALUE,Number.MAX_VALUE,Number.MAX_SAFE_INTEGER,
 '0.0','1.0','1.00','1.2','2.5','1c6','1.2c6','-100000000000000000000001','1'.repeat(8192),'1'.repeat(8193),
 100000000000000000000001n,NaN,Infinity,undefined,null,true,'bad','one','few','many','other','zero','two'];
for(const value of inputs){{const expected=observe(ordinary,value);assert.deepEqual(observe(physical,value),expected);assert.deepEqual(observe(standalone,value),expected);}}
for(const fn of [ordinary,physical,standalone]){{
 let reads=0;const value={{toString(){{reads++;return '21'}}}};
 assert.equal(fn(value),ordinary('21'));assert.equal(reads,{calls});
 const failure=new Error('coercion');assert.throws(()=>fn({{toString(){{throw failure}}}}),error=>error===failure);
}}
globalThis.BigInt=originalBigInt;
console.log('ok');
"#, calls = if root.contains('|') {2} else {1}, bounded = ["da","lt","lv","mk","sr","is"].contains(&locale));
            assert_eq!(execute_project(&files, &script), "ok", "{locale}/{body}/{root}");
        }
    }
}

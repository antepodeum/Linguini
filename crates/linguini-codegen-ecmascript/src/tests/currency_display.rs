use super::*;
use crate::test_runtime::root_project_artifacts;
use linguini_syntax::{parse_locale_in, parse_schema_in, SourceId};

#[test]
fn currency_displays_share_default_symbol_requests_in_every_module_shape() {
    let schema_source="type Money = Decimal @currency(code = \"USD\", display = \"code\")\nroot(value: Money, amount: Decimal)\n";
    let locale_source="root = {value}|{amount @currency(code = \"USD\")}|{amount @currency(code = \"USD\", display = \"symbol\")}|{amount @currency(code = \"CAD\", display = \"narrowSymbol\")}\n";
    let schema = lower_schema(&parse_schema_in(schema_source, SourceId(1)).unwrap());
    let locales = [EcmaLocaleModule {
        locale: "en".into(),
        module: lower_locale(&parse_locale_in(locale_source, SourceId(2)).unwrap()),
    }];
    let project = ValidatedEcmaProject::try_new(&schema, &locales, &project_options("en")).unwrap();
    let sources = [
        crate::EcmaSource::new(SourceId(1), "schema.lgs", schema_source),
        crate::EcmaSource::new(SourceId(2), "en.lgl", locale_source),
    ];
    let (files, physical) = root_project_artifacts("en", &project, &sources);
    for path in ["locales/en/_runtime.js", "standalone.js"] {
        let source = &files
            .iter()
            .find(|file| file.path == path)
            .unwrap()
            .contents;
        for name in [
            "formatCurrency_code_USD_display_code",
            "parseGeneratedDecimal",
            "roundTo2FractionDigits",
        ] {
            assert_eq!(
                source.matches(&format!("function {name}(")).count(),
                1,
                "{path}/{name}"
            );
        }
        assert_eq!(
            source.matches("function formatCurrency_code_USD(").count()
                + source
                    .matches("function formatCurrency_code_CAD_display_narrowSymbol(")
                    .count(),
            1,
            "{path}: identical plans share one body"
        );
        for absent in [
            "display_symbol",
            "coerceDate",
            "scaleBy",
            "scientificGeneratedDecimal",
        ] {
            assert!(!source.contains(absent), "{path}/{absent}");
        }
    }
    let script = format!(
        r#"
import assert from 'node:assert/strict';
const ordinary=await import('./locales/en.js');
const physical=await import({physical:?});
const standalone=await import('./standalone.js');
const helpers=await import('./locales/en/_runtime.js');
assert.equal(helpers.formatCurrency_code_USD,helpers.formatCurrency_code_CAD_display_narrowSymbol);
assert.notEqual(helpers.formatCurrency_code_USD,helpers.formatCurrency_code_USD_display_code);
Intl.NumberFormat=class{{constructor(){{throw Error('no host formatter');}}}};
for(const root of [ordinary.root,physical.message,standalone.message]) {{
 assert.equal(root('1.005','1.005'),'USD\u00a01.01|$1.01|$1.01|$1.01');
 assert.equal(root({{value:'1.005',amount:'1.005'}}),'USD\u00a01.01|$1.01|$1.01|$1.01');
 assert.equal(root(-0,-0),'-USD\u00a00.00|-$0.00|-$0.00|-$0.00');
 assert.equal(root(2n,2n),'USD\u00a02.00|$2.00|$2.00|$2.00');
 let reads=0;
 assert.equal(root({{toString(){{reads++;return '1.005'}}}},0),'USD\u00a01.01|$0.00|$0.00|$0.00');
 assert.equal(reads,1);
 let amountReads=0;
 const amount={{[Symbol.toPrimitive](hint){{assert.equal(hint,'string');return String(++amountReads)+'.005';}}}};
 assert.equal(root('1.005',amount),'USD\u00a01.01|$1.01|$2.01|$3.01');
 assert.equal(amountReads,3,'sharing an implementation must not merge input conversions');
 assert.throws(()=>root('invalid',0),RangeError);
}}
console.log('ok');
"#
    );
    assert_eq!(execute_project(&files, &script), "ok");
}

#[test]
fn currency_names_keep_only_the_selected_names_and_project_rounded_digits() {
    let schema_source =
        "type Yen = Decimal @currency(code = JPY, display = name)\nroot(amount: Yen)\n";
    let locale_source = "root = {amount}\n";
    let schema = lower_schema(&parse_schema_in(schema_source, SourceId(1)).unwrap());
    let locales = [EcmaLocaleModule {
        locale: "ru".into(),
        module: lower_locale(&parse_locale_in(locale_source, SourceId(2)).unwrap()),
    }];
    let project = ValidatedEcmaProject::try_new(&schema, &locales, &project_options("ru")).unwrap();
    let sources = [
        crate::EcmaSource::new(SourceId(1), "schema.lgs", schema_source),
        crate::EcmaSource::new(SourceId(2), "ru.lgl", locale_source),
    ];
    let (files, physical) = root_project_artifacts("ru", &project, &sources);
    for path in ["locales/ru/_runtime.js", "standalone.js"] {
        let contents = &files
            .iter()
            .find(|file| file.path == path)
            .unwrap()
            .contents;
        assert_eq!(contents.matches("parseGeneratedDecimal(value);").count(), 1);
        assert!(contents.contains("rounded.integer.slice(-2)"));
        assert!(contents.contains("японская иена"));
        assert!(!contents.contains("Intl."));
        assert!(!contents.contains("compactExponent"));
        assert!(!contents.contains("visibleFractionDigits"));
        assert!(!contents.contains("доллар США"));
    }
    let script = format!(
        r#"
import assert from 'node:assert/strict';
const ordinary=await import('./locales/ru.js');
const physical=await import({physical:?});
const standalone=await import('./standalone.js');
Intl.NumberFormat=class{{constructor(){{throw Error('no host formatter');}}}};
for(const render of [ordinary.root, physical.message, standalone.message]) {{
  assert.equal(render('0.5'),'1 японская иена');
  assert.equal(render({{amount:'21.499'}}),'21 японская иена');
  assert.equal(render(22n),'22 японские иены');
  assert.equal(render('-24.5'),'-25 японских иен');
  assert.equal(render(-0),'-0 японских иен');
  let reads=0;
  assert.equal(render({{[Symbol.toPrimitive](hint){{assert.equal(hint,'string');reads++;return '21.1';}}}}),'21 японская иена');
  assert.equal(reads,1);
  assert.throws(()=>render('bad currency amount'),RangeError);
}}
console.log('ok');
"#
    );
    assert_eq!(execute_project(&files, &script), "ok");
}

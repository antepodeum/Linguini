use super::*;
use crate::test_runtime::root_project_artifacts;
use linguini_syntax::{parse_locale_in, parse_schema_in, SourceId};

#[test]
fn numeric_styles_share_canonical_requests_in_every_module_shape() {
    let schema_source = concat!(
        "type Ratio = Decimal @number(style = \"percent\")\n",
        "type Scientific = Number @number(style = \"scientific\")\n",
        "type Engineering = Number @number(style = \"engineering\")\n",
        "type PerMille = Decimal @number(style = \"permille\")\n",
        "type Unused = Date @date(style = \"full\")\n",
        "root(value: Ratio, measure: Scientific, amount: Decimal, engineering: Engineering, permille: PerMille)\n"
    );
    let locale_source =
        "root = {value}|{measure}|{amount @number}|{amount @number(style = \"decimal\")}|{engineering}|{permille}\n";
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
            "formatNumber",
            "formatNumber_style_percent",
            "formatNumber_style_scientific",
            "formatNumber_style_engineering",
            "engineeringWith3IntegerDigits",
            "scientificGeneratedDecimal",
            "parseGeneratedDecimal",
            "scaleAndRoundBy100",
            "scaleAndRoundBy1000",
            "formatNumber_style_permille",
        ] {
            assert_eq!(
                source.matches(&format!("function {name}(")).count(),
                1,
                "{path}/{name}"
            );
        }
        assert!(!source.contains("formatNumber_style_decimal"));
        assert!(!source.contains("coerceDate"));
    }
    let script = format!(
        r#"
import assert from 'node:assert/strict';
const ordinary=await import('./locales/en.js');
const physical=await import({physical:?});
const standalone=await import('./standalone.js');
Intl.NumberFormat=class{{constructor(){{throw Error('no host formatter');}}}};
for(const root of [ordinary.root,physical.message,standalone.message]) {{
 assert.equal(root('0.005','1234','1234.5','12345.678','0.0005'),'1%|1.234E3|1,234.5|1,234.5|12.345678E3|1‰');
 assert.equal(root({{value:'0.005',measure:'1234',amount:'1234.5',engineering:'12345.678',permille:'0.0005'}}),'1%|1.234E3|1,234.5|1,234.5|12.345678E3|1‰');
 assert.equal(root(-0,-0,-0,-0,-0),'-0%|-0E0|-0|-0|-0E0|-0‰');
 let reads=0;
 assert.equal(root({{toString(){{reads++;return '0.005'}}}},0,0,0,0),'1%|0E0|0|0|0E0|0‰');
 assert.equal(reads,1);
 assert.throws(()=>root('invalid',0,0,0,0),RangeError);
}}
console.log('ok');
"#
    );
    assert_eq!(execute_project(&files, &script), "ok");
}

#[test]
fn compact_styles_emit_only_the_selected_locale_forms_in_every_module_shape() {
    let schema_source =
        "type Compact = Decimal @number(style = compactShort)\nroot(value: Compact)\n";
    let locale_source = "root = {value}\n";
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
        assert_eq!(source.matches("function scaleCompactAmount(").count(), 1);
        assert!(source.contains("return (decimal.negative ? \"-\" : \"\") + formatted + \"K\";"));
        for absent in [
            "thousand",
            "compactLong",
            "pluralOperands",
            "Intl.NumberFormat",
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
Intl.NumberFormat=class{{constructor(){{throw Error('no host formatter');}}}};
for(const root of [ordinary.root,physical.message,standalone.message]) {{
 assert.equal(root({{value:'999.5'}}),'1K');
 assert.equal(root(1250n),'1.3K');
 assert.equal(root(-0),'-0');
 let reads=0;
 assert.equal(root({{toString(){{reads++;return '1250'}}}}),'1.3K');
 assert.equal(reads,1);
 assert.throws(()=>root('invalid'),RangeError);
}}
console.log('ok');
"#
    );
    assert_eq!(execute_project(&files, &script), "ok");
}

#[test]
fn compact_styles_share_equal_scale_boundaries_in_every_module_shape() {
    let schema_source = "root(value: Decimal)\n";
    let locale_source =
        "root = {value @number(style = compactShort)}|{value @number(style = compactLong)}|{value @currency(code = USD, style = compactShort)}\n";
    let schema = lower_schema(&parse_schema_in(schema_source, SourceId(1)).unwrap());
    for (locale, divisor_count, expected) in [
        ("en", 1, "1.3K|1.3 thousand|$1.3K"),
        ("de", 2, "1250|1,3 Tausend|1250\u{a0}$"),
    ] {
        let locales = [EcmaLocaleModule {
            locale: locale.into(),
            module: lower_locale(&parse_locale_in(locale_source, SourceId(2)).unwrap()),
        }];
        let project =
            ValidatedEcmaProject::try_new(&schema, &locales, &project_options(locale)).unwrap();
        let sources = [
            crate::EcmaSource::new(SourceId(1), "schema.lgs", schema_source),
            crate::EcmaSource::new(SourceId(2), "locale.lgl", locale_source),
        ];
        let (files, physical) = root_project_artifacts(locale, &project, &sources);
        for path in [
            format!("locales/{locale}/_runtime.js"),
            "standalone.js".into(),
        ] {
            let source = &files
                .iter()
                .find(|file| file.path == path)
                .unwrap()
                .contents;
            for absent in [
                "alphaNextToNumber",
                "¤",
                "currencyFormats",
                "Intl.NumberFormat",
            ] {
                assert!(!source.contains(absent), "{path}/{absent}");
            }
            assert_eq!(
                source
                    .lines()
                    .filter(|line| line.starts_with("function ")
                        && line.ends_with("Divisor(magnitude) {"))
                    .count(),
                divisor_count,
                "{path}",
            );
        }
        let script = format!(
            r#"
import assert from 'node:assert/strict';
const ordinary=await import('./locales/{locale}.js');
const physical=await import({physical:?});
const standalone=await import('./standalone.js');
Intl.NumberFormat=class{{constructor(){{throw Error('no host formatter');}}}};
for(const root of [ordinary.root,physical.message,standalone.message]) {{
 let reads=0;
 assert.equal(root({{toString(){{reads++;return '1250'}}}}),{expected:?});
 assert.equal(reads,3);
}}
console.log('ok');
"#
        );
        assert_eq!(execute_project(&files, &script), "ok");
    }
}

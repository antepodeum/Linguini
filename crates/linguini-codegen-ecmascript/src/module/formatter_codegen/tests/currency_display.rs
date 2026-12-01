use super::*;

fn corpus() -> serde_json::Value {
    serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/codegen/currency-display.json"
    )))
    .unwrap()
}

fn selected_request(case: &serde_json::Value) -> FormatterRequest {
    request(
        IrFormatterKind::Currency,
        &[
            ("code", case["code"].as_str().unwrap()),
            (
                "accounting",
                if case["accounting"].as_bool().unwrap() {
                    "true"
                } else {
                    "false"
                },
            ),
            ("display", "code"),
        ],
    )
}

#[test]
fn numeric_plan_sharing_preserves_locale_affixes_precision_and_call_observations() {
    let requests = [
        request(IrFormatterKind::Currency, &[("code", "USD")]),
        request(
            IrFormatterKind::Currency,
            &[("code", "CAD"), ("display", "narrowSymbol")],
        ),
        request(
            IrFormatterKind::Currency,
            &[
                ("code", "CAD"),
                ("display", "narrowSymbol"),
                ("usage", "cash"),
            ],
        ),
        request(
            IrFormatterKind::Currency,
            &[("code", "USD"), ("display", "code")],
        ),
        request(
            IrFormatterKind::Currency,
            &[("code", "USD"), ("accounting", "true")],
        ),
        request(IrFormatterKind::Number, &[]),
    ];
    let names = requests.iter().map(formatter_binding).collect::<Vec<_>>();
    for (locale, shared, expected, zero) in [
        (
            "en",
            true,
            ["$1.03", "$1.03", "$1.05", "USD\u{a0}1.03", "$1.03", "1.03"],
            "($0.00)",
        ),
        (
            "fr",
            false,
            [
                "1,03\u{a0}$US",
                "1,03\u{a0}$",
                "1,05\u{a0}$",
                "1,03\u{a0}USD",
                "1,03\u{a0}$US",
                "1,03",
            ],
            "(0,00\u{a0}$US)",
        ),
    ] {
        for reverse in [false, true] {
            let mut selected = requests.to_vec();
            if reverse {
                selected.reverse();
            }
            let code = formatter_data_declaration(locale, &selected, false);
            let script = format!(
                r#"{code}
import assert from 'node:assert/strict';
Intl.NumberFormat=class{{constructor(){{throw Error('no host formatter')}}}};
const functions=[{names}];
assert.equal(functions[0]===functions[1],{shared});
for(const index of [2,3,4,5]) assert.notEqual(functions[0],functions[index]);
assert.notEqual(functions[1],functions[2]);
assert.deepEqual(functions.map(format=>format('1.03')),{expected});
assert.equal(functions[4](-0),{zero:?});
let calls=0;
const value={{[Symbol.toPrimitive](hint){{assert.equal(hint,'string');calls++;return '1.03';}}}};
for(const format of functions) format(value);
assert.equal(calls,6);
const error=Error('coercion');
for(const format of functions) {{
 assert.throws(()=>format({{toString(){{throw error}}}}),failure=>failure===error);
 assert.throws(()=>format('invalid'),RangeError);
 for(const value of [NaN,Infinity,-Infinity]) assert.equal(format(value),String(value));
}}
console.log('ok');
"#,
                names = names.join(","),
                expected = serde_json::to_string(&expected).unwrap()
            );
            assert_eq!(execute(&script), "ok", "{locale}/{reverse}");
        }
    }
}

#[test]
fn currency_code_display_matches_the_exact_icu_corpus_without_runtime_policy() {
    let corpus = corpus();
    let cases = corpus["cases"].as_array().unwrap();
    let locales = cases
        .iter()
        .map(|case| case["locale"].as_str().unwrap())
        .collect::<std::collections::BTreeSet<_>>();
    for locale in locales {
        let selected = cases
            .iter()
            .filter(|case| case["locale"] == locale)
            .collect::<Vec<_>>();
        let requests = selected
            .iter()
            .map(|case| selected_request(case))
            .collect::<Vec<_>>();
        let runtime = formatter_data_declaration(locale, &requests, false);
        for absent in [
            "coerceDate",
            "scaleBy",
            "scientificGeneratedDecimal",
            "CurrencySymbol",
            "CurrencyCode",
            "Intl.NumberFormat",
            "¤",
        ] {
            assert!(!runtime.contains(absent), "{locale}: {absent}");
        }
        let mut script=format!("{runtime}\nimport assert from 'node:assert/strict';\nIntl.NumberFormat=class{{constructor(){{throw Error('no host formatter');}}}};\n");
        for case in selected {
            let name = formatter_binding(&selected_request(case));
            script.push_str(&format!(r#"
for(const {{input,expected}} of {samples}) {{
  assert.equal({name}(input),expected,input);
  if(String(Number(input))===input || input==='-0') assert.equal({name}(Number(input)),expected,input);
  if(/^-?\d+$/.test(input) && input!=='-0') assert.equal({name}(BigInt(input)),expected,input);
  let reads=0;
  assert.equal({name}({{[Symbol.toPrimitive](hint){{assert.equal(hint,'string');reads++;return input;}}}}),expected,input);
  assert.equal(reads,1);
}}
const {name}Failure=Error('coercion failed');
assert.throws(()=>{name}({{toString(){{throw {name}Failure;}}}}),error=>error==={name}Failure);
assert.throws(()=>{name}('invalid'),RangeError);
for(const input of [NaN,Infinity,-Infinity]) assert.equal({name}(input),String(input));
"#,samples=case["samples"]));
        }
        script.push_str("console.log('ok');\n");
        assert_eq!(execute(&script), "ok", "{locale}");
    }
}

#[test]
fn currency_display_fixture_shares_precision_and_digit_helpers() {
    let corpus = corpus();
    let mut bindings = DigitBindings::default();
    let mut plans = Vec::new();
    let mut source = crate::templates::render(
        "formatters/types",
        minijinja::context! { needs_number => true },
    );
    for (locale, code, accounting) in [
        ("en", "USD", false),
        ("en", "USD", true),
        ("ar-EG", "USD", false),
        ("fr-CH", "JPY", false),
        ("hi", "KWD", false),
        ("ff-Adlm", "ZZZ", false),
    ] {
        assert!(corpus["cases"]
            .as_array()
            .unwrap()
            .iter()
            .any(|case| case["locale"] == locale
                && case["code"] == code
                && case["accounting"] == accounting));
        let compiled = linguini_codegen::NumberFormatPlan::parse_currency_with_display(
            locale, code, accounting, "code",
        )
        .unwrap();
        let plan = number_plan_context(&compiled, &mut bindings);
        let name = format!(
            "currency_{}_{}_{}",
            locale.replace('-', "_"),
            code,
            if accounting { "accounting" } else { "standard" }
        );
        source.push_str(&crate::templates::render(
            "formatters/number",
            minijinja::context! { name,plan => plan.clone(),exported => true },
        ));
        plans.push(plan);
    }
    source.push_str(&number_helpers(&plans));
    for name in [
        "parseGeneratedDecimal",
        "roundTo0FractionDigits",
        "roundTo2FractionDigits",
        "roundTo3FractionDigits",
    ] {
        assert_eq!(
            source.matches(&format!("function {name}(")).count(),
            1,
            "{name}"
        );
    }
    let snapshot = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/fixtures/golden/snapshots/js-runtime/currency-display.js");
    if std::env::var_os("LINGUINI_UPDATE_SNAPSHOTS").is_some() {
        std::fs::write(&snapshot, &source).unwrap();
    }
    assert_eq!(source, std::fs::read_to_string(snapshot).unwrap());
}

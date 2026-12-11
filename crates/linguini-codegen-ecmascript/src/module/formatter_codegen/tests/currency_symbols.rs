use super::*;

mod cases {
    include!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/codegen/currency-affixes.rs"
    ));
}

#[test]
fn generated_currency_substitution_preserves_literal_marks() {
    let numbers = compiled_number_formatting("en").unwrap();
    let mut bindings = DigitBindings::default();
    let mut plans = Vec::new();
    let mut source = crate::templates::render(
        "formatters/types",
        minijinja::context! { needs_number => true },
    );
    let mut checks = String::from("import assert from 'node:assert/strict';\n");
    for case in cases::CASES {
        let mut pattern = numbers.decimal_pattern;
        pattern.positive.prefix = case.prefix;
        pattern.positive.suffix = case.suffix;
        pattern.positive.min_fraction_digits = 0;
        pattern.positive.max_fraction_digits = 0;
        pattern.positive.primary_group_size = None;
        pattern.positive.secondary_group_size = None;
        pattern.negative = case.negative.map(|(prefix, suffix)| NumberPatternPart {
            prefix,
            suffix,
            ..pattern.positive
        });
        let name = format!("affix_{}", case.name);
        let compiled = linguini_codegen::NumberFormatPlan::new_with_currency_code(
            &pattern,
            Some("$"),
            "usd",
            &numbers,
            None,
        )
        .unwrap();
        let plan = compile_number(compiled, &mut bindings);
        source.push_str(&plan.render(&name, true));
        plans.push(plan);
        for (input, expected) in [("1", case.positive), ("-1", case.negative_text)] {
            checks.push_str(&format!(
                "assert.equal({name}({input:?}), {}, {});\n",
                serde_json::to_string(expected).unwrap(),
                serde_json::to_string(case.pattern).unwrap()
            ));
        }
        checks.push_str(&format!(
            "assert.equal({name}(1), {name}('1'));\nassert.equal({name}(1n), {name}('1'));\n"
        ));
    }
    source.push_str(&number_helpers(&plans));
    assert!(!source.contains("NumberAffix"));
    assert!(!source.contains("CurrencySymbol"));
    assert!(!source.contains("CurrencyCode"));
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/fixtures/golden/snapshots/js-runtime/currency-code.js");
    if std::env::var_os("LINGUINI_UPDATE_SNAPSHOTS").is_some() {
        std::fs::write(&path, &source).unwrap();
    }
    assert_eq!(source, std::fs::read_to_string(path).unwrap());
    source.push_str(&checks);
    source.push_str("console.log('ok');\n");
    assert_eq!(execute(&source), "ok");
}

#[test]
fn currency_separators_are_selected_without_changing_decimal_output() {
    for (locale, number, standard, accounting) in [
        (
            "de-AT",
            "1\u{a0}234,5",
            "$\u{a0}1.234,50",
            "-$\u{a0}1.234,50",
        ),
        (
            "fr-CH",
            "1'234,5",
            "1'234.50\u{a0}$US",
            "(1'234.50\u{a0}$US)",
        ),
        ("en", "1,234.5", "$1,234.50", "($1,234.50)"),
    ] {
        let runtime = formatter_data_declaration(
            locale,
            &[
                request(IrFormatterKind::Number, &[]),
                request(IrFormatterKind::Currency, &[("code", "USD")]),
                request(
                    IrFormatterKind::Currency,
                    &[("code", "USD"), ("accounting", "true")],
                ),
            ],
            false,
        );
        let script = format!(
            r#"{runtime}
import assert from 'node:assert/strict';
Intl.NumberFormat=class {{constructor(){{throw Error('no host formatter');}}}};
for(const value of [1234.5,'1234.5']) {{
  assert.equal(formatNumber(value),{number:?});
  assert.equal(formatCurrency_code_USD(value),{standard:?});
  assert.equal(formatCurrency_accounting_true_code_USD('-1234.5'),{accounting:?});
}}
console.log('ok');
"#
        );
        assert_eq!(execute(&script), "ok", "{locale}");
        assert!(!runtime.contains("currencyDecimal"), "{locale}");
        assert!(!runtime.contains("currencyGroup"), "{locale}");
    }
}

#[test]
fn currency_letter_boundaries_select_the_pinned_alternate_pattern() {
    let cases: serde_json::Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/codegen/currency-boundaries.json"
    )))
    .unwrap();
    for case in cases.as_array().unwrap() {
        let code = case["code"].as_str().unwrap();
        let accounting = if case["accounting"].as_bool().unwrap() {
            "true"
        } else {
            "false"
        };
        let request = request(
            IrFormatterKind::Currency,
            &[("code", code), ("accounting", accounting)],
        );
        let name = formatter_binding(&request);
        let runtime =
            formatter_data_declaration(case["locale"].as_str().unwrap(), &[request], false);
        for forbidden in [
            "alphaNextToNumber",
            "currencySpacing",
            "GeneralCategory",
            "NumberAffix",
        ] {
            assert!(!runtime.contains(forbidden), "{forbidden}: {case}");
        }
        let script = format!(
            r#"{runtime}
import assert from 'node:assert/strict';
Intl.NumberFormat = class {{ constructor() {{ throw Error('host formatter'); }} }};
const value = {input};
assert.equal({name}(value), {positive});
assert.equal({name}(Number(value)), {positive});
assert.equal({name}('-' + value), {negative});
assert.equal({name}(-Number(value)), {negative});
assert.equal({name}(1234567n), {name}('1234567'));
console.log('ok');
"#,
            input = case["input"],
            positive = case["positive"],
            negative = case["negative"]
        );
        assert_eq!(execute(&script), "ok", "{case}");
    }
}

mod name_slots {
    include!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/codegen/currency-name-slots.rs"
    ));
}

#[test]
fn currency_name_slots_emit_only_selected_names_and_padding() {
    let mut bindings = DigitBindings::default();
    let mut plans = Vec::new();
    let mut source = String::new();
    let mut checks = String::from("import assert from 'node:assert/strict';\n");
    for (index, (model, samples)) in name_slots::cases().into_iter().enumerate() {
        let name = format!("named{index}");
        let plan = compile_number(model, &mut bindings);
        source.push_str(&plan.render(&name, false));
        plans.push(plan);
        for &(input, expected) in samples {
            checks.push_str(&format!("assert.equal({name}({input:?}), {expected:?});\n"));
        }
    }
    source.push_str(&number_helpers(&plans));
    for absent in ["¤", "Intl.", "pluralOperands", "CurrencyName"] {
        assert!(!source.contains(absent), "{absent}");
    }
    source.push_str(&checks);
    source.push_str("console.log('ok');\n");
    assert_eq!(execute(&source), "ok");
}

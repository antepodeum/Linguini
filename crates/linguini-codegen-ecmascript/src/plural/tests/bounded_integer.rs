use super::*;

#[test]
fn bounded_plural_comparisons_avoid_bigint_without_narrowing_inputs() {
    let mut script = String::from("import assert from 'node:assert/strict';\n");
    for locale in ["en", "de", "cs", "sk", "hu", "tr"] {
        let rules = built_in_plural_rules(locale).unwrap();
        let generated = generate_plural_function_with_visibility("classify", &rules, false);
        assert!(!generated.contains("BigInt("), "{locale}");
        let samples = (0..=200)
            .map(|value| value.to_string())
            .chain(
                [
                    "1.0",
                    "1.00",
                    "1.01",
                    "0.5",
                    "2.00",
                    "3.5",
                    "1c3",
                    "1.200c3",
                    "9007199254740991",
                    "9007199254740992",
                ]
                .into_iter()
                .map(str::to_owned),
            )
            .map(|value| serde_json::json!([value, rules.category_for(&value).unwrap()]))
            .collect::<Vec<_>>();
        let one = rules.category_for("1").unwrap();
        let fractional = rules.category_for("1.00").unwrap();
        script.push_str(&format!(r#"{{
{generated}
const large=BigInt('9'.repeat(8192));
const invalid=BigInt('9'.repeat(8193));
const original=globalThis.BigInt;
globalThis.BigInt=()=>{{throw Error('unnecessary integer construction: {locale}');}};
try {{
  for(const [value,expected] of {samples}) assert.equal(classify(value),expected,{locale:?});
  for(const value of [large,-large,'9'.repeat(8192),'1c8191',Number.MAX_VALUE]) assert.equal(classify(value),'other');
  assert.equal(classify('0'.repeat(8191)+'1'),{one:?});
  for(const value of [invalid,'9'.repeat(8193),'1c8192','bad','1e2',NaN,Infinity]) assert.throws(()=>classify(value),RangeError);
  let calls=0;assert.equal(classify({{[Symbol.toPrimitive](hint){{assert.equal(hint,'string');calls++;return '1.00';}}}}),{fractional:?});assert.equal(calls,1);
  const error=new Error('coercion');assert.throws(()=>classify({{toString(){{throw error;}}}}),value=>value===error);
}} finally {{globalThis.BigInt=original;}}
}}
"#, samples=serde_json::to_string(&samples).unwrap()));
    }
    execute(&script);
}

#[test]
fn integer_number_selection_preserves_range_edges_and_arbitrary_precision_fallbacks() {
    use linguini_cldr::{parse_plural_rule, PluralCategoryRule, PluralRules};
    let samples = [
        "0",
        "1",
        "1.0",
        "1.01",
        "1.50",
        "2",
        "2.5",
        "3",
        "4",
        "9007199254740990.999",
        "9007199254740991",
        "9007199254740991.000",
        "9007199254740991.001",
        "9007199254740991.50",
        "9007199254740992",
        "9007199254740993",
        "18446744073709551614",
        "18446744073709551615",
    ];
    let mut script = String::from("import assert from 'node:assert/strict';\n");
    for (source, number, huge) in [
        ("i = 1", true, "other"),
        ("i != 1", true, "one"),
        ("i in 1..3", true, "other"),
        ("i not in 1..3", true, "one"),
        ("n within 0..1", true, "other"),
        ("n not within 1..2", true, "one"),
        ("i = 9007199254740991", true, "other"),
        ("n within 0..9007199254740991", true, "other"),
        ("i = 9007199254740991 and f = 50", true, "other"),
        ("i = 9007199254740992", false, "other"),
        ("i = 18446744073709551615", false, "other"),
        ("i % 3 = 1", false, "other"),
    ] {
        let rules = PluralRules {
            locale: source.into(),
            categories: vec![PluralCategoryRule {
                category: "one".into(),
                source: source.into(),
                rule: parse_plural_rule(source).unwrap(),
            }],
        };
        let generated = generate_plural_function_with_visibility("classify", &rules, false);
        assert_eq!(
            generated.contains("const integerValue = Number(integer);"),
            number,
            "{source}"
        );
        assert_eq!(
            generated.contains("const integerValue = BigInt(integer);"),
            !number,
            "{source}"
        );
        let cases = samples
            .iter()
            .flat_map(|value| [(*value).to_owned(), format!("-{value}")])
            .map(|value| serde_json::json!([value, rules.category_for(&value).unwrap()]))
            .collect::<Vec<_>>();
        script.push_str(&format!(r#"{{
{generated}
for(const [value,expected] of {cases}) {{
  assert.equal(classify(value),expected,{source:?});
  if(!value.includes('.')) assert.equal(classify(BigInt(value)),expected,{source:?});
}}
for(const value of ['9'.repeat(8192),BigInt('9'.repeat(8192))]) assert.equal(classify(value),{huge:?});
}}
"#, cases=serde_json::to_string(&cases).unwrap()));
    }
    execute(&script);
}

#[test]
fn bounded_fraction_operands_preserve_visible_digits_compact_shifts_and_large_inputs() {
    let mut script = String::from("import assert from 'node:assert/strict';\n");
    for locale in ["da", "lt"] {
        let rules = built_in_plural_rules(locale).unwrap();
        let generated = generate_plural_function_with_visibility("classify", &rules, false);
        assert_plural_snapshot(
            &format!("plural-{locale}"),
            &generate_plural_function("classify", &rules),
        );
        assert!(!generated.contains("BigInt("), "{locale}");
        let mut samples = Vec::new();
        for integer in [0, 1, 2, 3, 10, 11, 12, 21, 101] {
            for fraction in ["0", "00", "01", "10", "20", "50", "1200", "999"] {
                for suffix in ["", "c2", "c5"] {
                    samples.push(format!("{integer}.{fraction}{suffix}"));
                }
            }
        }
        let cases = samples
            .iter()
            .map(|value| serde_json::json!([value, rules.category_for(value).unwrap()]))
            .collect::<Vec<_>>();
        let fractional = rules.category_for("0.01").unwrap();
        script.push_str(&format!(r#"{{
{generated}
const original=globalThis.BigInt;
globalThis.BigInt=()=>{{throw Error('unnecessary fractional construction: {locale}');}};
try {{
  for(const [value,expected] of {cases}) assert.equal(classify(value),expected,{locale:?});
  for(const value of ['0.'+'9'.repeat(8191),'0.'+'0'.repeat(8190)+'1','0.'+'0'.repeat(8190)+'1c5',Number.MIN_VALUE]) assert.equal(classify(value),{fractional:?});
  assert.equal(classify('0.'+'0'.repeat(8191)),'other');
  for(const value of ['0.'+'1'.repeat(8192),'bad','1e2',NaN,Infinity]) assert.throws(()=>classify(value),RangeError);
  let calls=0;assert.equal(classify({{toString(){{calls++;return '0.01';}}}}),{fractional:?});assert.equal(calls,1);
  const error=new Error('coercion');assert.throws(()=>classify({{toString(){{throw error;}}}}),value=>value===error);
}} finally {{globalThis.BigInt=original;}}
}}
"#, cases=serde_json::to_string(&cases).unwrap()));
    }
    execute(&script);
}

#[test]
fn fraction_number_selection_preserves_moduli_safe_limits_and_nonzero_reuse() {
    use linguini_cldr::{parse_plural_rule, PluralCategoryRule, PluralRules};
    let samples = [
        "0",
        "0.0",
        "0.00",
        "0.01",
        "0.02",
        "0.20",
        "1.02",
        "3.02",
        "0.10",
        "0.1200",
        "0.50",
        "0.9007199254740991",
        "0.90071992547409910",
        "0.9007199254740992",
        "0.9007199254740993",
        "9007199254740992.02",
        "9007199254740993.02",
    ];
    let mut script = String::from("import assert from 'node:assert/strict';\n");
    for (source, fraction, trimmed) in [
        ("f = 0", true, false),
        ("f = 2 and n within 1..3", true, false),
        ("f != 0", true, false),
        ("f within 0..2", true, false),
        ("t = 0", false, true),
        ("t in 1..3", false, true),
        ("t != 0", false, true),
        ("t not within 0..2", false, true),
        ("f = 9007199254740991", true, false),
        ("t = 9007199254740991", false, true),
        ("f = 9007199254740992", false, false),
        ("t = 9007199254740992", false, false),
        ("f = 1 or f % 3 = 1", false, false),
        ("t = 1 or t % 3 = 1", false, false),
        ("f = 2 and t % 3 = 2 and n within 1..3", true, false),
        ("f = 2 and i = 9007199254740992", true, false),
        ("t = 2 and f % 3 = 2 and n within 1..3", false, true),
    ] {
        let rules = PluralRules {
            locale: source.into(),
            categories: vec![PluralCategoryRule {
                category: "one".into(),
                source: source.into(),
                rule: parse_plural_rule(source).unwrap(),
            }],
        };
        let generated = generate_plural_function_with_visibility("classify", &rules, false);
        assert_eq!(
            generated.contains("const fractionValue = Number(fraction);"),
            fraction,
            "{source}"
        );
        if source == "f = 2 and t % 3 = 2 and n within 1..3" {
            assert_plural_snapshot(
                "plural-mixed-fractions",
                &generate_plural_function("classify", &rules),
            );
        }
        assert_eq!(
            generated.contains("const significantFractionValue = Number(trimmedFraction);"),
            trimmed,
            "{source}"
        );
        let cases = samples
            .iter()
            .map(|value| serde_json::json!([value, rules.category_for(value).unwrap()]))
            .collect::<Vec<_>>();
        script.push_str(&format!("{{\n{generated}\nfor(const [value,expected] of {cases}) assert.equal(classify(value),expected,{source:?});\n}}\n", cases=serde_json::to_string(&cases).unwrap()));
    }
    for locale in ["lv", "mk", "sr", "is"] {
        let rules = built_in_plural_rules(locale).unwrap();
        let generated = generate_plural_function_with_visibility("classify", &rules, false);
        assert!(
            !generated.contains("BigInt("),
            "exact decimal suffix: {locale}"
        );
        script.push_str(&format!("{{\n{generated}\nassert.equal(classify('0.'+'0'.repeat(8190)+'1'),'one',{locale:?});\n}}\n"));
    }
    execute(&script);
}

#[test]
fn decimal_fraction_suffixes_preserve_full_fraction_and_count_observations() {
    use linguini_cldr::{parse_plural_rule, PluralCategoryRule, PluralRules};
    let samples = [
        "0",
        "0.0",
        "0.00",
        "0.01",
        "0.0010",
        "0.00100",
        "0.11",
        "0.21",
        "0.100",
        "1",
        "1.0",
        "1.100",
        "1.200",
        "2.00",
        "1.0021",
        "1.2005c3",
        "1.2100c2",
        "0.00021c3",
        "0.00021c0",
        "12345.67890c3",
        "0.9007199254740991",
        "0.9007199254740992",
        "0.9007199254740993",
        "0.1000000000000000001",
        "0.9999999999999999999",
    ];
    let mut script = String::from("import assert from 'node:assert/strict';\n");
    for source in [
        "f % 10 = 1",
        "f % 100 = 21",
        "t % 10 = 1",
        "t % 100 = 21",
        "f % 100 = 0 and n = 1",
        "f % 100 = 0 and n within 1..2",
        "f % 100 = 0 or n = 1",
        "n = 1 or f % 100 = 0",
        "f % 10 = 0 and w = 3",
        "f % 10 = 0 and v = 4",
        "t % 100 = 1 and w = 4",
        "t % 100 = 1 and n within 0..1",
        "f % 10 = 1 and t % 100 = 21",
        "f % 10 = 1 or f = 21",
        "f % 10 = 1 or f % 3 = 1",
        "t % 10 = 1 or t = 21",
        "t % 20 = 1",
        "f % 1000000000000000 = 1",
        "f % 10000000000000000 = 1",
        "t % 10000000000000000000 = 1",
        "f = 0 or f % 100 = 21",
        "f != 0 or f % 100 = 21",
        "f in 0 or f % 100 = 21",
        "f not in 0 or f % 100 = 21",
        "f within 0 or f % 100 = 21",
        "f not within 0 or f % 100 = 21",
        "t = 0 or t % 100 = 21",
        "t != 0 or t % 100 = 21",
        "t in 0 or t % 100 = 21",
        "t not in 0 or t % 100 = 21",
        "t within 0 or t % 100 = 21",
        "t not within 0 or t % 100 = 21",
        "f = 0 and f % 100 = 0 and n = 1",
        "t = 0 and t % 100 = 0 and n within 1..2",
    ] {
        let rules = PluralRules {
            locale: source.into(),
            categories: vec![PluralCategoryRule {
                category: "one".into(),
                source: source.into(),
                rule: parse_plural_rule(source).unwrap(),
            }],
        };
        let generated = generate_plural_function_with_visibility("classify", &rules, false);
        let cases = samples
            .iter()
            .flat_map(|value| [(*value).to_owned(), format!("-{value}")])
            .map(|value| serde_json::json!([value, rules.category_for(&value).unwrap()]))
            .collect::<Vec<_>>();
        script.push_str(&format!("{{\n{generated}\nfor(const [value,expected] of {cases}) assert.equal(classify(value),expected,{source:?});\n}}\n",cases=serde_json::to_string(&cases).unwrap()));
        if let Some(digits) = match source {
            "f % 1000000000000000 = 1" => Some(15),
            "f % 10000000000000000 = 1" => Some(16),
            "t % 10000000000000000000 = 1" => Some(19),
            _ => None,
        } {
            if digits == 19 {
                assert_plural_snapshot(
                    "plural-fraction-wide",
                    &generate_plural_function("classify", &rules),
                );
            }
            script.push_str(&format!(r#"{{
{generated}
const original=globalThis.BigInt;
let calls=0;
globalThis.BigInt=value=>{{calls++;assert.ok(value.length<={digits});return original(value);}};
try {{assert.equal(classify('0.'+'9'.repeat(8191-{digits})+'0'.repeat({digits}-1)+'1'),'one');assert.equal(calls,{calls});}}
finally {{globalThis.BigInt=original;}}
}}
"#,calls=usize::from(digits>15)));
        }
    }
    for locale in ["lv", "mk", "sr", "is"] {
        let rules = built_in_plural_rules(locale).unwrap();
        let generated = generate_plural_function_with_visibility("classify", &rules, false);
        assert!(!generated.contains("BigInt("), "{locale}");
        if locale != "is" {
            assert!(
                !generated.contains("const fraction ="),
                "no expanded fraction: {locale}"
            );
        }
        assert_plural_snapshot(
            &format!("plural-{locale}"),
            &generate_plural_function("classify", &rules),
        );
        let cases = samples
            .iter()
            .map(|value| serde_json::json!([value, rules.category_for(value).unwrap()]))
            .collect::<Vec<_>>();
        script.push_str(&format!(r#"{{
{generated}
const original=globalThis.BigInt;
globalThis.BigInt=()=>{{throw Error('unnecessary fraction constructor');}};
try {{
 for(const [value,expected] of {cases}) assert.equal(classify(value),expected,{locale:?});
 assert.equal(classify('0.'+'9'.repeat(8189)+'21'),'one');
 assert.equal(classify('0.'+'9'.repeat(8189)+'11'),{eleven:?});
 assert.equal(classify('0.'+'9'.repeat(8191)),'other');
 assert.equal(classify('0.'+'0'.repeat(8190)+'1'),'one');
 assert.throws(()=>classify('0.'+'1'.repeat(8192)),RangeError);
 assert.equal(classify(Number.MIN_VALUE),'other');
 let calls=0;assert.equal(classify({{[Symbol.toPrimitive](hint){{assert.equal(hint,'string');calls++;return '0.21';}}}}),'one');assert.equal(calls,1);
 const error=new Error('coercion');assert.throws(()=>classify({{toString(){{throw error;}}}}),value=>value===error);
}} finally {{globalThis.BigInt=original;}}
}}
"#,cases=serde_json::to_string(&cases).unwrap(),eleven=if locale=="lv" {"one"} else {"other"}));
    }
    execute(&script);
}

fn assert_plural_snapshot(name: &str, source: &str) {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!(
        "../../tests/fixtures/golden/snapshots/js-runtime/{name}.js"
    ));
    if std::env::var_os("LINGUINI_UPDATE_SNAPSHOTS").is_some() {
        std::fs::write(&path, source).unwrap();
    }
    assert_eq!(source, std::fs::read_to_string(path).unwrap());
}

#[test]
fn zero_visible_fraction_guards_select_only_the_required_integer_suffix() {
    use linguini_cldr::{parse_plural_rule, PluralCategoryRule, PluralRules};

    let mut script = String::from("import assert from 'node:assert/strict';\n");
    for width in [1, 2, 3, 15, 16, 19] {
        let modulus = 10_u64.pow(width);
        let rules = PluralRules {
            locale: "suffix".into(),
            categories: [("one", 1), ("many", 0)]
                .map(|(name, tail)| {
                    let source = format!("v = 0 and i % {modulus} = {tail}");
                    PluralCategoryRule {
                        category: name.into(),
                        rule: parse_plural_rule(&source).unwrap(),
                        source,
                    }
                })
                .into(),
        };
        let generated = generate_plural_function_with_visibility("classify", &rules, false);
        assert!(generated.contains("decimalPosition < digitCount"));
        assert!(!generated.contains("visibleFractionDigits"));
        if width <= 2 {
            assert!(!generated.contains(".repeat("));
        }
        script.push_str("{\n");
        script.push_str(&generated);
        for value in [
            "1",
            "1.0",
            "1.00",
            "1.20c1",
            "1.20c2",
            "0.001c3",
            "0.0c1",
            "0.001c4",
            "1c1",
            "1c2",
            "1c3",
            "1c18",
            "1c19",
            "1234567890123456001",
        ] {
            let category = rules.category_for(value).unwrap();
            script.push_str(&format!(
                "assert.equal(classify({value:?}), {category:?});\n"
            ));
        }
        script.push_str("assert.equal(classify(Number.MIN_VALUE), 'other');\nassert.equal(classify('1c8191'), 'many');\nassert.throws(()=>classify('1c8192'), RangeError);\n}\n");
    }
    execute(&script);
}

#[test]
fn bounded_whole_number_rules_skip_text_conversion_for_native_counts() {
    let mut script = String::from("import assert from 'node:assert/strict';\n");
    for locale in ["en", "de", "nl", "sv"] {
        let rules = built_in_plural_rules(locale).unwrap();
        let generated = generate_plural_function_with_visibility("classify", &rules, false);
        assert!(!generated.contains("visibleFractionDigits"), "{locale}");
        assert!(!generated.contains("[eE]"), "{locale}");
        script.push_str(&format!(r#"{{
{generated}
const original = globalThis.String;
const exec = RegExp.prototype.exec;
try {{
  globalThis.String = RegExp.prototype.exec = () => {{ throw Error("unexpected conversion"); }};
  for (const n of [-1, 1]) assert.equal(classify(n), 'one');
  for (const n of [-0, 0, 2, 1.01, Number.MIN_VALUE, Number.MAX_VALUE]) assert.equal(classify(n), 'other');
  for (const n of [NaN, Infinity, -Infinity]) assert.throws(() => classify(n), RangeError);
}} finally {{
  globalThis.String = original;
  RegExp.prototype.exec = exec;
}}
for (const n of ['-01', '0.1c1', '0.01c2', '1.c0', 1n]) assert.equal(classify(n), 'one');
for (const n of ['1.0', '1c1', '0.10c1', '0c8191']) assert.equal(classify(n), 'other');
for (const n of ['1e0', '1c8192', '1c-1']) assert.throws(() => classify(n), RangeError);
}}"#));
    }
    execute(&script);
}

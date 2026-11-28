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

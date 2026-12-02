use super::*;
use linguini_cldr::{parse_plural_rule, PluralCategoryRule, PluralRules};

#[test]
fn nonzero_fraction_checks_avoid_decimal_expansion_and_preserve_operand_semantics() {
    let mut samples = (0..=250).map(|value| value.to_string()).collect::<Vec<_>>();
    for value in [0, 1, 2, 3, 5, 10, 11, 12, 21, 101] {
        for suffix in [".0", ".00", ".01", ".10", ".1200", ".999"] {
            samples.push(format!("{value}{suffix}"));
        }
    }
    samples.extend(
        [
            "1c0",
            "1c2",
            "1.20c3",
            "1.2005c3",
            "0.0001c3",
            "0.0001c6",
            "+0001.00",
            " -00101.010 ",
            "9007199254740993",
            "9999999999999999999",
        ]
        .map(str::to_owned),
    );
    samples.extend(["0".repeat(8192), format!("0.{}1", "0".repeat(8189))]);
    let native = [
        ("1e-7", "0.0000001".to_owned()),
        ("Number.MIN_VALUE", format!("0.{}5", "0".repeat(323))),
        ("-1e18", "-1000000000000000000".to_owned()),
    ];
    let mut rules = [
        "ar", "be", "br", "cy", "da", "fil", "ga", "gd", "gv", "he", "is", "ksh", "lag", "lv",
        "lt", "mt", "mk", "pl", "ro", "shi", "si", "sl", "sr", "ru", "kw", "dsb", "hsb",
    ]
    .map(|locale| built_in_plural_rules(locale).unwrap())
    .to_vec();
    for source in [
        "n = 1",
        "n within 0..1",
        "n not within 1..2",
        "n % 10 within 1..3",
        "n = 1 or f = 2",
        "f = 2 and n within 1..3",
        "w = 1 and n within 0..2",
        "t = 5 or n % 10 = 1",
    ] {
        rules.push(PluralRules {
            locale: source.into(),
            categories: vec![PluralCategoryRule {
                category: "one".into(),
                source: source.into(),
                rule: parse_plural_rule(source).unwrap(),
            }],
        });
    }
    let mut script = String::from("import assert from 'node:assert/strict';\n");
    for rules in rules {
        let generated = generate_plural_function_with_visibility("classify", &rules, false);
        if rules.locale == "ar" {
            let public = generate_plural_function("classify", &rules);
            let path = Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../tests/fixtures/golden/snapshots/js-runtime/plural-ar.js");
            if std::env::var_os("LINGUINI_UPDATE_SNAPSHOTS").is_some() {
                std::fs::write(&path, &public).unwrap();
            }
            assert_eq!(public, std::fs::read_to_string(path).unwrap());
        }
        if [
            "ar",
            "n = 1",
            "n within 0..1",
            "n not within 1..2",
            "n % 10 within 1..3",
        ]
        .contains(&rules.locale.as_str())
        {
            assert!(!generated.contains("const fraction ="), "{}", rules.locale);
            assert!(
                !generated.contains("repeat(-decimalPosition)"),
                "{}",
                rules.locale
            );
        }
        if [
            "f = 2 and n within 1..3",
            "w = 1 and n within 0..2",
            "t = 5 or n % 10 = 1",
        ]
        .contains(&rules.locale.as_str())
        {
            assert!(generated.contains(if rules.locale.starts_with("f =") {
                "const hasFraction = fractionValue !== 0;"
            } else {
                "const hasFraction = trimmedFraction !== \"\";"
            }));
            assert_eq!(generated.matches("const fraction =").count(), 1);
        }
        let cases = samples
            .iter()
            .map(|value| serde_json::json!([value, rules.category_for(value).unwrap()]))
            .collect::<Vec<_>>();
        script.push_str(&format!("{{\n{generated}\nfor(const [value,expected] of {}) assert.equal(classify(value),expected,{});\n",serde_json::to_string(&cases).unwrap(),serde_json::to_string(&rules.locale).unwrap()));
        for (value, expanded) in &native {
            script.push_str(&format!(
                "assert.equal(classify({value}),{:?});\n",
                rules.category_for(expanded).unwrap()
            ));
        }
        script.push_str("for(const value of ['zero','one','two','few','many','other']) assert.equal(classify(value),value);\nfor(const value of ['bad','1e3','1c8192',NaN,Infinity,'1'.repeat(8193)]) assert.throws(()=>classify(value),RangeError);\nconst failure=new Error('input');assert.throws(()=>classify({toString(){throw failure}}),error=>error===failure);\nlet calls=0;assert.equal(classify({toString(){calls++;return '1.20'}}),classify('1.20'));assert.equal(calls,1);\n");
        if rules.locale == "ar" {
            script.push_str("assert.equal(classify('9'.repeat(8192)),'many');assert.equal(classify(1000000000000000000001n),'other');\n");
            script.push_str(
                r#"
const originalBigInt = globalThis.BigInt;
globalThis.BigInt = () => { throw Error('unnecessary fractional integer conversion'); };
try {
  for (const value of [2.5, '2.5', '12.345c2', '1.' + '0'.repeat(8189) + '1'])
    assert.equal(classify(value), 'other');
  for (const invalid of ['1.' + '0'.repeat(8191) + '1', '1.2c8192'])
    assert.throws(() => classify(invalid), RangeError);
} finally {
  globalThis.BigInt = originalBigInt;
}
assert.equal(classify('2.00'), 'two');
assert.equal(classify('1.20c1'), 'many');
"#,
            );
            script.push_str("const repeat=String.prototype.repeat;String.prototype.repeat=function(){throw Error('unused fraction expansion')};try{for(const value of [1e-7,Number.MIN_VALUE,-Number.MIN_VALUE]) assert.equal(classify(value),'other')}finally{String.prototype.repeat=repeat}\n");
        }
        script.push_str("}\n");
    }
    execute(&script);
}

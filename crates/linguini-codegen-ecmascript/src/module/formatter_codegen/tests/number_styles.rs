use super::*;

#[test]
fn compact_scales_share_only_identical_plural_decisions() {
    let request = request(IrFormatterKind::Number, &[("style", "compactLong")]);
    let runtime = formatter_data_declaration("ru", std::slice::from_ref(&request), false);
    assert_eq!(runtime.matches("const integerTail =").count(), 1);
    assert_eq!(runtime.matches("const integerTailModulo10 =").count(), 1);
    assert!(!runtime.contains("integerTailModulo10 >= 2"));
    let latvian = formatter_data_declaration("lv", std::slice::from_ref(&request), false);
    assert_eq!(latvian.matches(" tūkstotis").count(), 1);
    let french = formatter_data_declaration("fr", &[request], false);
    assert!(french.contains(r#"fraction === "") return "mille";"#));
}

fn corpus(style: &str) -> serde_json::Value {
    let source = match style {
        "percent" => include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../tests/fixtures/codegen/percent-styles.json"
        )),
        "permille" => include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../tests/fixtures/codegen/permille-styles.json"
        )),
        "scientific" => include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../tests/fixtures/codegen/scientific-styles.json"
        )),
        "engineering" => include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../tests/fixtures/codegen/engineering-styles.json"
        )),
        "compact" => include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../tests/fixtures/codegen/compact-decimal.json"
        )),
        _ => unreachable!(),
    };
    serde_json::from_str(source).unwrap()
}

#[test]
fn selected_numeric_styles_execute_the_independent_icu_corpora() {
    for family in [
        "percent",
        "permille",
        "scientific",
        "engineering",
        "compact",
    ] {
        for case in corpus(family)["cases"].as_array().unwrap() {
            let style = match case["style"].as_str() {
                Some("short") => "compactShort",
                Some("long") => "compactLong",
                _ => family,
            };
            let selected = request(IrFormatterKind::Number, &[("style", style)]);
            let name = formatter_binding(&selected);
            let runtime = formatter_data_declaration(
                case["locale"].as_str().unwrap(),
                std::slice::from_ref(&selected),
                false,
            );
            for absent in [
                "function formatNumber(",
                "formatCurrency",
                "coerceDate",
                "roundTo3FractionDigits",
                "PercentSymbol",
                "PerMilleSymbol",
                "per_mille_sign",
                "percentFormats",
            ] {
                assert!(!runtime.contains(absent), "{}: {absent}", case["locale"]);
            }
            if matches!(style, "percent" | "permille") {
                assert!(!runtime.contains("scientific"));
                assert!(!runtime.contains("scaleBy"));
                assert!(!runtime.contains("roundTo0FractionDigits"));
                assert!(runtime.contains("scaleAndRoundBy"));
            } else {
                assert!(!runtime.contains("scaleAndRoundBy"));
                assert!(!runtime.contains("scaleBy"));
            }
            let script = format!(
                r#"
{runtime}
import assert from 'node:assert/strict';
Intl.NumberFormat=class{{constructor(){{throw Error('no host formatter');}}}};
for(const {{input,expected}} of {samples}) {{
  assert.equal({name}(input),expected,input);
  const number=Number(input);
  if(String(number)===input || input==='-0') assert.equal({name}(number),expected,input);
  if(/^-?\d+$/.test(input) && input!=='-0') assert.equal({name}(BigInt(input)),expected,input);
  let reads=0;
  assert.equal({name}({{[Symbol.toPrimitive](hint){{assert.equal(hint,'string');reads++;return input;}}}}),expected,input);
  assert.equal(reads,1);
}}
for(const input of [NaN,Infinity,-Infinity]) assert.equal({name}(input),String(input));
for(const input of ['--1','1e8192','9'.repeat(8193),BigInt('9'.repeat(8193))]) assert.throws(()=>{name}(input),RangeError);
if({scaled}) for(const input of ['9'.repeat({limit}+1),BigInt('9'.repeat({limit}+1))]) assert.throws(()=>{name}(input),RangeError);
assert.doesNotThrow(()=>{name}('9'.repeat({limit})));
const marker=Error('coercion failed');
assert.throws(()=>{name}({{toString(){{throw marker;}}}}),error=>error===marker);
console.log('ok');
"#,
                samples = case["samples"],
                scaled = matches!(style, "percent" | "permille"),
                limit = match style {
                    "percent" => 8190,
                    "permille" => 8189,
                    _ => 8192,
                }
            );
            assert_eq!(execute(&script), "ok", "{}", case["locale"]);
        }
    }
}

#[test]
fn numeric_style_fixtures_share_only_selected_helpers() {
    for style in ["percent", "permille", "scientific", "engineering"] {
        let mut bindings = DigitBindings::default();
        let mut plans = Vec::new();
        let mut source = crate::templates::render(
            "formatters/types",
            minijinja::context! { needs_number => true },
        );
        for case in corpus(style)["cases"].as_array().unwrap() {
            let locale = case["locale"].as_str().unwrap();
            let compiled = linguini_codegen::NumberFormatPlan::parse_number(locale, style).unwrap();
            let plan = compile_number(compiled, &mut bindings);
            let name = format!("{style}_{}", locale.replace('-', "_"));
            source.push_str(&plan.render(&name, true));
            plans.push(plan);
        }
        source.push_str(&number_helpers(&plans));
        assert_eq!(source.matches("function parseGeneratedDecimal(").count(), 1);
        assert_eq!(
            source.matches("function scaleAndRoundBy100(").count(),
            usize::from(style == "percent")
        );
        assert_eq!(
            source.matches("function scaleAndRoundBy1000(").count(),
            usize::from(style == "permille")
        );
        assert_eq!(
            source
                .matches("function scientificGeneratedDecimal(")
                .count(),
            usize::from(style == "scientific")
        );
        assert_eq!(
            source.matches("function roundTo0FractionDigits(").count(),
            usize::from(style == "scientific")
        );
        assert_eq!(
            source
                .matches("function engineeringWith3IntegerDigits(")
                .count(),
            usize::from(style == "engineering")
        );
        let filename = match style {
            "permille" => None,
            "percent" => Some("percent.js"),
            "scientific" => Some("scientific-style.js"),
            "engineering" => Some("engineering-style.js"),
            _ => unreachable!(),
        };
        if let Some(filename) = filename {
            let snapshot = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!(
                "../../tests/fixtures/golden/snapshots/js-runtime/{filename}"
            ));
            if std::env::var_os("LINGUINI_UPDATE_SNAPSHOTS").is_some() {
                std::fs::write(&snapshot, &source).unwrap();
            }
            assert_eq!(source, std::fs::read_to_string(snapshot).unwrap());
        }
    }
}

#[test]
fn scaling_preserves_canonical_fractions_without_repeating_normalization() {
    let numbers = compiled_number_formatting("en").unwrap();
    let mut bindings = DigitBindings::default();
    let plans = [(100, 3), (1000, 3), (100, 0), (1000, 0)].map(|(scale, width)| {
        let mut pattern = numbers.decimal_pattern;
        pattern.positive.scale = scale;
        pattern.positive.max_fraction_digits = width;
        number_plan(&pattern, None, &numbers, None, &mut bindings)
    });
    let helpers = number_helpers(&plans);
    let script = format!(
        r#"
{helpers}
import assert from 'node:assert/strict';
const inputs=['0','-0','1','-1','1.20','0.00123','000.0001000','1e-5','1.2300e4',
 '999999999999999999999.123456789','0.'+'0'.repeat(8184)+'1',
 ...Array.from({{length:120}},(_,i)=>`${{i%3===0?'-':''}}${{i*137}}.${{String(i*19).padStart(4,'0')}}`)];
for(const input of inputs){{
 const decimal=Object.freeze(parseGeneratedDecimal(input));
 for(const [scale,shift,round] of [[100,scaleBy100,scaleAndRoundBy100],[1000,scaleBy1000,scaleAndRoundBy1000]]){{
  const denominator=10n**BigInt(decimal.fraction.length);
  const numerator=BigInt(decimal.integer+decimal.fraction)*BigInt(scale);
  const expected={{negative:decimal.negative,integer:String(numerator/denominator),
   fraction:String(numerator%denominator).padStart(decimal.fraction.length,'0').replace(/0+$/,'')}};
  let trims=0;
  const original=String.prototype.replace;
  String.prototype.replace=function(pattern,...args){{
   if(pattern instanceof RegExp && pattern.source==='0+$') trims++;
   return Reflect.apply(original,this,[pattern,...args]);
  }};
  let actual;
  try{{actual=shift(decimal)}}finally{{String.prototype.replace=original}}
  assert.deepEqual(actual,expected,input+'/'+scale);
  assert.equal(round(decimal),String((numerator+denominator/2n)/denominator),input+'/'+scale);
  assert.equal(trims,0,'scaling must reuse the parser fraction invariant');
 }}
}}
assert.doesNotThrow(()=>scaleBy100(parseGeneratedDecimal('9'.repeat(8190))));
assert.equal(scaleAndRoundBy100(parseGeneratedDecimal('9'.repeat(8190))),'9'.repeat(8190)+'00');
assert.throws(()=>scaleAndRoundBy1000(parseGeneratedDecimal('9'.repeat(8190))),RangeError);
assert.throws(()=>scaleBy1000(parseGeneratedDecimal('9'.repeat(8190))),RangeError);
console.log('ok');
"#
    );
    assert_eq!(execute(&script), "ok");
}

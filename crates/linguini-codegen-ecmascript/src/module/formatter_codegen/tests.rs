mod calendars;
mod currency_display;
mod currency_symbols;
mod currency_usage;
mod date_composition;
mod date_fields;
mod date_fractions;
mod date_offsets;
mod date_sharing;
mod date_weekdays;
mod day_of_year;
mod day_period_inheritance;
mod decimal_separator;
mod digit_callbacks;
mod month_weeks;
mod number_inputs;
mod number_styles;
mod optional_integer;
mod padding;
mod rounding;
mod scientific;
mod skeleton_widths;
mod week_numbers;
mod week_year;
mod weeks;
mod year_width;

use super::super::formatters::{formatter_binding, FormatterRequest};
use super::*;

fn locale_week_year_helper(locale: &str) -> String {
    week_year_formatter_helper(
        "getWeekYear",
        linguini_codegen::GregorianWeekYearPlan::for_locale(locale).unwrap(),
    )
}
use linguini_cldr::{
    compiled_currency_formatting, NumberAffix, NumberFormatData, NumberPadding, NumberPatternPart,
};
use linguini_ir::{IrFormatter, IrFormatterArgument, IrFormatterKind};

fn date_parts(
    pattern: &str,
    dates: &linguini_cldr::DateFormatData,
    name: &str,
    locale: &str,
) -> CompiledDatePattern {
    super::date_parts(pattern, dates, name, locale, &mut DateTables::new())
}

fn generated_date_request(
    locale: &str,
    dates: &linguini_cldr::DateFormatData,
    request: &FormatterRequest,
    name: &str,
    exported: bool,
) -> (String, DateHelperRequirements) {
    super::generated_date_request(
        locale,
        dates,
        &DateFormatterPlan::for_request(locale, dates, request),
        name,
        exported,
        &mut DateTables::new(),
    )
}

fn request(kind: IrFormatterKind, arguments: &[(&str, &str)]) -> FormatterRequest {
    FormatterRequest::new(&IrFormatter::new(
        kind,
        arguments
            .iter()
            .map(|(name, value)| IrFormatterArgument {
                name: (*name).to_owned(),
                value: (*value).to_owned(),
            })
            .collect(),
    ))
}

#[test]
fn date_requests_share_equal_name_tables_without_merging_different_widths() {
    let requests = ["GyMMMd", "yMMMd", "MMMd", "MMMMd"]
        .map(|skeleton| request(IrFormatterKind::Date, &[("skeleton", skeleton)]));
    let emitted = formatter_data_declaration("en", &requests, true);
    assert_eq!(
        emitted.matches(" = [").count(),
        2,
        "abbreviated and wide month tables must each be emitted once"
    );
    assert!(!emitted.contains("const formatDate_skeleton_yMMMd_months"));
    let output = execute(&format!(
        r#"{emitted}
const value = new Date('2024-01-02T13:04:05Z');
let reads = 0;
value.getUTCMonth = () => {{reads++; return 0;}};
const results=[formatDate_skeleton_GyMMMd(value),formatDate_skeleton_yMMMd(value),formatDate_skeleton_MMMd(value),formatDate_skeleton_MMMMd(value)];
if(reads!==4) throw Error('sharing changed supplied Date getter observations');
console.log(JSON.stringify(results));
"#
    ));
    assert_eq!(
        output,
        r#"["Jan 2, 2024 AD","Jan 2, 2024","Jan 2","January 2"]"#
    );

    let dates = linguini_cldr::compiled_date_formatting("ru").unwrap();
    let mut pool = DateTables::new();
    let formatting = super::date_parts("MMMM", &dates, "formatMonth", "ru", &mut pool);
    let standalone = super::date_parts("LLLL", &dates, "standaloneMonth", "ru", &mut pool);
    assert_eq!(formatting.tables.len(), 1);
    assert_eq!(
        standalone.tables.len(),
        1,
        "different Russian month contexts must retain distinct values"
    );
    assert_eq!(pool.len(), 2);

    let weekdays =
        ["yMMMEd", "MEd"].map(|skeleton| request(IrFormatterKind::Date, &[("skeleton", skeleton)]));
    let emitted = formatter_data_declaration("en", &weekdays, true);
    assert_eq!(
        emitted
            .lines()
            .filter(|line| line.starts_with("const ") && line.contains("_weekdays_"))
            .count(),
        1
    );
    let output = execute(&format!(
        r#"{emitted}
const value = new Date('2024-01-02T13:04:05Z');
let reads=0;
value.getUTCDay=()=>{{reads++;return 2;}};
const results=[formatDate_skeleton_yMMMEd(value),formatDate_skeleton_MEd(value)];
if(reads!==2) throw Error('sharing changed weekday getter observations');
console.log(JSON.stringify(results));
"#
    ));
    assert_eq!(output, r#"["Tue, Jan 2, 2024","Tue, 1/2"]"#);
}
fn execute(script: &str) -> String {
    let mut child = Command::new("node")
        .args(["--input-type=module", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("Node.js is required");
    child
        .stdin
        .take()
        .expect("Node stdin")
        .write_all(script.as_bytes())
        .expect("write generated code");
    let output = child.wait_with_output().expect("wait for Node");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout)
        .expect("UTF-8 output")
        .trim()
        .to_owned()
}

#[test]
fn supplementary_number_digits_preserve_unicode_scalars() {
    let mut digit_bindings = DigitBindings::default();
    let output = formatter_data_declaration(
        "ff-Adlm",
        &[
            request(IrFormatterKind::Number, &[]),
            request(IrFormatterKind::Currency, &[("code", "USD")]),
        ],
        true,
    );
    assert_eq!(
        execute(&format!(
            r#"
import assert from 'node:assert/strict';
{output}
for (let digit = 0; digit < 10; digit++) {{
  const expected = String.fromCodePoint(0x1E950 + digit);
  for (const value of [digit, BigInt(digit), String(digit)]) {{
    assert.equal(formatNumber(value), expected);
    const actual = [...formatCurrency_code_USD(value)].filter(symbol => {{
      const code = symbol.codePointAt(0);return code >= 0x1E950 && code <= 0x1E959;
    }});
    assert.deepEqual(actual, [expected, String.fromCodePoint(0x1E950), String.fromCodePoint(0x1E950)]);
  }}
}}
console.log('ok');
"#
        )),
        "ok"
    );
    let snapshot = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/fixtures/golden/snapshots/js-runtime/unicode.js");
    if std::env::var_os("LINGUINI_UPDATE_SNAPSHOTS").is_some() {
        std::fs::write(&snapshot, &output).unwrap();
    }
    assert_eq!(output, std::fs::read_to_string(snapshot).unwrap());

    for digits in ["٠١٢٣٤٥٦٧٨٩", "𝟢𝟣𝟤𝟥𝟦𝟧𝟨𝟩𝟪𝟫", "0𝟙2𝟛4𝟝6𝟟8𝟡"]
    {
        let mut numbers = compiled_number_formatting("en").unwrap();
        numbers.digits = digits;
        let plan = number_plan(
            &numbers.decimal_pattern,
            None,
            &numbers,
            None,
            &mut digit_bindings,
        );
        let source = crate::templates::render(
            "formatters/number",
            minijinja::context! {
                name => "formatDigits", plan => plan.clone(), exported => false,
            },
        );
        let symbols = digits
            .chars()
            .map(|symbol| symbol.to_string())
            .collect::<Vec<_>>();
        assert_eq!(
            execute(&format!(
                r#"
import assert from 'node:assert/strict';
{source}{}
const symbols = {symbols:?};
for (let value = 0; value < 10; value++) assert.equal(formatDigits(value), symbols[value]);
assert.equal(formatDigits('-1203.45'), '-' + symbols[1] + ',' + symbols[2] + symbols[0] + symbols[3] + '.' + symbols[4] + symbols[5]);
console.log('ok');
"#,
                number_helpers(&[plan])
            )),
            "ok"
        );
    }
}

#[test]
fn date_digit_substitution_does_not_parse_static_symbols_at_runtime() {
    for digits in ["٠١٢٣٤٥٦٧٨٩", "𝟢𝟣𝟤𝟥𝟦𝟧𝟨𝟩𝟪𝟫"] {
        let mut dates = linguini_cldr::compiled_date_formatting("en").unwrap();
        dates.digits = digits;
        dates.date_formats.medium = "yyyy MM dd H m s SSS";
        let (source, helpers) = generated_date_request(
            "en",
            &dates,
            &request(IrFormatterKind::Date, &[]),
            "formatDigits",
            false,
        );
        assert!(helpers.digits);
        assert!(
            !source.contains(digits),
            "CLDR symbols must not be forwarded per field"
        );
        let expected = "2024 01 02 13 4 5 006"
            .chars()
            .map(|value| {
                value
                    .to_digit(10)
                    .map_or(value, |index| digits.chars().nth(index as usize).unwrap())
            })
            .collect::<String>();
        let script = format!(
            r#"
import assert from 'node:assert/strict';
{source}
{}{}
Array.from = () => {{ throw Error('static digit symbols must be compiled'); }};
const date = new Date('2024-01-02T13:04:05.006Z');
const getters = ['getUTCFullYear','getUTCMonth','getUTCDate','getUTCHours','getUTCMinutes','getUTCSeconds','getUTCMilliseconds'];
const reads = Object.fromEntries(getters.map(name => [name,0]));
for (const name of getters) {{
  const original = date[name];
  date[name] = function() {{reads[name]++;return original.call(this);}};
}}
for (const input of [date,date.getTime(),'2024-01-02T13:04:05.006Z']) {{
  assert.equal(formatDigits(input), {expected:?});
}}
assert.deepEqual(Object.values(reads), [1,1,1,1,1,1,1]);
console.log('ok');
"#,
            date_formatter_helpers(helpers.padding),
            digit_formatter_helper(dates.digits)
        );
        assert_eq!(execute(&script), "ok");
        // Literal digits and CLDR quarter labels are text, rather than numeric fields.
        let localize = |value: &str| {
            value
                .chars()
                .map(|value| {
                    value
                        .to_digit(10)
                        .map_or(value, |index| digits.chars().nth(index as usize).unwrap())
                })
                .collect::<String>()
        };
        for (pattern, expected, substitutions) in [
            (
                "yyyy '123' MM",
                format!("{} 123 {}", localize("2024"), localize("01")),
                2,
            ),
            ("yyyy QQQ", format!("{} Q1", localize("2024")), 1),
        ] {
            dates.date_formats.medium = pattern;
            let (source, helpers) = generated_date_request(
                "en",
                &dates,
                &request(IrFormatterKind::Date, &[]),
                "formatProtected",
                false,
            );
            assert_eq!(
                execute(&format!(
                    r#"
import assert from 'node:assert/strict';
{source}{}{}
const original = String.prototype.replace;
let calls = 0;
String.prototype.replace = function(pattern, replacement) {{
  if (pattern instanceof RegExp && pattern.source === '\\d') calls++;
  return original.call(this, pattern, replacement);
}};
assert.equal(formatProtected('2024-01-02'), {expected:?});
assert.equal(calls, {substitutions});
console.log('ok');
"#,
                    date_formatter_helpers(helpers.padding),
                    digit_formatter_helper(dates.digits)
                )),
                "ok"
            );
        }
    }
}
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

#[test]
fn generated_number_runtime_receives_complete_pattern_semantics() {
    let mut digit_bindings = DigitBindings::default();
    let part = NumberPatternPart {
        prefix: NumberAffix::Literal("pre"),
        suffix: NumberAffix::Literal("%"),
        min_integer_digits: 1,
        max_integer_digits: Some(1),
        min_fraction_digits: 0,
        max_fraction_digits: 2,
        decimal_separator_always: false,
        primary_group_size: Some(3),
        secondary_group_size: Some(2),
        min_significant_digits: Some(2),
        max_significant_digits: Some(4),
        rounding_increment: Some("5"),
        exponent_digits: Some(2),
        exponent_sign_always: true,
        scale: 100,
        padding: Some(NumberPadding {
            character: 'x',
            width: 12,
            position: NumberPaddingPosition::BeforeSuffix,
        }),
    };
    let pattern = NumberPattern {
        positive: part,
        negative: None,
    };
    let numbers = NumberFormatData {
        locale: "test",
        numbering_system: "latn",
        digits: "0123456789",
        decimal_symbol: ".",
        group_symbol: ",",
        minus_sign: "-",
        plus_sign: "+",
        exponential_symbol: "E",
        percent_sign: "%",
        per_mille_sign: "‰",
        minimum_grouping_digits: 1,
        decimal_pattern: pattern,
        percent_pattern: pattern,
        scientific_pattern: pattern,
    };

    let plan = number_plan(&pattern, None, &numbers, None, &mut digit_bindings);
    let generated = crate::templates::render(
        "formatters/number",
        minijinja::context! { name => "formatTest", plan => plan.clone(), exported => false },
    );
    let helpers = number_helpers(&[plan]);
    assert!(!generated.contains("formatGeneratedNumber"));
    assert!(!generated.contains("undefined"));
    let script = format!("{generated}{helpers}console.log(JSON.stringify([formatTest('12.345'), formatTest('-12.345'), formatTest('0')]));");
    assert_eq!(
        execute(&script),
        "[\"pre1.235E+03%\",\"-pre1.235E+03%\",\"pre0.0E+00x%\"]"
    );

    let runtime = formatter_data_declaration("en", &[request(IrFormatterKind::Number, &[])], false);
    for unused in [
        "function scaleBy",
        "SignificantDigits(",
        "scaleGeneratedDecimal",
        "roundGeneratedSignificant",
        "scientificGeneratedDecimal",
        "padGeneratedNumber",
        "formatGeneratedNumber",
        "localizeDigit",
    ] {
        assert!(!runtime.contains(unused), "unused operation {unused}");
    }
    assert_eq!(execute(&format!("{runtime}console.log(JSON.stringify([formatNumber('-0'), formatNumber(1234.56789), formatNumber(12345678901234567890n)]));")), "[\"-0\",\"1,234.568\",\"12,345,678,901,234,567,890\"]");
}

#[test]
fn number_affixes_use_pinned_localized_signs_and_scaling_symbols() {
    let mut digit_bindings = DigitBindings::default();
    for (locale, expected) in [
        (
            "fa",
            ["\u{200e}−۱٬۲۳۴٫۵", "\u{200e}−۰", "۱۲٪", "\u{200e}−۱۲٪"],
        ),
        (
            "ar",
            [
                "\u{200e}-1,234.5",
                "\u{200e}-0",
                "12\u{200e}%\u{200e}",
                "\u{200e}-12\u{200e}%\u{200e}",
            ],
        ),
        ("sv", ["−1\u{a0}234,5", "−0", "12\u{a0}%", "−12\u{a0}%"]),
        ("en", ["-1,234.5", "-0", "12%", "-12%"]),
    ] {
        let numbers = compiled_number_formatting(locale).unwrap();
        let plans = [numbers.decimal_pattern, numbers.percent_pattern]
            .map(|pattern| number_plan(&pattern, None, &numbers, None, &mut digit_bindings));
        let mut runtime = String::new();
        for (name, plan) in ["decimal", "percent"].into_iter().zip(&plans) {
            runtime.push_str(&crate::templates::render(
                "formatters/number",
                minijinja::context! { name, plan, exported => false },
            ));
        }
        runtime.push_str(&number_helpers(&plans));
        let script = format!(
            r#"{runtime}
Intl.NumberFormat = class {{constructor(){{throw Error('no host formatter');}}}};
const actual=[decimal('-1234.5'),decimal(-0),percent('0.12'),percent('-0.12')];
console.log(actual.join('|'));"#
        );
        assert_eq!(execute(&script), expected.join("|"), "{locale}");
    }
}

#[test]
fn numeric_operations_are_selected_independently_and_execute_without_unused_helpers() {
    let mut digit_bindings = DigitBindings::default();
    for (operation, expected) in [
        ("plain", "12.346"),
        ("scale", "1,234.567"),
        ("scientific", "1.235E01"),
        ("significant", "12.3"),
        ("significant_padding", "12.34567"),
    ] {
        let numbers = compiled_number_formatting("en").unwrap();
        let mut pattern = numbers.decimal_pattern;
        match operation {
            "scale" => pattern.positive.scale = 100,
            "scientific" => {
                pattern.positive.max_integer_digits = Some(1);
                pattern.positive.exponent_digits = Some(2);
            }
            "significant" => pattern.positive.max_significant_digits = Some(3),
            "significant_padding" => {
                pattern.positive.min_significant_digits = Some(4);
                pattern.positive.max_fraction_digits = 5;
            }
            _ => {}
        }
        let plan = number_plan(&pattern, None, &numbers, None, &mut digit_bindings);
        let formatter = crate::templates::render(
            "formatters/number",
            minijinja::context! {
                name => "formatTest", plan => plan.clone(), exported => false,
            },
        );
        let helpers = number_helpers(&[plan]);
        for (name, selected) in [
            ("scaleBy100", "scale"),
            ("scientificGeneratedDecimal", "scientific"),
            ("roundTo3SignificantDigits", "significant"),
            ("padTo4SignificantDigits", "significant_padding"),
        ] {
            assert_eq!(
                helpers.contains(&format!("function {name}(")),
                operation == selected,
                "{operation}: {name}"
            );
        }
        assert_eq!(
            execute(&format!(
                "{formatter}{helpers}console.log(formatTest('12.34567'));"
            )),
            expected,
            "{operation}"
        );
        if operation == "significant_padding" {
            assert_eq!(
                execute(&format!(
                    "{formatter}{helpers}console.log(formatTest('12'));"
                )),
                "12.00"
            );
        }
    }
}

#[test]
fn scientific_rounding_carry_preserves_compiled_precision() {
    let mut digit_bindings = DigitBindings::default();
    let numbers = compiled_number_formatting("en").unwrap();
    let mut script = String::from("import assert from 'node:assert/strict';\n");
    let mut plans = Vec::new();
    let mut cases = String::new();
    for precision in 0..=6 {
        for mode in ["Fixed", "Optional", "Minimum", "Significant", "Increment"] {
            let mut pattern = numbers.decimal_pattern;
            pattern.positive.max_integer_digits = Some(1);
            pattern.positive.exponent_digits = Some(2);
            pattern.positive.min_fraction_digits = match mode {
                "Optional" | "Significant" => 0,
                "Minimum" => precision.min(1),
                _ => precision,
            };
            pattern.positive.max_fraction_digits = precision;
            if mode == "Increment" {
                pattern.positive.rounding_increment = Some("5");
            }
            if mode == "Significant" {
                pattern.positive.min_significant_digits = Some(precision + 1);
                pattern.positive.max_significant_digits = Some(precision + 1);
            }
            let plan = number_plan(&pattern, None, &numbers, None, &mut digit_bindings);
            let name = format!("scientific{precision}{mode}");
            let formatter = crate::templates::render(
                "formatters/number",
                minijinja::context! { name, plan => plan.clone(), exported => false },
            );
            assert!(!formatter.contains("const shift"));
            assert!(!formatter.contains("rounded.integer.slice"));
            assert_eq!(
                formatter.contains("shiftScientificMantissa"),
                mode == "Increment" && precision == 0
            );
            if precision == 0 && mode != "Significant" {
                assert!(!formatter.contains("const fraction"));
                assert!(!formatter.contains("fraction ?"));
            }
            script.push_str(&formatter);
            plans.push(plan);
            let visible_precision = match mode {
                "Optional" => 0,
                "Minimum" => precision.min(1),
                _ => precision,
            };
            let zeros = "0".repeat(usize::from(visible_precision));
            let fraction = if visible_precision == 0 {
                String::new()
            } else {
                format!(".{zeros}")
            };
            let carry = format!("9.{}", "9".repeat(usize::from(precision) + 1));
            let carried_integer = if mode == "Increment" && precision == 0 {
                "0"
            } else {
                "1"
            };
            for (input, expected) in [
                (carry.clone(), format!("{carried_integer}{fraction}E01")),
                (
                    format!("-{carry}"),
                    format!("-{carried_integer}{fraction}E01"),
                ),
                (
                    format!("{carry}e10"),
                    format!("{carried_integer}{fraction}E11"),
                ),
                (
                    format!("{carry}e-10"),
                    format!("{carried_integer}{fraction}E-09"),
                ),
                ("0".to_owned(), format!("0{fraction}E00")),
                ("-0".to_owned(), format!("-0{fraction}E00")),
                (
                    "1".to_owned(),
                    format!(
                        "{}{fraction}E00",
                        if mode == "Increment" && precision == 0 {
                            "0"
                        } else {
                            "1"
                        }
                    ),
                ),
            ] {
                cases.push_str(&format!(
                    "assert.equal({name}({input:?}), {expected:?}, {name:?} + ':' + {input:?});\n"
                ));
            }
            for input in ["99", "-99"] {
                cases.push_str(&format!("assert.equal({name}(Number({input:?})), {name}({input:?})); assert.equal({name}(BigInt({input:?})), {name}({input:?}));\n"));
            }
        }
    }
    script.push_str(&number_helpers(&plans));
    script.push_str(&cases);
    script.push_str("console.log('ok');\n");
    assert_eq!(execute(&script), "ok");
}

#[test]
fn currency_increment_is_specialized_before_runtime_execution() {
    let mut digit_bindings = DigitBindings::default();
    let numbers = compiled_number_formatting("en").unwrap();
    let mut pattern = compiled_currency_formatting("en").unwrap().standard_pattern;
    pattern.positive.min_fraction_digits = 2;
    pattern.positive.max_fraction_digits = 2;
    let plan = number_plan(
        &pattern,
        Some("CHF"),
        &numbers,
        Some("5"),
        &mut digit_bindings,
    );
    let formatter = crate::templates::render(
        "formatters/number",
        minijinja::context! {
            name => "formatCash", plan => plan.clone(), exported => false,
        },
    );
    let helpers = number_helpers(&[plan]);
    assert!(formatter.contains("const fraction = rounded.fraction;"));
    assert!(!helpers.contains("trimOptionalFractionDigits"));
    assert_eq!(execute(&format!("{formatter}{helpers}console.log(JSON.stringify(['1.23','1.22','-1.23'].map(formatCash)));")), r#"["CHF1.25","CHF1.20","-CHF1.25"]"#);
}

#[test]
fn known_fraction_presence_removes_branches_without_changing_optional_or_significant_output() {
    let mut digit_bindings = DigitBindings::default();
    for (code, expected) in [("USD", "$1.23"), ("JPY", "¥1"), ("KWD", "KWD\u{a0}1.235")] {
        let formatter = request(IrFormatterKind::Currency, &[("code", code)]);
        let binding = formatter_binding(&formatter);
        let emitted = formatter_data_declaration("en", &[formatter], false);
        assert!(!emitted.contains("fraction ? integer"), "{code}");
        if code == "JPY" {
            assert!(!emitted.contains("const fraction = rounded.fraction;"));
            assert!(!emitted.contains("const formatted ="));
        }
        assert_eq!(
            execute(&format!("{emitted}console.log({binding}('1.2345'));")),
            expected,
            "{code}"
        );
    }

    let mut numbers = compiled_number_formatting("en").unwrap();
    let mut pattern = numbers.decimal_pattern;
    for (min, max, significant, expected) in [
        (0, 0, None, r#"["1","-0","-0","1,235"]"#),
        (1, 3, None, r#"["1.0","-0.0","-0.0","1,234.5"]"#),
        (0, 3, None, r#"["1","-0","-0","1,234.5"]"#),
        (1, 3, Some(3), r#"["1.0","-0","-0.0001","1,230"]"#),
    ] {
        pattern.positive.min_fraction_digits = min;
        pattern.positive.max_fraction_digits = max;
        pattern.positive.max_significant_digits = significant;
        pattern.positive.min_integer_digits = if significant.is_some() { 0 } else { 1 };
        let plan = number_plan(&pattern, None, &numbers, None, &mut digit_bindings);
        let source = crate::templates::render(
            "formatters/number",
            minijinja::context! {name => "formatValue", plan => plan.clone(), exported => false},
        );
        assert_eq!(
            source.contains("fraction ? integer"),
            min == 0 && max != 0 || significant.is_some()
        );
        assert_eq!(execute(&format!("{source}{}console.log(JSON.stringify(['1', '-0', '-0.0001', '1234.5'].map(formatValue)));", number_helpers(&[plan]))), expected);
    }

    pattern.positive.min_fraction_digits = 0;
    pattern.positive.max_fraction_digits = 0;
    pattern.positive.max_significant_digits = None;
    numbers.digits = "٠١٢٣٤٥٦٧٨٩";
    let plan = number_plan(&pattern, None, &numbers, None, &mut digit_bindings);
    let source = crate::templates::render(
        "formatters/number",
        minijinja::context! {name => "formatInteger", plan => plan.clone(), exported => false},
    );
    assert!(source.contains("const localized = integer.replace"));
    assert!(!source.contains("const fraction ="));
    assert_eq!(
        execute(&format!(
            "{source}{}console.log(formatInteger('-1234.5'));",
            number_helpers(&[plan])
        )),
        "-١,٢٣٥"
    );

    pattern.positive.prefix = NumberAffix::Literal("prefix");
    pattern.positive.suffix = NumberAffix::Literal("tail");
    pattern.negative = Some(pattern.positive);
    let plan = number_plan(&pattern, None, &numbers, None, &mut digit_bindings);
    let source = crate::templates::render(
        "formatters/number",
        minijinja::context! {name => "formatInteger", plan => plan.clone(), exported => false},
    );
    assert!(source.contains("const prefix = \"prefix\";"));
    assert!(!source.contains("decimal.negative ?"));
    assert_eq!(
        execute(&format!(
            "{source}{}console.log(formatInteger('-1234.5'));",
            number_helpers(&[plan])
        )),
        "prefix١,٢٣٥tail"
    );
}

#[test]
fn compiled_rounding_matches_exact_rational_oracle_without_static_runtime_parsing() {
    let mut digit_bindings = DigitBindings::default();
    let numbers = compiled_number_formatting("en").unwrap();
    let mut plans = Vec::new();
    let mut cases = String::new();
    for precision in 0..=4 {
        for increment in [
            "1",
            "2",
            "3",
            "5",
            "10",
            "25",
            "100",
            "125",
            "18446744073709551617",
        ] {
            let mut pattern = numbers.decimal_pattern;
            pattern.positive.max_fraction_digits = precision;
            let plan = number_plan(
                &pattern,
                None,
                &numbers,
                Some(increment),
                &mut digit_bindings,
            );
            let name = plan.get_attr("rounding_helper").unwrap();
            cases.push_str(&format!("[{name}, {precision}, {increment:?}],"));
            plans.push(plan);
        }
    }
    // Identical formatter requests must share the emitted rounding implementation.
    plans.push(plans[0].clone());
    let helpers = number_helpers(&plans);
    assert_eq!(
        helpers.matches("function roundTo0FractionDigits(").count(),
        1
    );
    for retired in [
        "roundingIncrement",
        "quantumSource",
        "roundGeneratedDecimal",
        "10n **",
        "trimOptionalFractionDigits",
    ] {
        assert!(
            !helpers.contains(retired),
            "static runtime operation: {retired}"
        );
    }
    let output = execute(&format!(
        r#"{helpers}
function expected(decimal, precision, increment) {{
  const denominator = 10n ** BigInt(decimal.fraction.length);
  const numerator = BigInt(decimal.integer + decimal.fraction) * 10n ** BigInt(precision);
  const quantum = BigInt(increment);
  const units = (2n * numerator + quantum * denominator) / (2n * quantum * denominator);
  const digits = (units * quantum).toString().padStart(precision + 1, "0");
  return precision === 0 ? {{ integer: digits, fraction: "" }} : {{ integer: digits.slice(0, -precision), fraction: digits.slice(-precision) }};
}}
const samples = ["0", "0.00001", "0.00499", "0.005", "0.00501", "0.00999", "1.225", "9.99999", "999.99999", "123456789012345678901234567890.55555", "1." + "9".repeat(8000)];
for (let value = 0; value <= 1000; value++) samples.push((value / 100).toFixed(2));
for (const [round, precision, increment] of [{cases}]) {{
  for (const sample of samples) {{
    const [integer, fraction = ""] = sample.split(".");
    const decimal = {{ negative: false, integer, fraction }};
    const actual = round(decimal);
    const wanted = expected(decimal, precision, increment);
    // Padding belongs to the formatter; compare the exact result at its requested precision.
    const formatted = increment === "1" && actual === decimal
      ? {{ integer: actual.integer, fraction: actual.fraction.padEnd(precision, "0") }}
      : actual;
    if (JSON.stringify(formatted) !== JSON.stringify(wanted)) throw new Error(JSON.stringify([round.name, sample, actual, wanted]));
  }}
}}
const originalBigInt = globalThis.BigInt;
globalThis.BigInt = () => {{ throw new Error("exact/non-incrementing unit rounding must skip bigint construction"); }};
try {{
  const actual = roundTo3FractionDigits({{ negative: false, integer: "12345678901234567890", fraction: "1234" }});
  if (actual.integer !== "12345678901234567890" || actual.fraction !== "123") throw new Error("unit rounding changed exact digits");
}} finally {{ globalThis.BigInt = originalBigInt; }}
console.log("ok");
"#
    ));
    assert_eq!(output, "ok");
}

#[test]
fn pinned_minimum_grouping_digits_apply_after_rounding_for_numbers_and_currency() {
    for (locale, expected, money) in [
        ("es", ["1000", "10.000", "100.000"], "1000,00\u{a0}US$"),
        (
            "pl",
            ["1000", "10\u{a0}000", "100\u{a0}000"],
            "1000,00\u{a0}USD",
        ),
        ("ee", ["1000", "10000", "100,000"], "US$1000.00"),
        ("en", ["1,000", "10,000", "100,000"], "$1,000.00"),
    ] {
        let runtime = formatter_data_declaration(
            locale,
            &[
                request(IrFormatterKind::Number, &[]),
                request(IrFormatterKind::Currency, &[("code", "USD")]),
            ],
            false,
        );
        assert!(!runtime.contains("minimumGroupingDigits"));
        let actual = execute(&format!(
            r#"{runtime}
Intl.NumberFormat=class{{constructor(){{throw Error('no host formatting');}}}};
console.log([formatNumber(1000),formatNumber(10000n),formatNumber('100000'),formatNumber('999.9995'),formatNumber('9999.9995'),formatCurrency_code_USD('999.995')].join('|'));
"#
        ));
        assert_eq!(
            actual,
            [
                expected[0],
                expected[1],
                expected[2],
                expected[0],
                expected[1],
                money
            ]
            .join("|"),
            "{locale}"
        );
    }
}

#[test]
fn compiled_grouping_covers_width_boundaries_padding_and_long_exact_values() {
    let mut digit_bindings = DigitBindings::default();
    let mut numbers = compiled_number_formatting("en").unwrap();
    let mut plans = Vec::new();
    let mut generated = String::new();
    let mut cases = String::new();
    for primary in 1..=4 {
        for secondary in 1..=4 {
            for minimum in [1, 6] {
                for grouping in 1..=3 {
                    let mut pattern = numbers.decimal_pattern;
                    pattern.positive.primary_group_size = Some(primary);
                    pattern.positive.secondary_group_size = Some(secondary);
                    pattern.positive.min_integer_digits = minimum;
                    pattern.positive.min_fraction_digits = 0;
                    pattern.positive.max_fraction_digits = 0;
                    numbers.group_symbol = if minimum == 1 { "," } else { "🍎" };
                    numbers.minimum_grouping_digits = grouping;
                    let plan = number_plan(&pattern, None, &numbers, None, &mut digit_bindings);
                    let name = format!("group{primary}_{secondary}_{minimum}_g{grouping}");
                    generated.push_str(&crate::templates::render(
                        "formatters/number",
                        minijinja::context! { name => &name, plan => plan.clone(), exported => false },
                    ));
                    cases.push_str(&format!(
                        "[{name}, {primary}, {secondary}, {minimum}, {:?}, {grouping}],",
                        numbers.group_symbol
                    ));
                    plans.push(plan);
                }
            }
        }
    }
    for retired in ["groups.push", "groups.reverse", ".join(", "Math.max(0, end"] {
        assert!(!generated.contains(retired), "grouping retained {retired}");
    }
    assert_eq!(
        execute(&format!(
            r#"{generated}{helpers}
function expected(value, primary, secondary, minimum, separator, grouping) {{
  const negative = value.startsWith("-");
  let digits = (negative ? value.slice(1) : value).padStart(minimum, "0");
  if (digits.length < primary + grouping) return (negative ? "-" : "") + digits;
  const groups = [];
  let width = primary;
  while (digits.length > width) {{
    groups.unshift(digits.slice(-width));
    digits = digits.slice(0, -width);
    width = secondary;
  }}
  groups.unshift(digits);
  return (negative ? "-" : "") + groups.join(separator);
}}
const values = ["0", "-0", "12345678", "9".repeat(8192)];
for (let length = 1; length <= 36; length++) values.push("123456789".repeat(4).slice(0, length));
for (const [format, primary, secondary, minimum, separator, grouping] of [{cases}]) {{
  for (const digits of values) {{
    for (const value of [digits, digits === "0" || digits === "-0" ? digits : "-" + digits]) {{
      const actual = format(value);
      const wanted = expected(value, primary, secondary, minimum, separator, grouping);
      if (actual !== wanted) throw new Error(JSON.stringify([format.name, value, actual, wanted]));
    }}
  }}
}}
if (group3_3_1_g1("12345678") !== "12,345,678" || group3_2_1_g1("12345678") !== "1,23,45,678") throw new Error("standard and Indian grouping drifted");
console.log("ok");
"#,
            helpers = number_helpers(&plans),
        )),
        "ok"
    );
}

#[test]
fn compiled_date_fields_select_padding_helpers() {
    let medium = request(IrFormatterKind::Date, &[]);
    let short = request(IrFormatterKind::Date, &[("style", "short")]);
    let unpadded = formatter_data_declaration("ru", std::slice::from_ref(&medium), false);
    assert!(!unpadded.contains("padNumber("));
    assert_eq!(
        execute(&format!("{unpadded}console.log(formatDate('2024-01-02'));")),
        "2 янв. 2024 г."
    );
    let padded = formatter_data_declaration("ru", &[medium, short], false);
    assert_eq!(padded.matches("function padNumber(").count(), 1);
    assert_eq!(
        execute(&format!(
            "{padded}console.log(formatDate_style_short('2024-01-02'));"
        )),
        "02.01.2024"
    );
}

#[test]
fn significant_rounding_checks_input_derived_expansion_before_padding() {
    let mut digit_bindings = DigitBindings::default();
    let numbers = compiled_number_formatting("en").unwrap();
    let mut pattern = numbers.decimal_pattern;
    pattern.positive.max_significant_digits = Some(3);
    let helpers = number_helpers(&[number_plan(
        &pattern,
        None,
        &numbers,
        None,
        &mut digit_bindings,
    )]);
    assert_eq!(
        execute(&format!(
            r#"{helpers}
const admitted = parseGeneratedDecimal("0." + "0".repeat(8189) + "1");
const rounded = roundTo3SignificantDigits(admitted);
if (rounded.fraction.length !== 8192) throw new Error("valid significant expansion was rejected");
const exceeds = parseGeneratedDecimal("0." + "0".repeat(8190) + "1");
if (!exceeds) throw new Error("the input itself is valid");
let rejected = false;
try {{ roundTo3SignificantDigits(exceeds); }} catch(error) {{ rejected = error instanceof RangeError; }}
if (!rejected) throw new Error("input-derived significant expansion exceeded the output limit");
console.log("ok");
"#
        )),
        "ok"
    );
}

#[test]
fn generated_javascript_formatter_runtime_snapshot_is_stable() {
    let output = formatter_data_declaration(
        "ru",
        &[
            request(IrFormatterKind::Number, &[]),
            request(IrFormatterKind::Currency, &[("code", "USD")]),
            request(IrFormatterKind::Date, &[]),
        ],
        true,
    );
    let snapshot = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/fixtures/golden/snapshots/codegen-js-formatters-ru.js");
    if std::env::var_os("LINGUINI_UPDATE_SNAPSHOTS").is_some() {
        std::fs::write(&snapshot, &output).expect("write JavaScript formatter snapshot");
    }

    assert!(!output.contains("value: __lgl_Numeric"));
    assert!(!output.contains("type __lgl_Numeric ="));
    assert_eq!(
        output,
        std::fs::read_to_string(snapshot).expect("read JavaScript formatter snapshot")
    );
}

#[test]
fn generated_javascript_formatters_execute_pinned_locale_corpus() {
    let cases = [
        (
            "en",
            "[\"1,234,567.89\",\"ZZZ\u{a0}1,234,567.89\",\"1/2/24, 1:04\u{202f}PM\"]",
        ),
        (
            "ru",
            "[\"1\u{a0}234\u{a0}567,89\",\"1\u{a0}234\u{a0}567,89\u{a0}ZZZ\",\"02.01.2024, 13:04\"]",
        ),
        (
            "ar",
            "[\"1,234,567.89\",\"\u{200f}1,234,567.89\u{a0}ZZZ\",\"2\u{200f}/1\u{200f}/2024\u{60c} 1:04 م\"]",
        ),
        (
            "hi",
            "[\"12,34,567.89\",\"ZZZ\u{a0}12,34,567.89\",\"2/1/24, 1:04 pm\"]",
        ),
    ];
    for (locale, expected) in cases {
        let currency = request(IrFormatterKind::Currency, &[("code", "ZZZ")]);
        let date = request(
            IrFormatterKind::Date,
            &[("style", "short"), ("time_style", "short")],
        );
        let generated = formatter_data_declaration(
            locale,
            &[
                request(IrFormatterKind::Number, &[]),
                currency.clone(),
                date.clone(),
            ],
            true,
        );
        assert!(!generated.contains("Intl."));
        assert!(!generated.contains("switch (options"));
        let currency = formatter_binding(&currency);
        let date = formatter_binding(&date);
        let script = format!(
            r#"{generated}
console.log(JSON.stringify([formatNumber("1234567.89"), {currency}("1234567.89"), {date}("2024-01-02T13:04:05Z")]));
"#
        );

        let mut child = Command::new("node")
            .args(["--input-type=module", "-"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("Node.js is required to execute generated formatter runtimes");
        child
            .stdin
            .take()
            .expect("Node stdin")
            .write_all(script.as_bytes())
            .expect("write generated formatter runtime to Node");
        let output = child.wait_with_output().expect("wait for Node");
        assert!(
            output.status.success(),
            "generated {locale} formatter runtime failed:\n{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(
            String::from_utf8(output.stdout)
                .expect("formatter output is UTF-8")
                .trim(),
            expected,
            "generated {locale} formatter output drifted"
        );
    }
}

#[test]
fn generated_date_runtime_uses_utc_fields_only() {
    let requests = ["full", "long", "medium", "short"]
        .map(|style| request(IrFormatterKind::Date, &[("style", style)]));
    let emitted = formatter_data_declaration("en", &requests, false);

    assert!(emitted.contains("date.getUTCFullYear()"));
    assert!(emitted.contains("date.getUTCMonth()"));
    assert!(emitted.contains("date.getUTCDate()"));
    assert!(emitted.contains("date.getUTCDay()"));
    for local_getter in [
        "date.getFullYear()",
        "date.getMonth()",
        "date.getDate()",
        "date.getDay()",
    ] {
        assert!(
            !emitted.contains(local_getter),
            "generated date pattern used host-local getter {local_getter}"
        );
    }
}

#[test]
fn generated_date_runtime_composes_cldr_date_and_time_widths() {
    let dates = linguini_cldr::compiled_date_formatting("en").expect("English date data");
    let mut requests = Vec::new();
    for style in ["full", "long", "medium", "short"] {
        requests.push(request(
            IrFormatterKind::Date,
            &[("style", style), ("time_style", style)],
        ));
        requests.push(request(IrFormatterKind::Date, &[("time_style", style)]));
    }
    let emitted = formatter_data_declaration("en", &requests, false);
    assert!(emitted.contains("date.getUTCHours() % 12 || 12"));
    assert!(emitted.contains("date.getUTCMinutes()"));
    assert!(emitted.contains("date.getUTCSeconds()"));
    assert!(!emitted.contains("options"));
    assert!(!emitted.contains("switch ("));
    for local in ["date.getHours()", "date.getMinutes()", "date.getSeconds()"] {
        assert!(!emitted.contains(local));
    }
    let short = formatter_binding(&request(
        IrFormatterKind::Date,
        &[("style", "short"), ("time_style", "short")],
    ));
    assert_eq!(
        execute(&format!(
            "{emitted}console.log({short}('2024-01-02T13:04:05Z'));"
        )),
        "1/2/24, 1:04\u{202f}PM"
    );
    let _ = dates;
}

#[test]
fn quarter_fields_compile_widths_contexts_digits_and_utc_boundaries() {
    let mut dates = linguini_cldr::compiled_date_formatting("en").unwrap();
    dates.date_formats.medium = "Q QQ QQQ QQQQ QQQQQ q qq qqq qqqq qqqqq";
    let (source, helpers) = generated_date_request(
        "en",
        &dates,
        &request(IrFormatterKind::Date, &[]),
        "formatQuarter",
        false,
    );
    assert!(helpers.padding);
    assert!(!helpers.digits);
    assert_eq!(
        source.matches(" = [").count(),
        3,
        "equal contexts must share tables"
    );
    for forbidden in [
        "getMonth(",
        "getUTCFullYear",
        "getUTCDay",
        "getUTCHours",
        "quarters.",
        "Intl.",
    ] {
        assert!(
            !source.contains(forbidden),
            "unexpected quarter work: {forbidden}"
        );
    }
    let mut script = format!("{source}{}", date_formatter_helpers(helpers.padding));
    script.push_str(
        "globalThis.Intl.DateTimeFormat = class {constructor(){throw Error('host formatter');}};\n",
    );
    for month in 0..12 {
        let quarter = month / 3 + 1;
        let ordinal = ["1st", "2nd", "3rd", "4th"][quarter - 1];
        let half = format!("{quarter} 0{quarter} Q{quarter} {ordinal} quarter {quarter}");
        let expected = format!("{half} {half}");
        script.push_str(&format!(
            r#"
{{ const value = new Date(Date.UTC(2024, {month}, 1));
let reads = 0;
value.getUTCMonth = () => {{reads++; return {month};}};
if (formatQuarter(value) !== {expected:?}) throw Error('month {month}');
if (reads !== 10) throw Error('quarter getter observations'); }}
"#
        ));
    }
    for (value, quarter, ordinal) in [
        ("2024-04-01T00:30:00+01:00", 1, "1st"),
        ("2024-09-30T23:30:00-01:00", 4, "4th"),
        ("0000-04-01", 2, "2nd"),
    ] {
        let half = format!("{quarter} 0{quarter} Q{quarter} {ordinal} quarter {quarter}");
        script.push_str(&format!(
            "if (formatQuarter({value:?}) !== {:?}) throw Error('UTC boundary');\n",
            format!("{half} {half}")
        ));
    }
    script.push_str("console.log('ok');");
    assert_eq!(execute(&script), "ok");

    dates = linguini_cldr::compiled_date_formatting("ar-EG").unwrap();
    dates.date_formats.medium = "Q QQ QQQQQ";
    let (source, helpers) = generated_date_request(
        "ar-EG",
        &dates,
        &request(IrFormatterKind::Date, &[]),
        "formatQuarter",
        false,
    );
    assert!(helpers.digits && helpers.padding);
    assert_eq!(
        execute(&format!(
            "{source}{}{}console.log(formatQuarter('2024-04-01'));",
            date_formatter_helpers(helpers.padding),
            digit_formatter_helper(dates.digits)
        )),
        "٢ ٠٢ ٢"
    );

    dates = linguini_cldr::compiled_date_formatting("en").unwrap();
    for pattern in ["Q", "q"] {
        dates.date_formats.medium = pattern;
        let (source, helpers) = generated_date_request(
            "en",
            &dates,
            &request(IrFormatterKind::Date, &[]),
            "formatQuarter",
            false,
        );
        assert!(!helpers.digits && !helpers.padding);
        assert!(
            !source.contains(" = ["),
            "numeric quarter must not carry names"
        );
    }
}

#[test]
fn generated_date_symbols_preserve_cldr_context_width_and_locale() {
    for (locale, pattern, value, expected) in [
        ("ru", "MMMM LLLL", "2024-01-02T01:00:00Z", "января январь"),
        ("en", "MMMM LLLL", "2024-01-02T01:00:00Z", "January January"),
        ("en", "MMMMM EEEEE EEEEEE", "2024-01-02T01:00:00Z", "J T Tu"),
        (
            "fi",
            "EEEE cccc eeee",
            "2026-05-19T01:00:00Z",
            "tiistaina tiistai tiistaina",
        ),
        ("fi", "ccccc cccccc", "2026-05-19T01:00:00Z", "T ti"),
        (
            "smn",
            "EEEE cccc eeee",
            "2026-05-19T01:00:00Z",
            "majebaargâ majebargâ majebaargâ",
        ),
        ("smn", "ccccc cccccc", "2026-05-19T01:00:00Z", "T ma"),
        ("en", "aaa aaaa aaaaa", "2024-01-02T13:00:00Z", "PM PM p"),
        ("ar", "a", "2024-01-02T13:00:00Z", "م"),
        ("zh", "a", "2024-01-02T01:00:00Z", "上午"),
        ("en", "B", "2024-01-02T09:30:00Z", "in the morning"),
        ("en", "b", "2024-01-02T12:00:00Z", "noon"),
        ("en", "b", "2024-01-02T00:00:00Z", "midnight"),
        (
            "en",
            "y yy yyy yyyy yyyyy G",
            "0001-01-02T01:00:00Z",
            "1 01 001 0001 00001 AD",
        ),
        (
            "en",
            "y yy yyy yyyy yyyyy G",
            "0000-01-02T01:00:00Z",
            "1 01 001 0001 00001 BC",
        ),
        (
            "ru",
            "G GGGG GGGGG",
            "0000-01-02T01:00:00Z",
            "до н. э. до Рождества Христова до н.э.",
        ),
    ] {
        let dates = linguini_cldr::compiled_date_formatting(locale).unwrap();
        let compiled = date_parts(pattern, &dates, "formatTest", locale);
        let formatter = crate::templates::render(
            "formatters/date",
            minijinja::context! { name => "formatTest", exported => false, parts => compiled.parts, tables => compiled.tables, periods => compiled.periods, clock => compiled.clock, digits => dates.digits, localize_result => compiled.localize_result },
        );
        if locale == "en" && pattern == "MMMM LLLL" {
            assert_eq!(formatter.matches("const formatTest_").count(), 1);
        }
        let emitted = format!(
            "{formatter}{}",
            date_formatter_helpers(compiled.helpers.padding)
        );
        assert!(!emitted.contains("dayPeriods"));
        assert!(!emitted.contains("stand-alone"));
        assert!(!emitted.contains("Intl.DateTimeFormat"));
        assert_eq!(
            execute(&format!("{emitted}console.log(formatTest({value:?}));")),
            expected,
            "{locale}: {pattern}"
        );
    }
}

#[test]
fn gregorian_years_preserve_era_boundaries_and_minimum_widths() {
    let dates = linguini_cldr::compiled_date_formatting("en").unwrap();
    let pattern = "y yy yyy yyyy yyyyy yyyyyy yyyyyyy yyyyyyyy G";
    let compiled = date_parts(pattern, &dates, "formatYear", dates.locale);
    assert!(compiled.helpers.padding);
    let formatter = crate::templates::render(
        "formatters/date",
        minijinja::context! { name => "formatYear", exported => false, parts => compiled.parts, tables => compiled.tables, periods => compiled.periods, clock => compiled.clock, digits => dates.digits, localize_result => compiled.localize_result },
    );
    assert_eq!(formatter.matches("date.getUTCFullYear()").count(), 1);
    assert!(!formatter.contains("Intl."));
    let mut script = format!("{formatter}{}", date_formatter_helpers(true));
    for extended in [
        -271820, -10000, -1000, -100, -99, -2, -1, 0, 1, 2, 9, 10, 99, 100, 101, 9999, 10000,
        275000,
    ] {
        let year = if extended <= 0 {
            1 - extended
        } else {
            extended
        };
        let mut expected = (1..=8)
            .map(|width| format!("{:0width$}", if width == 2 { year % 100 } else { year }))
            .collect::<Vec<_>>()
            .join(" ");
        expected.push_str(if extended <= 0 { " BC" } else { " AD" });
        script.push_str(&format!("{{ const date = new Date(0); date.setUTCFullYear({extended}, 0, 2); if (formatYear(date) !== {expected:?}) throw new Error('year {extended}'); }}\n"));
    }
    script.push_str("console.log('ok');");
    assert_eq!(execute(&script), "ok");
    let mut dates = dates;
    dates.date_formats.medium = "yyyy";
    let (padded, requirements) = generated_date_request(
        dates.locale,
        &dates,
        &request(IrFormatterKind::Date, &[]),
        "formatPaddedYear",
        false,
    );
    assert!(requirements.padding);
    assert!(!padded.contains("extendedYear"));
    assert_eq!(
        execute(&format!(
            "{padded}{}console.log(formatPaddedYear('0001-01-02'));",
            date_formatter_helpers(requirements.padding)
        )),
        "0001"
    );
}

#[test]
fn compiled_day_periods_match_pinned_rules_across_every_minute_and_precision() {
    let mut script = String::from("import assert from 'node:assert/strict';\n");
    script.push_str(&date_formatter_helpers(true));
    let mut count = 0;
    for locale in [
        "en", "en-GB", "ru", "zh", "ar", "fr", "de", "es", "hi", "ja", "ko", "pt", "fi", "bn",
    ] {
        let dates = linguini_cldr::compiled_date_formatting(locale).unwrap();
        script.push_str("{\n");
        if dates.digits != "0123456789" {
            script.push_str(&digit_formatter_helper(dates.digits));
        }
        let calendar = linguini_cldr::compiled_calendar_formatting(locale, "gregory").unwrap();
        let rules = linguini_cldr::compiled_day_period_rules(locale).unwrap_or_default();
        for field in ['b', 'B'] {
            for width in [1, 4, 5] {
                let name = format!("period{count}");
                count += 1;
                let pattern = format!("{}'|'m'|'s'|'SSS", field.to_string().repeat(width));
                let compiled = date_parts(&pattern, &dates, &name, dates.locale);
                let formatter = crate::templates::render(
                    "formatters/date",
                    minijinja::context! { name, exported => false, parts => compiled.parts, tables => compiled.tables, periods => compiled.periods, clock => compiled.clock, digits => dates.digits, localize_result => compiled.localize_result },
                );
                for forbidden in [
                    "dayPeriods",
                    "dayPeriodRule",
                    "Intl.",
                    "resolveDayPeriod",
                    "totalMinutes",
                ] {
                    assert!(!formatter.contains(forbidden), "{locale}: {forbidden}");
                }
                for getter in [
                    "getUTCHours",
                    "getUTCMinutes",
                    "getUTCSeconds",
                    "getUTCMilliseconds",
                ] {
                    assert!(formatter.matches(getter).count() <= 1, "{locale}: {getter}");
                }
                script.push_str(&formatter);
                let symbol_width = match width {
                    4 => "wide",
                    5 => "narrow",
                    _ => "abbreviated",
                };
                let symbol =
                    |period| calendar.symbol(&format!("dayPeriods.format.{symbol_width}.{period}"));
                let mut general = Vec::new();
                let mut exact = Vec::new();
                for minute in 0..1440 {
                    let fallback = symbol(if minute < 720 { "am" } else { "pm" }).unwrap();
                    // Independent reference evaluation of the raw pinned rules, not the compiled plan.
                    let range = rules.iter().find(|rule| match (rule.from, rule.before) {
                        (Some(from), Some(before)) if from < before => {
                            from <= minute && minute < before
                        }
                        (Some(from), Some(before)) => minute >= from || minute < before,
                        _ => false,
                    });
                    let regular = if field == 'B' {
                        range.and_then(|rule| symbol(rule.name)).unwrap_or(fallback)
                    } else {
                        fallback
                    };
                    general.push(regular);
                    exact.push(
                        rules
                            .iter()
                            .find(|rule| {
                                rule.at == Some(minute) && matches!(rule.name, "noon" | "midnight")
                            })
                            .and_then(|rule| symbol(rule.name))
                            .unwrap_or(regular),
                    );
                }
                script.push_str(&format!(r#"
{{
  const general = {general:?}, exact = {exact:?};
  for (let minute = 0; minute < 1440; minute++) {{
    for (const offset of [0, 1, 1000, 59000]) {{
      const value = new Date(Date.UTC(2024, 0, 2) + minute * 60000 + offset);
      assert.equal({name}(value).split('|')[0], (offset === 0 ? exact : general)[minute], `{locale}/{field}/{width}/${{minute}}/${{offset}}`);
    }}
  }}
}}
"#));
            }
        }
        script.push_str("}\n");
    }
    script.push_str("console.log('ok');\n");
    assert_eq!(execute(&script), "ok");
}

#[test]
fn exact_periods_follow_displayed_fields_and_omit_unused_clock_reads() {
    for (pattern, value, expected) in [
        ("b", "2024-01-02T12:30:45.123Z", "noon"),
        ("b'|'m", "2024-01-02T12:30:45.123Z", "PM|30"),
        ("b'|'m", "2024-01-02T12:00:45.123Z", "noon|0"),
        ("b'|'m'|'s", "2024-01-02T12:00:01.123Z", "PM|0|1"),
        ("b'|'m'|'s", "2024-01-02T12:00:00.123Z", "noon|0|0"),
        ("b'|'m'|'s'|'SSS", "2024-01-02T12:00:00.001Z", "PM|0|0|001"),
        ("'m s S' B", "2024-01-02T12:30:45.123Z", "m s S noon"),
        ("B BBB'|'m", "2024-01-02T12:00:00Z", "noon noon|0"),
        (
            "b B b'|'m'|'s",
            "2024-01-02T12:00:01Z",
            "PM in the afternoon PM|0|1",
        ),
    ] {
        let dates = linguini_cldr::compiled_date_formatting("en").unwrap();
        let compiled = date_parts(pattern, &dates, "formatPeriod", dates.locale);
        let formatter = crate::templates::render(
            "formatters/date",
            minijinja::context! { name => "formatPeriod", exported => false, parts => compiled.parts, tables => compiled.tables, periods => compiled.periods, clock => compiled.clock, digits => dates.digits, localize_result => compiled.localize_result },
        );
        if pattern == "B BBB'|'m" {
            assert_eq!(formatter.matches("let dayPeriod").count(), 1);
        }
        if pattern == "b B b'|'m'|'s" {
            assert_eq!(formatter.matches("let dayPeriod").count(), 2);
            assert_eq!(formatter.matches("const exactTime").count(), 1);
        }
        if !pattern.contains('|') {
            for getter in ["getUTCMinutes", "getUTCSeconds", "getUTCMilliseconds"] {
                assert!(!formatter.contains(getter));
            }
        }
        assert_eq!(
            execute(&format!(
                "{formatter}{}console.log(formatPeriod({value:?}));",
                date_formatter_helpers(true)
            )),
            expected
        );
    }
}

#[test]
fn compiled_day_period_fixture_preserves_readable_checked_javascript() {
    let mut output = String::new();
    for (name, locale, pattern) in [
        ("formatFlexible", "en", "h:mm:ss.SSS B"),
        ("formatFixed", "ru", "HH:mm bbbb"),
        ("formatNarrow", "ar", "BBBBB"),
        ("formatYear", "en", "y yy yyyy G"),
        ("formatLocalized", "ar-EG", "yyyy MM dd HH:mm:ss.SSS"),
    ] {
        let dates = linguini_cldr::compiled_date_formatting(locale).unwrap();
        let compiled = date_parts(pattern, &dates, name, dates.locale);
        output.push_str(&crate::templates::render(
            "formatters/date",
            minijinja::context! { name, exported => true, parts => compiled.parts, tables => compiled.tables, periods => compiled.periods, clock => compiled.clock, digits => dates.digits, localize_result => compiled.localize_result },
        ));
    }
    output.push_str(&date_formatter_helpers(true));
    output.push_str(&digit_formatter_helper(
        linguini_cldr::compiled_date_formatting("ar-EG")
            .unwrap()
            .digits,
    ));
    let snapshot = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/fixtures/golden/snapshots/js-date/date.js");
    if std::env::var_os("LINGUINI_UPDATE_SNAPSHOTS").is_some() {
        std::fs::write(&snapshot, &output).unwrap();
    }
    assert_eq!(output, std::fs::read_to_string(snapshot).unwrap());
}

#[test]
fn date_validation_allocates_only_returned_dates_and_preserves_calendar_and_zone_semantics() {
    let helpers = date_formatter_helpers(false);
    let script = r#"
import assert from 'node:assert/strict';
const NativeDate = Date;
let constructions = 0;
globalThis.Date = new Proxy(NativeDate, {
  construct(target, args, receiver) {
    constructions++;
    return Reflect.construct(target, args, receiver);
  },
});
const invalid = {name: 'RangeError', message: 'Linguini: invalid date value'};
function countedDate(value) {
  const nativeExec = RegExp.prototype.exec;
  let patterns = 0;
  RegExp.prototype.exec = function(text) {
    patterns++;
    return nativeExec.call(this, text);
  };
  try {
    return coerceDate(value);
  } finally {
    RegExp.prototype.exec = nativeExec;
    assert.equal(patterns, typeof value === 'string' ? 1 : 0, 'one ISO parse, no non-string regex');
  }
}
function check(input, expected, count = 1) {
  constructions = 0;
  assert.equal(countedDate(input).toISOString(), expected, String(input));
  assert.equal(constructions, count, String(input));
}
for (const zone of ['UTC', 'America/Los_Angeles', 'Asia/Kolkata']) {
  process.env.TZ = zone;
  for (const [input, expected] of [
    ['0000-02-29', '0000-02-29T00:00:00.000Z'],
    ['0099-01-02T13:04:05', '0099-01-02T13:04:05.000Z'],
    ['1900-02-28', '1900-02-28T00:00:00.000Z'],
    ['2000-02-29T24:00:00', '2000-03-01T00:00:00.000Z'],
    ['2024-02-29T13:04:05.6789Z', '2024-02-29T13:04:05.678Z'],
    ['2024-01-01T00:30+01:00', '2023-12-31T23:30:00.000Z'],
    ['2024-12-31T23:30-01:00', '2025-01-01T00:30:00.000Z'],
    ['9999-12-31', '9999-12-31T00:00:00.000Z'],
    ['-000001-01-02', '-000001-01-02T00:00:00.000Z'],
    ['+000000-02-29', '0000-02-29T00:00:00.000Z'],
    ['+000099-01-02T13:04', '0099-01-02T13:04:00.000Z'],
    ['+010000-01-01', '+010000-01-01T00:00:00.000Z'],
    ['-000400-02-29T24:00', '-000400-03-01T00:00:00.000Z'],
    ['-271821-04-20', '-271821-04-20T00:00:00.000Z'],
    ['+275760-09-13', '+275760-09-13T00:00:00.000Z'],
    ['-271821-04-19T23:00-01:00', '-271821-04-20T00:00:00.000Z'],
    ['+275760-09-13T01:00+01:00', '+275760-09-13T00:00:00.000Z'],
  ]) check(input, expected);
  for (const date of ['0001-02-29', '1900-02-29', '2100-02-29', '2024-02-30', '2024-04-31', '2024-00-01', '2024-13-01', '2024-01-00', '2024-01-32', '-000100-02-29', '+000000-02-30', '+010000-04-31']) {
    for (const suffix of ['', 'T12:00:00Z', 'T12:00+01:00', 'T12:00']) {
      constructions = 0;
      assert.throws(() => countedDate(date + suffix), invalid, date + suffix);
      assert.equal(constructions, 0, 'invalid calendar fields need no Date');
    }
  }
}
for (let year = 0; year <= 9999; year++) {
  const text = String(year).padStart(4, '0') + '-02-29';
  const oracle = new NativeDate(0);
  oracle.setUTCFullYear(year, 1, 29);
  constructions = 0;
  if (oracle.getUTCMonth() === 1) {
    assert.equal(countedDate(text).getTime(), oracle.getTime(), text);
    assert.equal(constructions, 1);
  } else {
    assert.throws(() => countedDate(text), invalid, text);
    assert.equal(constructions, 0);
  }
}
for (const input of ['2024-01-01T25:00Z', '2024-01-01T12:60Z', '2024-01-01T12:00:60Z', '2024-01-01T24:01Z', '2024-01-01T12:00+24:00', '-271821-04-19', '+275760-09-14', '-271821-04-19T23:59:59.999Z', '+275760-09-13T00:00:00.001Z', '-999999-01-01', '+999999-01-01']) {
  constructions = 0;
  assert.throws(() => countedDate(input), invalid, input);
  assert.equal(constructions, 1);
}
for (const input of ['', 'invalid', '2024-1-01', '2024-01-01junk', ' 2024-01-01', '2024-01-01 ', '-000000-01-01', '-000000-01-01T00:00Z', '+10000-01-01', '10000-01-01', '+0010000-01-01', '+00x000-01-01']) {
  constructions = 0;
  assert.throws(() => countedDate(input), invalid, input);
  assert.equal(constructions, 0);
}
check(0, '1970-01-01T00:00:00.000Z');
check(-1, '1969-12-31T23:59:59.999Z');
for (const input of [NaN, Infinity, -Infinity]) {
  constructions = 0;
  assert.throws(() => countedDate(input), invalid);
  assert.equal(constructions, 1);
}
const supplied = new NativeDate('2024-01-02T03:04:05Z');
const observations = [];
supplied.getTime = () => { observations.push('getTime'); return NativeDate.prototype.getTime.call(supplied); };
for (const getter of ['getUTCFullYear', 'getUTCMonth', 'getUTCDate']) {
  supplied[getter] = () => { throw Error('supplied Date must not be calendar-validated'); };
}
constructions = 0;
assert.equal(countedDate(supplied), supplied);
assert.deepEqual(observations, ['getTime']);
assert.equal(constructions, 0);
const failure = new Error('custom date failure');
supplied.getTime = () => { throw failure; };
assert.throws(() => countedDate(supplied), error => error === failure);
console.log('ok');
"#;
    assert_eq!(execute(&format!("{helpers}{script}")), "ok");
}

#[test]
fn generated_date_runtime_rejects_invalid_values() {
    let emitted = formatter_data_declaration("en", &[request(IrFormatterKind::Date, &[])], false);

    assert!(emitted.contains("function coerceDate(value)"));
    assert!(!emitted.contains("createUTCDate"));
    assert!(emitted.contains("date = new Date(fields[4] ? value : `${value}Z`);"));
    assert!(emitted.contains("date.setUTCFullYear(year, month - 1, day);"));
    assert!(emitted.contains("function validateDateFields(year, month, day)"));
    assert!(!emitted.contains("date.getUTCFullYear() !== year"));
    assert!(emitted.contains("if (!Number.isFinite(date.getTime()))"));
    assert_eq!(
        emitted
            .matches("throw new RangeError(\"Linguini: invalid date value\");")
            .count(),
        1
    );
}

#[test]
fn public_full_date_requests_render_standalone_weekdays_instead_of_a_zone_placeholder() {
    for (locale, expected) in [
        ("fi", "tiistai 19. toukokuuta 2026"),
        ("smn", "majebargâ, vyesimáánu 19. 2026"),
    ] {
        let formatter = request(IrFormatterKind::Date, &[("style", "full")]);
        let binding = formatter_binding(&formatter);
        let emitted = formatter_data_declaration(locale, &[formatter], false);
        assert!(
            !emitted.contains("\"UTC\""),
            "weekday compiled as UTC: {emitted}"
        );
        assert!(!emitted.contains("Intl."));
        assert_eq!(
            execute(&format!(
                "{emitted}console.log({binding}('2026-05-19T01:00:00Z'));"
            )),
            expected
        );
    }
}

#[test]
fn utc_zone_names_are_selected_from_pinned_cldr_and_folded_into_generated_literals() {
    for (locale, long) in [
        ("en", "Coordinated Universal Time"),
        ("fr", "temps universel coordonné"),
        ("ru", "Всемирное координированное время"),
        ("ar", "التوقيت العالمي المنسق"),
        ("hi", "समन्वित वैश्विक समय"),
        ("ja", "協定世界時"),
        ("zh", "协调世界时"),
        ("aa", "GMT"),
    ] {
        let dates = linguini_cldr::compiled_date_formatting(locale).unwrap();
        let compiled = date_parts("z zz zzz zzzz", &dates, "formatZone", locale);
        assert!(compiled.tables.is_empty());
        assert!(!compiled.helpers.padding);
        assert!(!compiled.helpers.digits);
        let formatter = crate::templates::render(
            "formatters/date",
            minijinja::context! {
                name => "formatZone", exported => false, parts => compiled.parts,
                tables => compiled.tables, periods => compiled.periods, clock => compiled.clock,
                digits => dates.digits, localize_result => compiled.localize_result,
            },
        );
        assert!(
            !formatter.contains("getUTC"),
            "a constant UTC zone must not read date fields"
        );
        for unused in ["zzzz", "gmtFormat", "hourFormat", "timeZoneNames", "Intl."] {
            assert!(!formatter.contains(unused), "{locale}: {unused}");
        }
        let source = format!("{formatter}{}", date_formatter_helpers(false));
        assert_eq!(execute(&format!("{source}Intl.DateTimeFormat = () => {{ throw Error('host formatting used'); }}; console.log(formatZone('2026-05-19T01:00:00Z'));")), format!("UTC UTC UTC {long}"));
        let requests = [
            request(IrFormatterKind::Date, &[("time_style", "full")]),
            request(IrFormatterKind::Date, &[("time_style", "long")]),
        ];
        let full = formatter_binding(&requests[0]);
        let short = formatter_binding(&requests[1]);
        let source = formatter_data_declaration(locale, &requests, false);
        let position = if locale == "zh" {
            "startsWith"
        } else {
            "endsWith"
        };
        assert_eq!(execute(&format!("{source}console.log(JSON.stringify([{full}('2026-05-19T01:00:00Z').{position}({}), {short}('2026-05-19T01:00:00Z').{position}('UTC')]));", crate::ecmascript::string_literal(long))), "[true,true]", "{locale}");
    }
}

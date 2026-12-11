// Full patterns and expected results for the compiler, native preview, and ECMAScript.
use linguini_cldr::{
    NumberAffix, NumberAffixPart::*, NumberPadding, NumberPaddingPosition, NumberPattern,
};
use linguini_codegen::NumberFormatPlan;

type Case = (NumberFormatPlan, &'static [(&'static str, &'static str)]);

pub fn cases() -> Vec<Case> {
    let mut cases: Vec<Case> = Vec::new();
    let numbers = linguini_cldr::compiled_number_formatting("en").unwrap();
    let mut pattern = numbers.decimal_pattern;
    pattern.positive.suffix = NumberAffix::Parts(&[Literal(" "), CurrencyName]);
    pattern.positive.primary_group_size = None;
    pattern.positive.secondary_group_size = None;
    pattern.positive.max_fraction_digits = 0;
    pattern.negative = None;
    let compile = |locale, pattern: &NumberPattern| {
        let data = linguini_cldr::compiled_number_formatting(locale).unwrap();
        NumberFormatPlan::new_with_currency_code(pattern, Some("$"), "USD", &data, None).unwrap()
    };
    // ICU 78.3, tests/support/number-style-oracle.cpp, 0 ¤¤¤ at fixed precision.
    cases.push((
        compile("en", &pattern),
        &[
            ("0.99", "1 US dollar"),
            ("1.5", "2 US dollars"),
            ("-1", "-1 US dollar"),
        ],
    ));
    cases.push((
        compile("ru", &pattern),
        &[
            ("21", "21 доллар США"),
            ("22", "22 доллара США"),
            ("-25", "-25 долларов США"),
        ],
    ));
    let mut fixed = pattern;
    fixed.positive.min_fraction_digits = 2;
    fixed.positive.max_fraction_digits = 2;
    cases.push((compile("en", &fixed), &[("1", "1.00 US dollars")]));
    cases.push((compile("ru", &fixed), &[("21", "21,00 доллара США")]));
    let mut mixed = pattern;
    mixed.positive.prefix =
        NumberAffix::Parts(&[CurrencyName, Literal(" / "), CurrencyCode, Literal(" ")]);
    mixed.positive.suffix = NumberAffix::Literal("");
    mixed.negative = Some(linguini_cldr::NumberPatternPart {
        prefix: NumberAffix::Parts(&[Literal("["), CurrencyCode, Literal("-")]),
        suffix: NumberAffix::Parts(&[Literal(" "), CurrencyName, Literal("]")]),
        ..mixed.positive
    });
    cases.push((
        compile("en", &mixed),
        &[("1", "US dollar / USD 1"), ("-2", "[USD-2 US dollars]")],
    ));
    // Variable precision and padding use the selected form's visible digits and scalar width.
    let mut variable = pattern;
    variable.positive.max_fraction_digits = 2;
    cases.push((
        compile("en", &variable),
        &[("1.001", "1 US dollar"), ("1.009", "1.01 US dollars")],
    ));
    let mut scientific = pattern;
    scientific.positive.exponent_digits = Some(1);
    scientific.positive.max_integer_digits = Some(1);
    cases.push((
        compile("en", &scientific),
        &[
            ("1", "1E0 US dollar"),
            ("10", "1E1 US dollars"),
            ("0.1", "1E-1 US dollars"),
            ("9.99", "1E1 US dollars"),
        ],
    ));
    scientific.positive.min_fraction_digits = 2;
    scientific.positive.max_fraction_digits = 2;
    cases.push((
        compile("ru", &scientific),
        &[
            ("10", "1,00E1 доллара США"),
            ("101", "1,01E2 доллар США"),
            ("120", "1,20E2 долларов США"),
            ("0.01", "1,00E-2 доллара США"),
        ],
    ));
    scientific.positive.min_integer_digits = 0;
    scientific.positive.min_fraction_digits = 0;
    scientific.positive.max_fraction_digits = 0;
    cases.push((
        compile("en", &scientific),
        &[("1", "1E0 US dollar"), ("102", "1.02E2 US dollars")],
    ));
    for (position, samples) in [
        (
            NumberPaddingPosition::BeforePrefix,
            &[("1", "...1 US dollar"), ("-2", ".-2 US dollars")][..],
        ),
        (
            NumberPaddingPosition::AfterPrefix,
            &[("1", "...1 US dollar"), ("-2", "-.2 US dollars")][..],
        ),
        (
            NumberPaddingPosition::BeforeSuffix,
            &[("1", "1... US dollar"), ("-2", "-2. US dollars")][..],
        ),
        (
            NumberPaddingPosition::AfterSuffix,
            &[("1", "1 US dollar..."), ("-2", "-2 US dollars.")][..],
        ),
    ] {
        pattern.positive.padding = Some(NumberPadding {
            character: '.',
            width: 14,
            position,
        });
        cases.push((compile("en", &pattern), samples));
    }
    cases
}

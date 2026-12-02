//! Select the numeric result and its affix/padding order before rendering JavaScript.

use linguini_cldr::NumberPaddingPosition;
use linguini_codegen::{NumberFormatPlan, NumberPrecisionPlan};
use minijinja::{context, Value};

pub(super) fn layout(plan: &NumberFormatPlan, padding: Option<NumberPaddingPosition>) -> Value {
    let fraction_empty = plan.precision() == NumberPrecisionPlan::Fraction
        && plan.max_fraction_digits == 0
        && plan.minimum_significant_digits().is_none();
    let localize = plan.digits != "0123456789";
    let scientific = plan.scientific.is_some();
    let inline_decimal = fraction_empty
        && plan.decimal_separator_always
        && !localize
        && !scientific
        && padding.is_none();
    let formatted =
        if fraction_empty && !scientific && (!plan.decimal_separator_always || inline_decimal) {
            "integer"
        } else {
            "formatted"
        };
    let numeric = if localize { "localized" } else { formatted };
    let body = if scientific { "scientific" } else { numeric };

    let has_prefix = !plan.affixes.prefix.is_empty() || !plan.affixes.negative_prefix.is_empty();
    let has_suffix = !plan.affixes.suffix.is_empty() || !plan.affixes.negative_suffix.is_empty();
    let prefix = has_prefix.then_some("prefix");
    let suffix = has_suffix.then_some("suffix");
    let body = Some(body);
    let pad = Some("padding");
    let separator = inline_decimal.then(|| crate::ecmascript::string_literal(plan.decimal_symbol));
    let parts = match padding {
        None => [prefix, body, separator.as_deref(), suffix],
        Some(NumberPaddingPosition::BeforePrefix) => [pad, prefix, body, suffix],
        Some(NumberPaddingPosition::AfterPrefix) => [prefix, pad, body, suffix],
        Some(NumberPaddingPosition::BeforeSuffix) => [prefix, body, pad, suffix],
        Some(NumberPaddingPosition::AfterSuffix) => [prefix, body, suffix, pad],
    };
    let values: Vec<_> = parts.into_iter().flatten().collect();
    context! {
        fraction_empty, inline_decimal, localize, formatted, numeric, has_prefix,
        expression => crate::templates::ExpressionFragment::Concat.render(context! { values }),
    }
}

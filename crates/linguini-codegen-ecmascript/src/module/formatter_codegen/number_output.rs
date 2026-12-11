//! Select the numeric result and its affix/padding order before rendering JavaScript.

use linguini_cldr::NumberPaddingPosition;
use linguini_codegen::{NumberFormatPlan, NumberPrecisionPlan};
use minijinja::{context, Value};

pub(super) fn layout(
    plan: &NumberFormatPlan,
    padding: Option<NumberPaddingPosition>,
    fixed_significant_zero: Option<&str>,
    scaled_integer: Option<&str>,
) -> Value {
    use crate::templates::integer;
    let integer = if let Some(helper) = scaled_integer {
        integer::scaled(helper, plan.min_integer_digits)
    } else {
        let source = if plan.precision() == NumberPrecisionPlan::Unlimited {
            "mantissa"
        } else {
            "rounded"
        };
        if plan.can_omit_integer_zero() {
            integer::optional(source)
        } else {
            integer::digits(source, plan.min_integer_digits)
        }
    };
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
    let body = Some(if scientific { "scientific" } else { numeric });
    let rounding_input = if scientific { "mantissa" } else { "decimal" };
    let fraction = (!fraction_empty)
        .then(|| fraction_expression(plan, fixed_significant_zero, rounding_input));

    let has_prefix = !plan.affixes.prefix.is_empty() || !plan.affixes.negative_prefix.is_empty();
    let has_suffix = !plan.affixes.suffix.is_empty() || !plan.affixes.negative_suffix.is_empty();
    let prefix = has_prefix.then_some("prefix");
    let suffix = has_suffix.then_some("suffix");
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
        integer, fraction, rounding_input, inline_decimal, localize, formatted, numeric, has_prefix,
        significant_padding => plan.minimum_significant_digits().is_some() && fixed_significant_zero.is_none(),
        expression => crate::templates::ExpressionFragment::Concat.render(context! { values }),
    }
}

fn fraction_expression(plan: &NumberFormatPlan, fixed_zero: Option<&str>, input: &str) -> String {
    use crate::templates::fraction;
    let minimum = plan.minimum_fraction_digits();
    // Unit rounding can return its input, whose trailing zeros have already been stripped.
    let reuse_input = plan.compact.is_none()
        && plan.precision() == NumberPrecisionPlan::Fraction
        && plan.rounding.is_unit_increment();
    match (plan.precision(), fixed_zero) {
        (NumberPrecisionPlan::Unlimited, _) => fraction::unlimited(),
        (NumberPrecisionPlan::Significant { maximum, .. }, Some(zero)) => {
            // An engineering carry can use another integer digit at the same exponent.
            let engineering = plan
                .scientific
                .as_ref()
                .is_some_and(|s| s.exponent_step > 1);
            fraction::fixed_significant(zero, maximum, engineering)
        }
        (NumberPrecisionPlan::Fraction, _) if minimum == plan.max_fraction_digits => {
            fraction::fixed_fraction(minimum, reuse_input && minimum > 0)
        }
        (NumberPrecisionPlan::Fraction | NumberPrecisionPlan::Significant { .. }, _) => {
            if minimum == 0 {
                fraction::trim(input, reuse_input)
            } else {
                fraction::trim_after(minimum, input, reuse_input)
            }
        }
    }
}

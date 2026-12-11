use super::{
    localize_amount, missing_cldr_data, round_fraction, shift_decimal, DecimalParts, RenderError,
    RoundingQuantum,
};
use crate::project::test_data::render::{
    exact_plural_relation_matches, exact_plural_rule_matches, ExactPluralOperands,
};
use linguini_codegen::{CompactDecimalPlan, CompactForm, CompactTierPlan, NumberFormatPlan};

pub(super) fn format(
    decimal: DecimalParts,
    plan: &NumberFormatPlan,
    compact: &CompactDecimalPlan,
    locale: &str,
) -> Result<String, RenderError> {
    let divisor = compact
        .tier(decimal.integer.len() - 1)
        .map_or(0, |tier| tier.divisor_exponent);
    let mut rounded = if divisor == 0 {
        decimal
    } else {
        shift_decimal(&decimal, -i32::from(divisor))
    };
    let fraction_digits = if rounded.integer == "0" {
        rounded
            .fraction
            .bytes()
            .position(|byte| byte != b'0')
            .map_or(0, |index| index + 2)
    } else {
        2_usize.saturating_sub(rounded.integer.len())
    };
    round_fraction(
        &mut rounded.integer,
        &mut rounded.fraction,
        fraction_digits,
        RoundingQuantum::Small(1),
    );
    let tier = compact.tier(usize::from(divisor) + rounded.integer.len() - 1);
    let next_divisor = tier.map_or(0, |tier| tier.divisor_exponent);
    if next_divisor != divisor {
        rounded = shift_decimal(&rounded, i32::from(divisor) - i32::from(next_divisor));
    }
    rounded
        .fraction
        .truncate(rounded.fraction.trim_end_matches('0').len());
    let affixes = match tier.map_or(&CompactForm::Standard, |tier| select(tier, &rounded)) {
        CompactForm::Literal { positive, negative } => {
            return Ok(if rounded.negative {
                *negative
            } else {
                *positive
            }
            .to_owned());
        }
        CompactForm::Scaled(form) => form,
        CompactForm::Standard => &plan.affixes,
    };
    let (prefix, suffix) = if rounded.negative {
        (&affixes.negative_prefix, &affixes.negative_suffix)
    } else {
        (&affixes.prefix, &affixes.suffix)
    };
    let digits = linguini_codegen::decimal_digit_symbols(plan.digits)
        .ok_or_else(|| missing_cldr_data("numeric symbols", locale))?;
    let numeric = localize_amount(&rounded, plan, &digits);
    Ok(format!("{prefix}{numeric}{suffix}"))
}

fn select<'a>(tier: &'a CompactTierPlan, rounded: &DecimalParts) -> &'a CompactForm {
    if !rounded.negative && rounded.integer == "1" && rounded.fraction.is_empty() {
        if let Some(exact_one) = &tier.exact_one {
            return exact_one;
        }
    }
    if let Some(plural) = &tier.plural {
        let operands = ExactPluralOperands::from_decimal_parts(
            rounded.integer.clone(),
            rounded.fraction.clone(),
            usize::from(tier.divisor_exponent),
        );
        if plural
            .guards
            .iter()
            .all(|guard| exact_plural_relation_matches(guard, &operands))
        {
            if let Some(pattern) = plural.branches.iter().find_map(|(rule, pattern)| {
                exact_plural_rule_matches(rule, &operands).then_some(pattern)
            }) {
                return pattern;
            }
        }
    }
    &tier.fallback
}

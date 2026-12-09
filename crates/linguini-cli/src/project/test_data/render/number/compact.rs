use super::{
    localize_amount, missing_cldr_data, round_fraction, shift_decimal, DecimalParts, RenderError,
    RoundingQuantum,
};
use crate::project::test_data::render::{
    exact_plural_relation_matches, exact_plural_rule_matches, ExactPluralOperands,
};
use linguini_cldr::CompactPattern;
use linguini_codegen::{CompactDecimalPlan, CompactTierPlan, NumberFormatPlan};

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
    let pattern = tier.map_or(CompactPattern::Decimal, |tier| select(tier, &rounded));
    let negative = rounded.negative;
    let (prefix, suffix) = match pattern {
        CompactPattern::Literal {
            positive,
            negative: negative_word,
        } => {
            return Ok(if negative { negative_word } else { positive }.to_owned());
        }
        CompactPattern::Scaled {
            prefix,
            suffix,
            negative_prefix,
            negative_suffix,
        } => {
            if negative {
                (negative_prefix, negative_suffix)
            } else {
                (prefix, suffix)
            }
        }
        CompactPattern::Decimal => {
            if negative {
                (
                    plan.affixes.negative_prefix.as_str(),
                    plan.affixes.negative_suffix.as_str(),
                )
            } else {
                (plan.affixes.prefix.as_str(), plan.affixes.suffix.as_str())
            }
        }
    };
    let digits = linguini_codegen::decimal_digit_symbols(plan.digits)
        .ok_or_else(|| missing_cldr_data("numeric symbols", locale))?;
    let numeric = localize_amount(&rounded, plan, &digits);
    Ok(format!("{prefix}{numeric}{suffix}"))
}

fn select(tier: &CompactTierPlan, rounded: &DecimalParts) -> CompactPattern {
    if !rounded.negative && rounded.integer == "1" && rounded.fraction.is_empty() {
        if let Some(exact_one) = tier.exact_one {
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
                exact_plural_rule_matches(rule, &operands).then_some(*pattern)
            }) {
                return pattern;
            }
        }
    }
    tier.fallback
}

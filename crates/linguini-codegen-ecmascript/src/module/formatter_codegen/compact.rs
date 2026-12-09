use linguini_cldr::CompactPattern;
use linguini_codegen::{CompactDecimalPlan, NumberAffixPlan};
use minijinja::{context, Value};

pub(super) fn project(plan: &CompactDecimalPlan, decimal: &NumberAffixPlan) -> Value {
    let mut previous = 0;
    let dividers: Vec<_> = plan
        .tiers
        .iter()
        .filter_map(|tier| {
            let divisor = tier.divisor_exponent;
            if divisor == previous {
                return None;
            }
            previous = divisor;
            Some(context! { magnitude => tier.magnitude, divisor })
        })
        .collect();
    let decimal = context! {
        prefix => &decimal.prefix, suffix => &decimal.suffix,
        negative_prefix => &decimal.negative_prefix, negative_suffix => &decimal.negative_suffix,
    };
    let pattern = |form: &CompactPattern| match *form {
        CompactPattern::Decimal => decimal.clone(),
        CompactPattern::Literal { positive, negative } => {
            context! { literal => positive, negative }
        }
        CompactPattern::Scaled {
            prefix,
            suffix,
            negative_prefix,
            negative_suffix,
        } => {
            context! { prefix, suffix, negative_prefix, negative_suffix }
        }
    };
    let tiers: Vec<_> = plan
        .tiers
        .iter()
        .map(|tier| {
            let (guards, branches) = tier
                .plural
                .as_ref()
                .map(|plural| crate::plural::rounded_selection(plural, pattern))
                .unwrap_or_default();
            context! {
                magnitude => tier.magnitude, exact => tier.exact_one.as_ref().map(pattern),
                fallback => pattern(&tier.fallback), guards, branches,
            }
        })
        .collect();
    context! { dividers, tiers, fallback => decimal }
}

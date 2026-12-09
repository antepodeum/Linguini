use linguini_cldr::CompactPattern;
use linguini_codegen::{CompactDecimalPlan, NumberAffixPlan};
use minijinja::{context, Value};
use std::collections::btree_map::Entry;
use std::collections::BTreeMap;

fn divisor_changes(plan: &CompactDecimalPlan) -> impl Iterator<Item = (u8, u8)> + '_ {
    let mut previous = 0;
    plan.tiers.iter().filter_map(move |tier| {
        let divisor = tier.divisor_exponent;
        if divisor == previous {
            return None;
        }
        previous = divisor;
        Some((tier.magnitude, divisor))
    })
}

pub(super) fn reuse_divisor<'a>(
    plan: Option<&CompactDecimalPlan>,
    bindings: &'a mut BTreeMap<Vec<(u8, u8)>, String>,
    formatter: &str,
) -> Option<&'a str> {
    let dividers: Vec<_> = divisor_changes(plan?).collect();
    if dividers.is_empty() {
        return None;
    }
    match bindings.entry(dividers) {
        Entry::Occupied(entry) => Some(entry.into_mut()),
        Entry::Vacant(entry) => {
            entry.insert(format!("{formatter}Divisor"));
            None
        }
    }
}

pub(super) fn project(plan: &CompactDecimalPlan, decimal: &NumberAffixPlan) -> Value {
    let dividers: Vec<_> = divisor_changes(plan)
        .map(|(magnitude, divisor)| context! { magnitude, divisor })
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

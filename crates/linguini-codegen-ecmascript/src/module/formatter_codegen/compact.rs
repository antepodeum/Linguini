use linguini_codegen::{CompactDecimalPlan, CompactForm, NumberAffixPlan};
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
    let affixes = |form: &NumberAffixPlan| super::number::affix_context(form, None);
    let decimal = affixes(decimal);
    let pattern = |form: &CompactForm| match form {
        CompactForm::Standard => decimal.clone(),
        CompactForm::Literal { positive, negative } => context! { literal => positive, negative },
        CompactForm::Scaled(form) => affixes(form),
    };
    let tiers: Vec<_> = plan
        .tiers
        .iter()
        .map(|tier| {
            let (guards, branches) = tier
                .plural
                .as_ref()
                .map(|plural| {
                    crate::plural::rounded_selection(
                        plural,
                        crate::plural::OperandSource::Rounded,
                        pattern,
                    )
                })
                .unwrap_or_default();
            context! {
                magnitude => tier.magnitude, exact => tier.exact_one.as_ref().map(pattern),
                fallback => pattern(&tier.fallback), guards, branches,
            }
        })
        .collect();
    context! { dividers, tiers, fallback => decimal }
}

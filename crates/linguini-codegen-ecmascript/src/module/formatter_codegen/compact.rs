use linguini_codegen::{CompactDecimalPlan, CompactForm, DecimalPluralBranches, NumberAffixPlan};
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

fn append_suffix<'a>(
    choices: &mut Vec<(u8, &'a str)>,
    magnitude: u8,
    form: &'a CompactForm,
    decimal: &NumberAffixPlan,
) -> Option<()> {
    let CompactForm::Scaled(affix) = form else {
        return None;
    };
    if affix.prefix != decimal.prefix
        || affix.negative_prefix != decimal.negative_prefix
        || affix.suffix != affix.negative_suffix
    {
        return None;
    }
    if choices.last().is_none_or(|&(_, text)| text != affix.suffix) {
        choices.push((magnitude, &affix.suffix));
    }
    Some(())
}

fn suffix_context(choices: &[(u8, &str)]) -> Value {
    choices
        .iter()
        .map(|&(magnitude, text)| context! { magnitude, text })
        .collect()
}

// A table with one decision and a common signed amount needs only the suffix
// for each magnitude. Mixed tables keep their original scale-first dispatch.
fn shared_suffixes(plan: &CompactDecimalPlan, decimal: &NumberAffixPlan) -> Option<Value> {
    let first = plan.tiers.first()?;
    let selection = first.plural.as_ref()?;
    if plan.tiers.len() < 2 || selection.guards.len() > 1 {
        return None;
    }
    let mut suffixes = DecimalPluralBranches {
        guards: selection.guards.clone(),
        branches: selection
            .branches
            .iter()
            .map(|(rule, _)| (rule.clone(), Vec::new()))
            .collect(),
    };
    let mut fallback = Vec::new();
    for tier in &plan.tiers {
        // Compare projected rules: the compact exponent may change the predicate.
        let plural = tier.plural.as_ref()?;
        if tier.exact_one.is_some()
            || plural.guards != selection.guards
            || plural.branches.len() != suffixes.branches.len()
        {
            return None;
        }
        append_suffix(&mut fallback, tier.magnitude, &tier.fallback, decimal)?;
        for ((rule, choices), (other, form)) in suffixes.branches.iter_mut().zip(&plural.branches) {
            if rule != other {
                return None;
            }
            append_suffix(choices, tier.magnitude, form, decimal)?;
        }
    }
    let (guards, branches) = crate::plural::rounded_selection(
        &suffixes,
        crate::plural::OperandSource::Rounded,
        |choices| suffix_context(choices),
    );
    Some(
        context! { magnitude => first.magnitude, guard => guards.first(), branches, fallback => suffix_context(&fallback) },
    )
}

pub(super) fn project(plan: &CompactDecimalPlan, decimal: &NumberAffixPlan) -> Value {
    let dividers: Vec<_> = divisor_changes(plan)
        .map(|(magnitude, divisor)| context! { magnitude, divisor })
        .collect();
    let affixes = |form: &NumberAffixPlan| super::number::affix_context(form, None);
    if let Some(shared) = shared_suffixes(plan, decimal) {
        return context! {
            dividers, shared, has_tiers => true,
            template => "formatters/compact_suffixes", fallback => affixes(decimal)
        };
    }
    // Exact one is guarded by a positive sign check in the generated code.
    let exact_one = |form: &CompactForm| {
        let affix = match form {
            CompactForm::Literal { positive, .. } => {
                return context! { literal => positive, negative => positive }
            }
            CompactForm::Standard => decimal,
            CompactForm::Scaled(form) => form,
        };
        context! {
            prefix => &affix.prefix, negative_prefix => &affix.prefix,
            suffix => &affix.suffix, negative_suffix => &affix.suffix, padding => None::<Value>,
        }
    };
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
                magnitude => tier.magnitude, exact => tier.exact_one.as_ref().map(exact_one),
                fallback => pattern(&tier.fallback), guards, branches,
            }
        })
        .collect();
    context! {
        dividers, has_tiers => !tiers.is_empty(), tiers,
        template => "formatters/compact_forms", fallback => decimal
    }
}

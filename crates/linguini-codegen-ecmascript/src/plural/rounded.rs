//! Lower decisions directly from formatter-owned decimal digits.

use super::{operands::Bindings, predicate, relation_test, take_moduli, NumericOperands};
use linguini_codegen::{
    CurrencyAffixSelection, DecimalPluralBranches, NumberAffixPlan, PluralRequirements,
};
use minijinja::{context, Value};

pub(crate) fn rounded_affix_selection(
    selection: &CurrencyAffixSelection,
    fallback: &NumberAffixPlan,
) -> Value {
    let (guards, branches) = rounded_selection(selection, affix_context);
    context! { guards, branches, fallback => affix_context(fallback) }
}

pub(crate) fn rounded_selection<T>(
    selection: &DecimalPluralBranches<T>,
    context_for: impl Fn(&T) -> Value,
) -> (Vec<Value>, Vec<Value>) {
    let all = PluralRequirements::for_relations(selection.guards.iter().chain(
        selection.branches.iter().flat_map(|(rule, _)| {
            rule.conditions
                .iter()
                .flat_map(|condition| &condition.relations)
        }),
    ));
    let tail_digits = all.integer_tail_digits();
    let numbers = NumericOperands::for_requirements(&all);
    let mut bindings = Bindings::new(tail_digits, numbers, false, true);
    let mut defined_moduli = Vec::new();
    let mut project = |requirements: PluralRequirements| {
        let operands = bindings.emit(&requirements, false);
        let moduli = take_moduli(&requirements, tail_digits, numbers, &mut defined_moduli);
        (operands, moduli)
    };
    let guards: Vec<_> = selection
        .guards
        .iter()
        .map(|relation| {
            let (operands, moduli) = project(PluralRequirements::for_relations([relation]));
            let test = relation_test(relation, tail_digits, numbers, true).source;
            context! { operands, moduli, test }
        })
        .collect();
    let branches: Vec<_> = selection
        .branches
        .iter()
        .map(|(rule, affix)| {
            let (operands, moduli) = project(PluralRequirements::for_relations(
                rule.conditions
                    .iter()
                    .flat_map(|condition| &condition.relations),
            ));
            let test = predicate::rule(rule, |relation| {
                relation_test(relation, tail_digits, numbers, false)
            });
            context! { operands, moduli, test, affix => context_for(affix) }
        })
        .collect();
    (guards, branches)
}

fn affix_context(affix: &NumberAffixPlan) -> Value {
    context! {
        prefix => &affix.prefix, negative_prefix => &affix.negative_prefix,
        suffix => &affix.suffix, negative_suffix => &affix.negative_suffix,
    }
}

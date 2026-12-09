use linguini_cldr::{
    CardinalCategory, Condition, Operand, PluralOperands, PluralRule, PluralRules, Relation,
};
use std::collections::BTreeMap;

use super::PluralDecisionPlan;
use crate::PluralCategoryDemand;

/// Ordered decimal decisions after statically known operands and results are folded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecimalPluralBranches<T> {
    pub guards: Vec<Relation>,
    pub branches: Vec<(PluralRule, T)>,
}

pub(crate) fn project_decimal_plural<T: Clone + Eq>(
    rules: Option<&PluralRules>,
    fraction_digits: Option<u8>,
    compact_exponent: u8,
    mut result: impl FnMut(CardinalCategory) -> T,
) -> Option<(T, Option<DecimalPluralBranches<T>>)> {
    let mut fallback = result(CardinalCategory::Other);
    let Some(rules) = rules else {
        return Some((fallback, None));
    };
    let mut projected = PluralRules {
        categories: Vec::new(),
        locale: rules.locale.clone(),
    };
    let mut alternatives = BTreeMap::new();
    for mut category in rules.categories.iter().cloned() {
        let count = CardinalCategory::parse(&category.category)?;
        if count == CardinalCategory::Other {
            continue;
        }
        specialize_rule(&mut category.rule, fraction_digits, compact_exponent);
        if category.rule.conditions.is_empty() {
            continue;
        }
        let selected = result(count);
        if category
            .rule
            .conditions
            .iter()
            .any(|term| term.relations.is_empty())
        {
            fallback = selected;
            break;
        }
        alternatives.insert(category.category.clone(), selected);
        projected.categories.push(category);
    }
    let demanded = alternatives
        .iter()
        .filter(|(_, variant)| **variant != fallback)
        .map(|(category, _)| category.clone())
        .collect();
    let mut compiled = PluralDecisionPlan::for_category_demand(
        &projected,
        &PluralCategoryDemand::Categories(demanded),
    );
    if fraction_digits == Some(0)
        && compiled.guards.is_empty()
        && compiled.has_exhaustive_integer_categories()
    {
        let last = compiled
            .categories
            .pop()
            .expect("exhaustive decimal categories");
        fallback = alternatives
            .remove(&last.category)
            .expect("planned decimal category");
    }
    if compiled.categories.is_empty() {
        return Some((fallback, None));
    }
    let mut branches: Vec<(PluralRule, T)> = Vec::new();
    for category in compiled.categories {
        let selection = alternatives
            .remove(&category.category)
            .expect("planned decimal category");
        if let Some((previous, _)) = branches
            .last_mut()
            .filter(|(_, selected)| *selected == selection)
        {
            previous.conditions.extend(category.rule.conditions);
        } else {
            branches.push((category.rule, selection));
        }
    }
    Some((
        fallback,
        Some(DecimalPluralBranches {
            guards: compiled.guards,
            branches,
        }),
    ))
}

fn specialize_rule(rule: &mut PluralRule, fraction_digits: Option<u8>, compact_exponent: u8) {
    let mut operands = PluralOperands::parse("0").expect("valid zero operands");
    operands.v = u64::from(fraction_digits.unwrap_or(0));
    operands.c = u64::from(compact_exponent);
    operands.e = u64::from(compact_exponent);
    rule.conditions = rule
        .conditions
        .drain(..)
        .filter_map(|condition| {
            let mut relations = Vec::new();
            for mut relation in condition.relations {
                let operand = relation.expression.operand;
                let fixed = matches!(operand, Operand::C | Operand::E)
                    || (operand == Operand::V && fraction_digits.is_some())
                    || (fraction_digits == Some(0)
                        && matches!(operand, Operand::W | Operand::F | Operand::T));
                if fixed {
                    if !relation.matches(&operands) {
                        return None;
                    }
                    continue;
                }
                if fraction_digits == Some(0) && operand == Operand::N {
                    relation.expression.operand = Operand::I;
                }
                relations.push(relation);
            }
            Some(Condition { relations })
        })
        .collect();
}

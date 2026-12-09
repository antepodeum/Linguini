use linguini_cldr::{
    built_in_plural_rules, compiled_currency_unit_forms, Condition, CurrencyUnitCount,
    CurrencyUnitLayout, Operand, PluralOperands, PluralRule,
};

use super::{NumberAffixPlan, NumberFormatPlan};
use crate::{PluralCategoryDemand, PluralDecisionPlan};

/// Choice of affixes for the exact rounded amount, with common tests evaluated first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CurrencyAffixSelection {
    pub guards: Vec<linguini_cldr::Relation>,
    pub branches: Vec<(PluralRule, NumberAffixPlan)>,
}

impl NumberFormatPlan {
    pub(super) fn select_currency_names(&mut self, locale: &str, code: &str) -> Option<()> {
        let forms = compiled_currency_unit_forms(locale, code)?;
        let affixes = |count| {
            let (layout, name) = forms.get(count);
            unit_affixes(&self.affixes, layout, name.unwrap_or(code))
        };
        let mut fallback = affixes(CurrencyUnitCount::Other);
        if let Some(mut rules) = built_in_plural_rules(locale) {
            let mut retained = Vec::new();
            let mut alternatives = std::collections::BTreeMap::new();
            for mut category in rules.categories.drain(..) {
                let count = CurrencyUnitCount::parse(&category.category)?;
                if count == CurrencyUnitCount::Other {
                    continue;
                }
                specialize_rule(&mut category.rule, self.max_fraction_digits);
                if category.rule.conditions.is_empty() {
                    continue;
                }
                let selected = affixes(count);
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
                retained.push(category);
            }
            rules.categories = retained;
            let demanded = alternatives
                .iter()
                .filter(|(_, variant)| **variant != fallback)
                .map(|(category, _)| category.clone())
                .collect();
            let compiled = PluralDecisionPlan::for_category_demand(
                &rules,
                &PluralCategoryDemand::Categories(demanded),
            );
            if !compiled.categories.is_empty() {
                let mut branches: Vec<(PluralRule, NumberAffixPlan)> = Vec::new();
                for category in compiled.categories {
                    let affixes = alternatives
                        .remove(&category.category)
                        .expect("planned currency category");
                    if let Some((previous, _)) = branches
                        .last_mut()
                        .filter(|(_, selected)| *selected == affixes)
                    {
                        previous.conditions.extend(category.rule.conditions);
                    } else {
                        branches.push((category.rule, affixes));
                    }
                }
                self.currency_affixes = Some(Box::new(CurrencyAffixSelection {
                    guards: compiled.guards,
                    branches,
                }));
            }
        }
        self.affixes = fallback;
        Some(())
    }
}

fn specialize_rule(rule: &mut PluralRule, fraction_digits: u8) {
    let mut operands = PluralOperands::parse("0").expect("valid zero operands");
    operands.v = u64::from(fraction_digits);
    rule.conditions = rule
        .conditions
        .drain(..)
        .filter_map(|condition| {
            let mut relations = Vec::new();
            for mut relation in condition.relations {
                let operand = relation.expression.operand;
                let fixed = matches!(operand, Operand::V | Operand::C | Operand::E)
                    || (fraction_digits == 0
                        && matches!(operand, Operand::W | Operand::F | Operand::T));
                if fixed {
                    if !relation.matches(&operands) {
                        return None;
                    }
                    continue;
                }
                if fraction_digits == 0 && operand == Operand::N {
                    relation.expression.operand = Operand::I;
                }
                relations.push(relation);
            }
            Some(Condition { relations })
        })
        .collect();
}

fn unit_affixes(
    number: &NumberAffixPlan,
    layout: CurrencyUnitLayout,
    name: &str,
) -> NumberAffixPlan {
    let mut affixes = number.clone();
    if layout.name_first {
        affixes.prefix = format!("{name}{}{}", layout.separator, number.prefix);
        affixes.negative_prefix = format!("{name}{}{}", layout.separator, number.negative_prefix);
    } else {
        affixes.suffix = format!("{}{}{name}", number.suffix, layout.separator);
        affixes.negative_suffix = format!("{}{}{name}", number.negative_suffix, layout.separator);
    }
    affixes
}

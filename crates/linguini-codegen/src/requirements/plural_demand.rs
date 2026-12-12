//! Category distinctions observed by a closed set of message implementations.

mod selectors;

use super::*;
use crate::{form_dispatch_plan, function_dispatch_plan, Decision};
use selectors::SelectorUses;

/// Public category values and unmatched dispatch errors require the full classifier.
/// Otherwise, unlisted categories all take a consumer's fallback branch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PluralCategoryDemand {
    Full,
    Categories(BTreeSet<String>),
}

impl Default for PluralCategoryDemand {
    fn default() -> Self {
        Self::Categories(BTreeSet::new())
    }
}

impl PluralCategoryDemand {
    /// Combine consumers before selecting predicates, so they share one classifier.
    pub fn merge(&mut self, other: Self) {
        match (&mut *self, other) {
            (Self::Full, _) => {}
            (_, Self::Full) => *self = Self::Full,
            (Self::Categories(categories), Self::Categories(other)) => categories.extend(other),
        }
    }

    fn record<S, R>(&mut self, decision: &Decision<S, R>, is_plural: &impl Fn(&S) -> bool) {
        let Decision::Branch {
            selector,
            arms,
            fallback,
        } = decision
        else {
            return;
        };
        if is_plural(selector) {
            if fallback.is_none()
                || arms
                    .iter()
                    .any(|arm| arm.keys.iter().any(|key| key == "other"))
            {
                *self = Self::Full;
            } else {
                self.merge(Self::Categories(
                    arms.iter()
                        .flat_map(|arm| arm.keys.iter().cloned())
                        .collect(),
                ));
            }
        }
        for arm in arms {
            self.record(&arm.result, is_plural);
        }
        if let Some(fallback) = fallback {
            self.record(fallback, is_plural);
        }
    }

    fn entries(&mut self, entries: &[IrFormEntry], uses: &mut SelectorUses<'_>) {
        let branches = entries
            .iter()
            .filter_map(|entry| match entry {
                IrFormEntry::Branch(branch) => Some(branch.clone()),
                _ => None,
            })
            .collect::<Vec<_>>();
        if !branches.is_empty() {
            self.record(
                &form_dispatch_plan(&branches, (), |text| text.parts.clone()),
                &|_| true,
            );
        }
        for entry in entries {
            match entry {
                IrFormEntry::Branch(branch) => {
                    if uses.text_exposes_category(&branch.value) {
                        *self = Self::Full;
                    }
                }
                IrFormEntry::Attribute {
                    parameters, value, ..
                } => match value {
                    IrValue::Object(entries) => self.entries(entries, uses),
                    IrValue::Map(branches) => {
                        if parameters
                            .first()
                            .is_some_and(|parameter| parameter.ty == "Plural")
                        {
                            self.record(
                                &form_dispatch_plan(branches, (), |text| text.parts.clone()),
                                &|_| true,
                            );
                        }
                        if branches
                            .iter()
                            .any(|branch| uses.text_exposes_category(&branch.value))
                        {
                            *self = Self::Full;
                        }
                    }
                    IrValue::Text(text) => {
                        if uses.text_exposes_category(text) {
                            *self = Self::Full;
                        }
                    }
                },
            }
        }
    }
}

/// Analyze the exact schema/locale closure. A category passed only to a selector
/// is observable through its decision branches. A returned or bound category
/// must retain its public spelling.
pub fn plural_category_demand(schema: &IrModule, locale: &IrModule) -> PluralCategoryDemand {
    let lowered;
    let locale = if module_uses_inline_functions(locale) {
        lowered = crate::lower_inline_functions(schema, locale);
        &lowered
    } else {
        locale
    };
    let mut demand = PluralCategoryDemand::default();
    let mut uses = SelectorUses::new(locale);
    let mut texts = locale
        .variables()
        .iter()
        .map(|variable| &variable.value)
        .chain(
            locale
                .messages()
                .iter()
                .filter_map(|message| message.body.as_ref()),
        );
    if texts.any(|text| uses.text_exposes_category(text))
        || locale
            .functions()
            .iter()
            .any(|function| uses.branches_expose_category(&function.branches))
    {
        return PluralCategoryDemand::Full;
    }
    for form in locale.forms() {
        for variant in &form.variants {
            demand.entries(&variant.entries, &mut uses);
        }
    }
    // Scan callers before dispatch plans so a later function or form can
    // classify an argument for an earlier declaration.
    for function in locale.functions() {
        let plan = function_dispatch_plan(
            &function.parameters,
            &function.branches,
            |index| index,
            // Source span/block mode describe the source spelling, not its decoded text.
            // Expression parts keep their identities, so only proven equal outcomes merge.
            |text| text.parts.clone(),
        );
        demand.record(&plan, &|index| {
            index.is_some_and(|index| uses.observes_category(function, index))
        });
    }
    demand
}

#[cfg(test)]
mod tests;

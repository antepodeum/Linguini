use linguini_cldr::{
    built_in_plural_rules, compiled_compact_number_formats, CardinalCategory, CompactCount,
    CompactPattern, CompactTier, PluralRules,
};
use linguini_core::formatting::NumberStyle;

use super::NumberAffixPlan;
use crate::plurals::{project_decimal_plural, DecimalPluralBranches};

/// Selected compact scale boundaries and their specialized plural-dependent layouts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompactDecimalPlan {
    pub tiers: Vec<CompactTierPlan>,
}

/// Final localized result after all CLDR and currency marker selection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CompactForm {
    Standard,
    Literal {
        positive: &'static str,
        negative: &'static str,
    },
    Scaled(NumberAffixPlan),
}

/// The first magnitude that owns a compact scale and output layout.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompactTierPlan {
    pub magnitude: u8,
    pub divisor_exponent: u8,
    pub exact_one: Option<CompactForm>,
    pub fallback: CompactForm,
    pub plural: Option<DecimalPluralBranches<CompactForm>>,
}

impl CompactDecimalPlan {
    pub(super) fn for_locale(locale: &str, style: NumberStyle) -> Option<Self> {
        let formats = compiled_compact_number_formats(locale)?;
        let source = match style {
            NumberStyle::CompactShort => formats.short,
            NumberStyle::CompactLong => formats.long,
            _ => return None,
        };
        Self::compile(locale, source, |pattern| {
            Some(match pattern {
                CompactPattern::Decimal => CompactForm::Standard,
                CompactPattern::Literal { positive, negative } => {
                    CompactForm::Literal { positive, negative }
                }
                CompactPattern::Scaled {
                    prefix,
                    suffix,
                    negative_prefix,
                    negative_suffix,
                } => CompactForm::Scaled(NumberAffixPlan {
                    prefix: prefix.into(),
                    suffix: suffix.into(),
                    negative_prefix: negative_prefix.into(),
                    negative_suffix: negative_suffix.into(),
                }),
            })
        })
    }

    pub(super) fn compile<P: Copy>(
        locale: &str,
        source: &[CompactTier<P>],
        resolve: impl Fn(P) -> Option<CompactForm>,
    ) -> Option<Self> {
        let rules = built_in_plural_rules(locale);
        let mut tiers: Vec<CompactTierPlan> = Vec::new();
        for tier in source {
            let plan = CompactTierPlan::for_tier(tier, rules.as_ref(), &resolve)?;
            if tiers
                .last()
                .is_some_and(|earlier| earlier.same_layout(&plan))
            {
                continue;
            }
            if tiers.is_empty()
                && plan.fallback == CompactForm::Standard
                && plan.plural.is_none()
                && plan.exact_one.is_none()
                && plan.divisor_exponent == 0
            {
                continue;
            }
            tiers.push(plan);
        }
        Some(Self { tiers })
    }

    /// Select the boundary for an original or rounded magnitude.
    pub fn tier(&self, magnitude: usize) -> Option<&CompactTierPlan> {
        self.tiers
            .iter()
            .rev()
            .find(|tier| usize::from(tier.magnitude) <= magnitude)
    }
}

impl CompactTierPlan {
    fn for_tier<P: Copy>(
        tier: &CompactTier<P>,
        rules: Option<&PluralRules>,
        resolve: &impl Fn(P) -> Option<CompactForm>,
    ) -> Option<Self> {
        let forms = tier
            .forms
            .iter()
            .map(|&(count, pattern)| Some((count, resolve(pattern)?)))
            .collect::<Option<Vec<_>>>()?;
        let form = |selected| {
            forms
                .iter()
                .find_map(|(count, pattern)| (*count == selected).then_some(pattern))
        };
        let default = form(CompactCount::Cardinal(CardinalCategory::Other))?;
        let (fallback, plural) =
            project_decimal_plural(rules, None, tier.divisor_exponent, |count| {
                form(CompactCount::Cardinal(count))
                    .unwrap_or(default)
                    .clone()
            })?;
        Some(Self {
            magnitude: tier.magnitude,
            divisor_exponent: tier.divisor_exponent,
            exact_one: form(CompactCount::ExactOne).cloned(),
            fallback,
            plural,
        })
    }

    fn same_layout(&self, other: &Self) -> bool {
        self.divisor_exponent == other.divisor_exponent
            && self.exact_one == other.exact_one
            && self.fallback == other.fallback
            && self.plural == other.plural
    }
}

use linguini_cldr::{
    built_in_plural_rules, compiled_compact_number_formats, CardinalCategory, CompactCount,
    CompactPattern, CompactTier, PluralRules,
};
use linguini_core::formatting::NumberStyle;

use crate::plurals::{project_decimal_plural, DecimalPluralBranches};

/// Selected compact scale boundaries and their specialized plural-dependent layouts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompactDecimalPlan {
    pub tiers: Vec<CompactTierPlan>,
}

/// The first magnitude that owns a compact scale and output layout.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompactTierPlan {
    pub magnitude: u8,
    pub divisor_exponent: u8,
    pub exact_one: Option<CompactPattern>,
    pub fallback: CompactPattern,
    pub plural: Option<DecimalPluralBranches<CompactPattern>>,
}

impl CompactDecimalPlan {
    pub(super) fn for_locale(locale: &str, style: NumberStyle) -> Option<Self> {
        let formats = compiled_compact_number_formats(locale)?;
        let source = match style {
            NumberStyle::CompactShort => formats.short,
            NumberStyle::CompactLong => formats.long,
            _ => return None,
        };
        let rules = built_in_plural_rules(locale);
        let mut tiers: Vec<CompactTierPlan> = Vec::new();
        for tier in source {
            let plan = CompactTierPlan::for_tier(tier, rules.as_ref())?;
            if tiers
                .last()
                .is_some_and(|earlier| earlier.same_layout(&plan))
            {
                continue;
            }
            if tiers.is_empty()
                && plan.fallback == CompactPattern::Decimal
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
    fn for_tier(tier: &CompactTier, rules: Option<&PluralRules>) -> Option<Self> {
        let form = |selected| {
            tier.forms
                .iter()
                .find_map(|&(count, pattern)| (count == selected).then_some(pattern))
        };
        let default = form(CompactCount::Cardinal(CardinalCategory::Other))?;
        let (fallback, plural) =
            project_decimal_plural(rules, None, tier.divisor_exponent, |count| {
                form(CompactCount::Cardinal(count)).unwrap_or(default)
            })?;
        Some(Self {
            magnitude: tier.magnitude,
            divisor_exponent: tier.divisor_exponent,
            exact_one: form(CompactCount::ExactOne),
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

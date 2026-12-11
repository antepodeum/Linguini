use linguini_cldr::{
    built_in_plural_rules, compiled_currency_unit_forms, CurrencyUnitLayout, NumberAffix,
    NumberAffixPart, NumberFormatData, NumberPattern,
};

use super::{CurrencyMarkers, NumberAffixPlan, NumberFormatPlan};
use crate::plurals::{project_decimal_plural, DecimalPluralBranches};

/// Choice of affixes for the exact rounded amount, with common tests evaluated first.
pub type CurrencyAffixSelection = DecimalPluralBranches<NumberAffixPlan>;

/// An explicit name slot uses the affixes in the pattern, without an extra unit layout.
pub(super) fn pattern_affixes(
    pattern: &NumberPattern,
    markers: CurrencyMarkers<'_>,
    numbers: &NumberFormatData,
) -> Option<(NumberAffixPlan, Option<Box<CurrencyAffixSelection>>)> {
    let positive = &pattern.positive;
    let negative = pattern.negative.map(|part| (part.prefix, part.suffix));
    let resolve = |markers| {
        NumberAffixPlan::resolve(positive.prefix, positive.suffix, negative, markers, numbers)
    };
    let has_name = std::iter::once(positive).chain(pattern.negative.as_ref())
        .flat_map(|part| [part.prefix, part.suffix])
        .any(|affix| matches!(affix, NumberAffix::Parts(parts) if parts.contains(&NumberAffixPart::CurrencyName)));
    if !has_name {
        return Some((resolve(markers)?, None));
    }
    let code = markers.code?;
    let forms = compiled_currency_unit_forms(markers.locale, code)?;
    let rules = built_in_plural_rules(markers.locale);
    let fixed = (positive.min_fraction_digits == positive.max_fraction_digits
        && positive.max_significant_digits.is_none()
        && positive.min_significant_digits.is_none()
        && positive.exponent_digits.is_none())
    .then_some(positive.max_fraction_digits);
    let (fallback, selection) = project_decimal_plural(rules.as_ref(), fixed, 0, |count| {
        let name = forms.get(count).1.unwrap_or(code);
        // A validated code supplies the fallback for every currency slot.
        resolve(CurrencyMarkers {
            name: Some(name),
            ..markers
        })
        .expect("complete currency markers")
    })?;
    Some((fallback, selection.map(Box::new)))
}

impl NumberFormatPlan {
    pub(super) fn select_currency_names(&mut self, locale: &str, code: &str) -> Option<()> {
        let forms = compiled_currency_unit_forms(locale, code)?;
        let rules = built_in_plural_rules(locale);
        let (fallback, selection) =
            project_decimal_plural(rules.as_ref(), Some(self.max_fraction_digits), 0, |count| {
                let (layout, name) = forms.get(count);
                unit_affixes(&self.affixes, layout, name.unwrap_or(code))
            })?;
        self.affixes = fallback;
        self.currency_affixes = selection.map(Box::new);
        Some(())
    }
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

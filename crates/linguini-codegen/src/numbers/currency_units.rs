use linguini_cldr::{built_in_plural_rules, compiled_currency_unit_forms, CurrencyUnitLayout};

use super::{NumberAffixPlan, NumberFormatPlan};
use crate::plurals::{project_decimal_plural, DecimalPluralBranches};

/// Choice of affixes for the exact rounded amount, with common tests evaluated first.
pub type CurrencyAffixSelection = DecimalPluralBranches<NumberAffixPlan>;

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

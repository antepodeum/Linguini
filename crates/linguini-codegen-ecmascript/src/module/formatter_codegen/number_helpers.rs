//! Select and deduplicate numeric helpers from compiled formatter semantics.

use super::{digit_lookup, CompiledNumber, MAX_NUMBER_DECIMAL_DIGITS};
use linguini_codegen::NumberPrecisionPlan;
use minijinja::context;
use std::collections::BTreeMap;

pub(super) fn number_helpers<'a>(plans: impl IntoIterator<Item = &'a CompiledNumber>) -> String {
    let mut rounding = BTreeMap::new();
    let mut scale = BTreeMap::new();
    let mut scientific = BTreeMap::new();
    let mut digits = BTreeMap::new();
    let mut precision = super::precision::PrecisionHelpers::default();
    let mut scientific_shift = false;
    let mut compact_shift = false;
    for number in plans {
        let plan = &number.model;
        let selected = plan.precision();
        compact_shift |= plan
            .compact
            .as_ref()
            .is_some_and(|compact| compact.tiers.iter().any(|tier| tier.divisor_exponent != 0));
        if plan.compact.is_none() && selected == NumberPrecisionPlan::Fraction {
            rounding.insert(number.rounding_helper.as_str(), &plan.rounding);
        }
        if plan.scale != 1 {
            scale.insert(plan.scale, &number.values);
        }
        if let Some(name) = &number.scientific_helper {
            scientific.insert(name, &number.values);
        }
        if let Some(name) = &number.digit_helper {
            digits.insert(name, plan.digits);
        }
        scientific_shift |= selected != NumberPrecisionPlan::Unlimited
            && plan
                .scientific
                .as_ref()
                .is_some_and(|s| s.carry_fraction.is_none());
        precision.include(number);
    }
    let rounding: Vec<_> = rounding
        .into_iter()
        .map(|(name, plan)| {
            if plan.is_unit_increment() {
                crate::templates::rounding::unit(name, plan.fraction_digits.into(), false)
            } else {
                crate::templates::rounding::multiple(
                    name,
                    plan.fraction_digits,
                    &plan.increment,
                    &plan.half_integer,
                    plan.half_fraction,
                )
            }
        })
        .collect();
    let mut output = crate::templates::render(
        "number_helpers",
        context! {
            rounding_plans => rounding,
            scale_plans => scale.into_values().collect::<Vec<_>>(),
            scientific_plans => scientific.into_values().collect::<Vec<_>>(),
            scientific_shift, compact_shift, max_decimal_digits => MAX_NUMBER_DECIMAL_DIGITS,
            ..precision.context(MAX_NUMBER_DECIMAL_DIGITS)
        },
    );
    for (name, alphabet) in digits {
        output.push_str(&crate::templates::render(
            "digit_helpers",
            context! { name, lookup => digit_lookup(alphabet) },
        ));
    }
    output
}

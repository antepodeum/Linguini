//! Input-shape proofs shared by every caller of a generated precision helper.

use super::CompiledNumber;
use linguini_codegen::NumberPrecisionPlan;
use minijinja::{context, Value};
use std::collections::BTreeMap;

#[derive(Default)]
pub(super) struct PrecisionHelpers {
    rounding: Widths,
    padding: Widths,
}

// Keep the established lexical order of the emitted digit counts.
type Widths = BTreeMap<String, (u16, Option<u8>)>;

fn require(groups: &mut Widths, digits: u16, width: Option<u8>) {
    let (_, common) = groups.entry(digits.to_string()).or_insert((digits, width));
    // A caller with unknown integer width invalidates the proof for this helper.
    *common = common
        .zip(width)
        .map(|(previous, current)| previous.max(current));
}

impl PrecisionHelpers {
    pub fn include(&mut self, number: &CompiledNumber) {
        let plan = &number.model;
        if plan.compact.is_some() {
            require(&mut self.rounding, 2, None);
        }
        let width = match plan.precision() {
            NumberPrecisionPlan::Significant { maximum, .. } => {
                let width = plan
                    .scientific
                    .as_ref()
                    .map(|s| s.integer_digits.max(s.exponent_step));
                require(&mut self.rounding, maximum, width);
                width
            }
            NumberPrecisionPlan::Fraction | NumberPrecisionPlan::Unlimited => None,
        };
        if !number.fixed_significant {
            if let Some(minimum) = plan.minimum_significant_digits() {
                require(&mut self.padding, minimum, width);
            }
        }
    }

    pub fn context(self, limit: usize) -> Value {
        let entries = &self.rounding;
        let fixed = entries.len() == 1
            && entries
                .values()
                .copied()
                .next()
                .is_some_and(|(digits, width)| {
                    width == Some(1) && (1..=limit).contains(&usize::from(digits))
                });
        let variable = !fixed && !entries.is_empty();
        let bounded = entries
            .values()
            .copied()
            .all(|(digits, width)| width.is_some() && usize::from(digits) <= limit);
        let rounding: Vec<_> = self
            .rounding
            .into_values()
            .map(|(digits, width)| {
                let name = format!("roundTo{digits}SignificantDigits");
                if fixed {
                    crate::templates::rounding::unit(&name, digits - 1, true)
                } else {
                    crate::templates::rounding::significant(&name, digits, width)
                }
            })
            .collect();
        let padding: Vec<_> = self
            .padding
            .into_values()
            .map(|(digits, width)| {
                context! {
                    digits, normalized => width.is_some()
                }
            })
            .collect();
        context! {
            significant_plans => rounding, padding_plans => padding,
            significant_fraction_rounding => variable, significant_fraction_bounded => bounded,
        }
    }
}

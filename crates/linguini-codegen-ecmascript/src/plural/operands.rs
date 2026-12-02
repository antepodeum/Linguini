//! Emit each demanded operand at its first use, after its dependencies.

use std::collections::BTreeSet;

use linguini_cldr::Operand;
use linguini_codegen::PluralRequirements;
use minijinja::context;

use super::NumericOperands;
use crate::templates::PluralOperandFragment as Fragment;

pub(super) struct Bindings {
    defined: BTreeSet<Fragment>,
    has_fraction: bool,
    integer_width: Option<usize>,
    numbers: NumericOperands,
}

impl Bindings {
    pub(super) fn new(integer_width: Option<usize>, numbers: NumericOperands) -> Self {
        Self {
            defined: BTreeSet::new(),
            has_fraction: false,
            integer_width,
            numbers,
        }
    }

    pub(super) fn emit(&mut self, requirements: &PluralRequirements, assign_tail: bool) -> String {
        use Fragment::*;
        let mut needed = BTreeSet::new();
        for operand in requirements.operands() {
            let dependencies: &[Fragment] = match operand {
                Operand::N | Operand::I if self.integer_width.is_some() => &[Digits, IntegerTail],
                Operand::N | Operand::I => &[Digits, Integer, IntegerValue],
                Operand::V => &[VisibleFractionDigits],
                Operand::W => &[Digits, Fraction, TrimmedFraction, SignificantFractionDigits],
                Operand::F if self.numbers.fraction_tail_digits.is_some() => {
                    &[Digits, FractionTail]
                }
                Operand::F => &[Digits, Fraction, FractionValue],
                Operand::T => &[Digits, Fraction, TrimmedFraction, SignificantFractionValue],
                Operand::C | Operand::E => &[CompactExponent],
            };
            needed.extend(dependencies.iter().copied());
        }

        if !self.has_fraction && requirements.operands().contains(&Operand::N) {
            // A suffix alone cannot establish that the whole fraction is zero.
            let available =
                |fragment| needed.contains(&fragment) || self.defined.contains(&fragment);
            let test = if available(FractionValue) {
                HasFractionFromValue
            } else if available(TrimmedFraction) {
                HasFractionFromTrimmed
            } else if available(Fraction) {
                HasFractionFromFraction
            } else {
                HasFractionFromDigits
            };
            needed.insert(test);
            self.has_fraction = true;
        }

        let mut output = String::new();
        for fragment in needed {
            if self.defined.insert(fragment) {
                let values = match fragment {
                    IntegerTail => context! { width => self.integer_width, assign => assign_tail },
                    IntegerValue => context! { use_number => self.numbers.integer },
                    FractionTail => {
                        context! { use_number => self.numbers.fraction, width => self.numbers.fraction_tail_digits }
                    }
                    FractionValue | HasFractionFromValue => {
                        context! { use_number => self.numbers.fraction }
                    }
                    SignificantFractionValue => {
                        context! { use_number => self.numbers.significant_fraction, width => self.numbers.significant_fraction_tail_digits }
                    }
                    Digits
                    | Integer
                    | Fraction
                    | TrimmedFraction
                    | VisibleFractionDigits
                    | SignificantFractionDigits
                    | HasFractionFromTrimmed
                    | HasFractionFromFraction
                    | HasFractionFromDigits
                    | CompactExponent => context! {},
                };
                output.push_str(&fragment.render(values));
            }
        }
        output
    }
}

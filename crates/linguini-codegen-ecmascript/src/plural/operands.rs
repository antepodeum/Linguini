//! Emit each demanded operand at its first use, after its dependencies.

use std::collections::BTreeSet;

use linguini_cldr::Operand;
use linguini_codegen::PluralRequirements;
use minijinja::context;

use super::NumericOperands;
use crate::templates::PluralOperandFragment as Fragment;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum OperandSource {
    Parsed,
    Rounded,
    Scientific,
}

pub(super) struct Bindings {
    defined: BTreeSet<Fragment>,
    has_fraction: bool,
    integer_width: Option<usize>,
    no_visible_fraction: bool,
    rounded: bool,
    numbers: NumericOperands,
}

impl Bindings {
    pub(super) fn new(
        integer_width: Option<usize>,
        numbers: NumericOperands,
        no_visible_fraction: bool,
        source: OperandSource,
    ) -> Self {
        Self {
            // Scientific formatters supply the displayed mantissa digits and decimal position.
            defined: if source == OperandSource::Scientific {
                BTreeSet::from([Fragment::Digits])
            } else {
                BTreeSet::new()
            },
            has_fraction: false,
            integer_width,
            no_visible_fraction,
            rounded: source == OperandSource::Rounded,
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
            } else if self.rounded || available(Fraction) {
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
                if self.rounded && matches!(fragment, Digits | Integer | Fraction) {
                    // The formatter already owns the rounded integer and displayed fraction.
                    continue;
                }
                let values = match fragment {
                    IntegerTail if self.no_visible_fraction => {
                        use crate::templates::whole_tail;
                        let source = match self.integer_width.expect("integer suffix width") {
                            1 => whole_tail::one(assign_tail),
                            2 => whole_tail::two(assign_tail),
                            width => whole_tail::many(assign_tail, width),
                        };
                        output.push_str(&source);
                        continue;
                    }
                    IntegerTail => {
                        context! { width => self.integer_width, assign => assign_tail, rounded => self.rounded }
                    }
                    IntegerValue => {
                        context! { use_number => self.numbers.integer, rounded => self.rounded }
                    }
                    FractionTail => {
                        context! { use_number => self.numbers.fraction, width => self.numbers.fraction_tail_digits, rounded => self.rounded }
                    }
                    FractionValue | HasFractionFromValue => {
                        context! { use_number => self.numbers.fraction }
                    }
                    SignificantFractionValue => {
                        context! { use_number => self.numbers.significant_fraction, width => self.numbers.significant_fraction_tail_digits }
                    }
                    VisibleFractionDigits => context! { rounded => self.rounded },
                    Digits
                    | Integer
                    | Fraction
                    | TrimmedFraction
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

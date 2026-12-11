//! Target-independent choices resolved from a selected CLDR number pattern.

use linguini_cldr::{NumberAffix, NumberAffixPart, NumberFormatData, NumberPadding, NumberPattern};

use crate::NumberRoundingPlan;
use linguini_core::formatting::NumberStyle;

mod compact;
pub use compact::{CompactDecimalPlan, CompactForm, CompactTierPlan};
mod currency;
use currency::CurrencyMarkers;
mod currency_units;
pub use currency_units::CurrencyAffixSelection;
mod scientific;

pub use scientific::NumberScientificPlan;

/// Rounding selected from a compiled numeric pattern.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NumberPrecisionPlan {
    Fraction,
    Significant { minimum: u16, maximum: u16 },
    Unlimited,
}

/// Literal affixes after currency replacement and implicit negative-sign expansion.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NumberAffixPlan {
    pub prefix: String,
    pub suffix: String,
    pub negative_prefix: String,
    pub negative_suffix: String,
}

/// Group widths and the precomputed boundary at which grouping becomes visible.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NumberGroupingPlan {
    pub primary_size: u8,
    pub secondary_size: u8,
    /// Group only when the integer's length exceeds this value.
    pub threshold: u16,
}

/// Semantic number-format choices with no target syntax or runtime helper names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NumberFormatPlan {
    pub affixes: NumberAffixPlan,
    /// Ordered affix choices after rounding a currency amount to its display precision.
    pub currency_affixes: Option<Box<CurrencyAffixSelection>>,
    /// Scale changes and layouts for the selected compact decimal style.
    pub compact: Option<Box<CompactDecimalPlan>>,
    pub min_integer_digits: u8,
    pub min_fraction_digits: u8,
    pub max_fraction_digits: u8,
    pub decimal_separator_always: bool,
    pub min_significant_digits: Option<u8>,
    pub max_significant_digits: Option<u8>,
    pub decimal_symbol: &'static str,
    pub group_symbol: &'static str,
    pub digits: &'static str,
    pub grouping: Option<NumberGroupingPlan>,
    pub scale: u16,
    pub scale_shift: u8,
    pub rounding: NumberRoundingPlan,
    pub scientific: Option<NumberScientificPlan>,
    pub padding: Option<NumberPadding>,
}

impl NumberFormatPlan {
    /// Resolve a number style from pinned locale data.
    /// Unsupported locales/styles or invalid compiled patterns return `None`.
    pub fn number(locale: &str, style: NumberStyle) -> Option<Self> {
        let numbers = linguini_cldr::compiled_number_formatting(locale)?;
        let mut plan = Self::number_for_data(numbers, style)?;
        if matches!(style, NumberStyle::CompactShort | NumberStyle::CompactLong) {
            plan.set_compact(CompactDecimalPlan::for_locale(locale, style)?);
        }
        Some(plan)
    }

    fn set_compact(&mut self, compact: CompactDecimalPlan) {
        self.compact = Some(Box::new(compact));
        if let Some(group) = &mut self.grouping {
            group.threshold = group.threshold.max(u16::from(group.primary_size) + 1);
        }
    }

    /// Parse an external style spelling before constructing a typed plan.
    pub fn parse_number(locale: &str, style: &str) -> Option<Self> {
        Self::number(locale, NumberStyle::parse(style)?)
    }

    fn number_for_data(mut numbers: NumberFormatData, style: NumberStyle) -> Option<Self> {
        let mut pattern = match style {
            NumberStyle::Decimal | NumberStyle::CompactShort | NumberStyle::CompactLong => {
                numbers.decimal_pattern
            }
            NumberStyle::Percent | NumberStyle::PerMille => numbers.percent_pattern,
            NumberStyle::Scientific | NumberStyle::Engineering => numbers.scientific_pattern,
        };
        if style == NumberStyle::PerMille {
            // Override a semantic scaling slot, leaving quoted/literal percent text intact.
            if pattern.positive.scale != 100 {
                return None;
            }
            pattern.positive.scale = 1000;
            if let Some(negative) = &mut pattern.negative {
                negative.scale = 1000;
            }
            numbers.percent_sign = numbers.per_mille_sign;
        }
        if style == NumberStyle::Engineering {
            // Fix exponent layout, retaining pinned fraction/significant digits, affixes, and symbols.
            // Some locale scientific patterns omit E entirely, so supply its minimum width.
            pattern.positive.min_integer_digits = pattern.positive.min_integer_digits.min(1);
            pattern.positive.max_integer_digits = Some(3);
            pattern.positive.exponent_digits.get_or_insert(1);
        }
        let mut plan = Self::new(&pattern, None, &numbers, None)?;
        if style == NumberStyle::Engineering {
            // Explicit significant precision must also retain the requested exponent group.
            plan.scientific.as_mut()?.exponent_step = 3;
        }
        Some(plan)
    }

    /// Effective precision, including significant precision implied by scientific patterns.
    pub fn precision(&self) -> NumberPrecisionPlan {
        if let Some(scientific) = &self.scientific {
            scientific.precision
        } else if let Some(maximum) = self.max_significant_digits {
            NumberPrecisionPlan::Significant {
                minimum: u16::from(self.min_significant_digits.unwrap_or(1)),
                maximum: u16::from(maximum),
            }
        } else {
            NumberPrecisionPlan::Fraction
        }
    }

    /// Required fraction width after resolving the scientific layout.
    /// Fraction-only mantissas retain a digit; inferred significant precision pads total digits.
    pub fn minimum_fraction_digits(&self) -> u8 {
        if self
            .scientific
            .as_ref()
            .is_some_and(|scientific| scientific.integer_digits == 0)
        {
            return self.min_fraction_digits.max(1);
        }
        if self.scientific.is_some()
            && self.max_significant_digits.is_none()
            && matches!(self.precision(), NumberPrecisionPlan::Significant { .. })
        {
            0
        } else {
            self.min_fraction_digits
        }
    }

    /// Minimum significant padding can be requested independently of rounding precision.
    pub fn minimum_significant_digits(&self) -> Option<u16> {
        self.min_significant_digits
            .map(u16::from)
            .or_else(|| match self.precision() {
                NumberPrecisionPlan::Significant { minimum, .. } if minimum > 1 => Some(minimum),
                _ => None,
            })
    }

    /// A scaled integer only needs the shifted digits and the first discarded digit.
    /// Plural-sensitive affixes and mantissas still consume a complete rounded decimal.
    pub fn rounds_scaled_integer(&self) -> bool {
        matches!(self.scale, 100 | 1000)
            && self.scientific.is_none()
            && self.compact.is_none()
            && self.currency_affixes.is_none()
            && self.precision() == NumberPrecisionPlan::Fraction
            && self.minimum_significant_digits().is_none()
            && self.max_fraction_digits == 0
            && self.rounding.fraction_digits == 0
            && self.rounding.is_unit_increment()
    }

    /// Whether a fixed-fraction pattern may omit its sole integer zero.
    pub fn can_omit_integer_zero(&self) -> bool {
        if let Some(scientific) = &self.scientific {
            return scientific.integer_digits == 0;
        }
        self.min_integer_digits == 0
            && self.min_fraction_digits > 0
            && self.min_significant_digits.is_none()
            && self.max_significant_digits.is_none()
    }

    /// Compile a selected, validated CLDR pattern and its effective number symbols.
    /// Currency callers supply the currency's resolved separators and optional fraction quantum.
    /// Unsupported scales, zero selected group sizes, or malformed quanta return `None`.
    pub fn new(
        pattern: &NumberPattern,
        symbol: Option<&str>,
        numbers: &NumberFormatData,
        rounding: Option<&str>,
    ) -> Option<Self> {
        Self::compile(
            pattern,
            CurrencyMarkers::new(numbers.locale, symbol, None),
            numbers,
            rounding,
        )
    }

    /// Resolve code markers independently of localized currency-symbol markers.
    /// The code must contain exactly three ASCII letters; it is canonicalized to uppercase.
    pub fn new_with_currency_code(
        pattern: &NumberPattern,
        symbol: Option<&str>,
        code: &str,
        numbers: &NumberFormatData,
        rounding: Option<&str>,
    ) -> Option<Self> {
        let code = linguini_core::formatting::CurrencyCode::parse(code)?;
        Self::compile(
            pattern,
            CurrencyMarkers::new(numbers.locale, symbol, Some(code.as_str())),
            numbers,
            rounding,
        )
    }

    fn compile(
        pattern: &NumberPattern,
        currency: CurrencyMarkers<'_>,
        numbers: &NumberFormatData,
        rounding: Option<&str>,
    ) -> Option<Self> {
        let positive = &pattern.positive;
        let (affixes, currency_affixes) =
            currency_units::pattern_affixes(pattern, currency, numbers)?;
        let grouping = match positive.primary_group_size {
            Some(primary) => {
                let secondary = positive.secondary_group_size.unwrap_or(primary);
                if primary == 0 || secondary == 0 || numbers.minimum_grouping_digits == 0 {
                    return None;
                }
                Some(NumberGroupingPlan {
                    primary_size: primary,
                    secondary_size: secondary,
                    threshold: u16::from(primary) + u16::from(numbers.minimum_grouping_digits) - 1,
                })
            }
            None => None,
        };
        let scale_shift = match positive.scale {
            1 => 0,
            100 => 2,
            1000 => 3,
            _ => return None,
        };
        let rounding = NumberRoundingPlan::new(
            positive.max_fraction_digits,
            rounding.or(positive.rounding_increment).unwrap_or("1"),
        )?;
        let scientific = NumberScientificPlan::for_pattern(positive, numbers, &rounding);
        Some(Self {
            affixes,
            currency_affixes,
            compact: None,
            min_integer_digits: scientific
                .as_ref()
                .map_or(positive.min_integer_digits, |plan| plan.integer_digits),
            min_fraction_digits: positive.min_fraction_digits,
            max_fraction_digits: positive.max_fraction_digits,
            decimal_separator_always: positive.decimal_separator_always,
            min_significant_digits: positive.min_significant_digits,
            max_significant_digits: positive.max_significant_digits,
            decimal_symbol: numbers.decimal_symbol,
            group_symbol: numbers.group_symbol,
            digits: numbers.digits,
            grouping,
            scale: positive.scale,
            scale_shift,
            rounding,
            scientific,
            padding: positive.padding,
        })
    }
}

impl NumberAffixPlan {
    fn resolve(
        prefix: NumberAffix,
        suffix: NumberAffix,
        negative: Option<(NumberAffix, NumberAffix)>,
        currency: CurrencyMarkers<'_>,
        numbers: &NumberFormatData,
    ) -> Option<Self> {
        let affix = |value| resolve_affix(value, currency, numbers);
        let prefix = affix(prefix)?;
        let suffix = affix(suffix)?;
        let (negative_prefix, negative_suffix) = match negative {
            Some((before, after)) => (affix(before)?, affix(after)?),
            None => (format!("{}{prefix}", numbers.minus_sign), suffix.clone()),
        };
        Some(Self {
            prefix,
            suffix,
            negative_prefix,
            negative_suffix,
        })
    }
}

fn resolve_affix(
    affix: NumberAffix,
    currency: CurrencyMarkers<'_>,
    numbers: &NumberFormatData,
) -> Option<String> {
    match affix {
        NumberAffix::Literal(text) => Some(text.to_owned()),
        NumberAffix::CurrencySymbol => Some(currency.symbol.to_owned()),
        NumberAffix::CurrencyCode => currency.code.map(str::to_owned),
        NumberAffix::Parts(parts) => parts
            .iter()
            .map(|part| match part {
                NumberAffixPart::Literal(text) => Some(*text),
                NumberAffixPart::PercentSymbol => Some(numbers.percent_sign),
                NumberAffixPart::PerMilleSymbol => Some(numbers.per_mille_sign),
                NumberAffixPart::CurrencySymbol => Some(currency.symbol),
                NumberAffixPart::CurrencyCode => currency.code,
                NumberAffixPart::CurrencyName => currency.name,
                NumberAffixPart::NarrowCurrencySymbol => currency.narrow(),
            })
            .collect(),
    }
}

#[cfg(test)]
mod tests;

//! Compiler-owned compact decimal patterns with validated affixes.

use crate::plural::CardinalCategory;

/// Compact affix selection by exact value or named cardinal category.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum CompactCount {
    ExactOne,
    Cardinal(CardinalCategory),
}

/// A compiled compact pattern at one magnitude.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompactPattern {
    /// Use the locale's ordinary decimal layout with the compact precision.
    Decimal,
    /// Only the localized word is shown, as for French `mille`.
    Literal {
        positive: &'static str,
        negative: &'static str,
    },
    /// Place the scaled amount between the selected affixes.
    Scaled {
        prefix: &'static str,
        suffix: &'static str,
        negative_prefix: &'static str,
        negative_suffix: &'static str,
    },
}

/// Patterns and divisor selected by a base-ten magnitude, such as six for millions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CompactTier {
    pub magnitude: u8,
    /// Power of ten used to scale the amount. Zero retains the original scale.
    pub divisor_exponent: u8,
    pub forms: &'static [(CompactCount, CompactPattern)],
}

/// The two compact decimal displays provided by the locale.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CompactNumberFormats {
    pub short: &'static [CompactTier],
    pub long: &'static [CompactTier],
}

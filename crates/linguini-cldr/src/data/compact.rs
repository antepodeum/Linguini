//! Compiler-owned compact patterns with validated affixes.

use super::NumberAffix;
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
pub struct CompactTier<P: 'static = CompactPattern> {
    pub magnitude: u8,
    /// Power of ten used to scale the amount. Zero retains the original scale.
    pub divisor_exponent: u8,
    pub forms: &'static [(CompactCount, P)],
}

/// The two compact decimal displays provided by the locale.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CompactNumberFormats {
    pub short: &'static [CompactTier],
    pub long: &'static [CompactTier],
}

/// A short currency layout with currency slots resolved by the selected display policy.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct CompactCurrencyLayout<A = NumberAffix> {
    pub prefix: A,
    pub suffix: A,
    /// Explicit negative affixes override the implicit localized minus sign.
    pub negative: Option<(A, A)>,
}

/// A compact currency magnitude can explicitly fall back to ordinary currency formatting.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum CompactCurrencyPattern<A = NumberAffix> {
    Standard,
    Scaled {
        base: CompactCurrencyLayout<A>,
        alpha: Option<CompactCurrencyLayout<A>>,
    },
}

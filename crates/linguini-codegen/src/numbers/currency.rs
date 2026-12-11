//! Currency-specific CLDR selection shared by every backend and native preview.

use linguini_cldr::{
    compiled_compact_currency_formats, compiled_currency_formatting, compiled_currency_fraction,
    compiled_currency_narrow_symbol, compiled_currency_symbol, compiled_number_formatting,
    CompactCurrencyPattern, CurrencyFormatData, NumberAffix, NumberAffixPart, NumberPattern,
};
use unicode_general_category::{get_general_category, GeneralCategory};

use super::{CompactDecimalPlan, CompactForm, NumberAffixPlan, NumberFormatPlan};

use linguini_core::formatting::{
    CurrencyCode, CurrencyDisplay, CurrencyOptions, CurrencyStyle, CurrencyUsage,
};

#[derive(Clone, Copy)]
pub(super) struct CurrencyMarkers<'a> {
    pub(super) locale: &'a str,
    pub(super) name: Option<&'a str>,
    pub(super) symbol: &'a str,
    pub(super) code: Option<&'a str>,
}

impl<'a> CurrencyMarkers<'a> {
    pub(super) fn new(locale: &'a str, symbol: Option<&'a str>, code: Option<&'a str>) -> Self {
        Self {
            locale,
            name: None,
            symbol: symbol.unwrap_or("¤"),
            code,
        }
    }

    pub(super) fn narrow(self) -> Option<&'a str> {
        let code = self.code?;
        Some(compiled_currency_narrow_symbol(self.locale, code).unwrap_or(code))
    }
}

impl NumberFormatPlan {
    /// Parse a caller-supplied currency code at an external input boundary.
    pub fn parse_currency(locale: &str, code: &str, accounting: bool) -> Option<Self> {
        Self::parse_currency_with_display(locale, code, accounting, "symbol")
    }

    /// Parse caller-supplied currency display options at an external input boundary.
    pub fn parse_currency_with_display(
        locale: &str,
        code: &str,
        accounting: bool,
        display: &str,
    ) -> Option<Self> {
        Self::parse_currency_with_usage(locale, code, accounting, display, "standard")
    }

    /// Parse external spellings once, then construct the semantic currency plan.
    pub fn parse_currency_with_usage(
        locale: &str,
        code: &str,
        accounting: bool,
        display: &str,
        usage: &str,
    ) -> Option<Self> {
        Self::currency(
            locale,
            &CurrencyOptions {
                code: CurrencyCode::parse(code)?,
                accounting,
                display: CurrencyDisplay::parse(display)?,
                usage: CurrencyUsage::parse(usage)?,
                style: CurrencyStyle::Standard,
            },
        )
    }

    /// Compile validated currency options, independently of source or target syntax.
    pub fn currency(locale: &str, options: &CurrencyOptions) -> Option<Self> {
        let CurrencyOptions {
            code,
            accounting,
            display,
            usage,
            style,
        } = *options;
        let cash = match usage {
            CurrencyUsage::Standard => false,
            CurrencyUsage::Cash => true,
        };
        let code = code.as_str();
        let numbers = compiled_number_formatting(locale)?;
        let currency = compiled_currency_formatting(locale)?;
        let symbol = match display {
            CurrencyDisplay::Symbol => Some(compiled_currency_symbol(locale, code).unwrap_or(code)),
            CurrencyDisplay::NarrowSymbol => {
                Some(compiled_currency_narrow_symbol(locale, code).unwrap_or(code))
            }
            CurrencyDisplay::Code => Some(code),
            CurrencyDisplay::Name => None,
        };
        let markers = CurrencyMarkers::new(locale, symbol, Some(code));
        let mut pattern = if display == CurrencyDisplay::Name {
            numbers.decimal_pattern
        } else {
            select_pattern(&currency, markers, accounting)
        };
        let numbers = linguini_cldr::NumberFormatData {
            decimal_symbol: currency.decimal_symbol,
            group_symbol: currency.group_symbol,
            ..numbers
        };
        let (digits, rounding) = match style {
            CurrencyStyle::CompactShort => {
                if cash || display == CurrencyDisplay::Name {
                    return None;
                }
                // Compact amounts have variable precision even for zero-minor-unit currencies.
                pattern.positive.min_fraction_digits = 0;
                pattern.positive.max_fraction_digits = 1;
                let mut plan = Self::compile(&pattern, markers, &numbers, None)?;
                plan.set_compact(compact_currency(locale, markers, &numbers)?);
                return Some(plan);
            }
            CurrencyStyle::Standard => {
                let fraction = compiled_currency_fraction(code)?;
                if cash {
                    (fraction.cash_digits, fraction.cash_rounding)
                } else {
                    (fraction.digits, fraction.rounding)
                }
            }
        };
        pattern.positive.min_fraction_digits = digits;
        pattern.positive.max_fraction_digits = digits;
        let mut plan = Self::compile(&pattern, markers, &numbers, Some(&rounding.to_string()))?;
        if display == CurrencyDisplay::Name {
            plan.select_currency_names(locale, code)?;
        }
        Some(plan)
    }
}

fn compact_currency(
    locale: &str,
    markers: CurrencyMarkers<'_>,
    numbers: &linguini_cldr::NumberFormatData,
) -> Option<CompactDecimalPlan> {
    let tiers = compiled_compact_currency_formats(locale)?;
    CompactDecimalPlan::compile(locale, tiers, |pattern| {
        let CompactCurrencyPattern::Scaled { base, alpha } = pattern else {
            return Some(CompactForm::Standard);
        };
        let selected = alpha
            .filter(|_| {
                // Only a slot directly bordering the digits needs letter spacing.
                (base.prefix == NumberAffix::CurrencySymbol
                    && currency_boundary_is_letter(base.prefix, markers, true))
                    || (base.suffix == NumberAffix::CurrencySymbol
                        && currency_boundary_is_letter(base.suffix, markers, false))
            })
            .unwrap_or(base);
        Some(CompactForm::Scaled(NumberAffixPlan::resolve(
            selected.prefix,
            selected.suffix,
            selected.negative,
            markers,
            numbers,
        )?))
    })
}

fn select_pattern(
    currency: &CurrencyFormatData,
    markers: CurrencyMarkers<'_>,
    accounting: bool,
) -> NumberPattern {
    let (base, alternative) = match (accounting, currency.accounting_pattern) {
        (true, Some(pattern)) => (pattern, currency.accounting_alpha_next_to_number),
        _ => (
            currency.standard_pattern,
            currency.standard_alpha_next_to_number,
        ),
    };
    alternative
        .copied()
        .filter(|_| {
            currency_boundary_is_letter(base.positive.prefix, markers, true)
                || currency_boundary_is_letter(base.positive.suffix, markers, false)
        })
        .unwrap_or(base)
}

fn currency_boundary_is_letter(
    affix: NumberAffix,
    markers: CurrencyMarkers<'_>,
    prefix: bool,
) -> bool {
    let letter_boundary = |symbol: &str| {
        if prefix {
            symbol.chars().next_back()
        } else {
            symbol.chars().next()
        }
        .is_some_and(is_letter)
    };
    let slot = |part: &NumberAffixPart| match part {
        NumberAffixPart::Literal(_)
        | NumberAffixPart::PercentSymbol
        | NumberAffixPart::PerMilleSymbol => None,
        NumberAffixPart::CurrencySymbol => Some(letter_boundary(markers.symbol)),
        NumberAffixPart::CurrencyName => markers.name.map(letter_boundary),
        NumberAffixPart::NarrowCurrencySymbol => markers.narrow().map(letter_boundary),
        // Resolved ISO currency codes consist of three ASCII letters.
        NumberAffixPart::CurrencyCode => Some(true),
    };
    match affix {
        NumberAffix::Literal(_) => false,
        NumberAffix::CurrencySymbol => letter_boundary(markers.symbol),
        NumberAffix::CurrencyCode => true,
        NumberAffix::Parts(parts) => if prefix {
            parts.iter().rev().find_map(slot)
        } else {
            parts.iter().find_map(slot)
        }
        .unwrap_or(false),
    }
}

fn is_letter(character: char) -> bool {
    matches!(
        get_general_category(character),
        GeneralCategory::UppercaseLetter
            | GeneralCategory::LowercaseLetter
            | GeneralCategory::TitlecaseLetter
            | GeneralCategory::ModifierLetter
            | GeneralCategory::OtherLetter
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn markers(symbol: &str) -> CurrencyMarkers<'_> {
        CurrencyMarkers::new("en", Some(symbol), Some("CAD"))
    }

    #[test]
    fn currency_codes_use_the_slot_nearest_the_number_for_letter_boundaries() {
        let narrow = NumberAffix::Parts(&[NumberAffixPart::NarrowCurrencySymbol]);
        assert!(!currency_boundary_is_letter(narrow, markers("CAD"), true));
        assert!(currency_boundary_is_letter(
            narrow,
            CurrencyMarkers::new("en", Some("$"), Some("CHF")),
            false,
        ));
        for (affix, prefix, suffix) in [
            (NumberAffix::CurrencyCode, true, true),
            (NumberAffix::CurrencySymbol, false, false),
            (NumberAffix::Literal("¤¤"), false, false),
            (
                NumberAffix::Parts(&[
                    NumberAffixPart::CurrencyCode,
                    NumberAffixPart::CurrencySymbol,
                ]),
                false,
                true,
            ),
            (
                NumberAffix::Parts(&[
                    NumberAffixPart::CurrencySymbol,
                    NumberAffixPart::CurrencyCode,
                ]),
                true,
                false,
            ),
        ] {
            let mut currency = compiled_currency_formatting("en").unwrap();
            let alternative = *currency.standard_alpha_next_to_number.unwrap();
            currency.standard_pattern.positive.prefix = affix;
            currency.standard_pattern.positive.suffix = NumberAffix::Literal("");
            assert_eq!(
                select_pattern(&currency, markers("$"), false),
                if prefix {
                    alternative
                } else {
                    currency.standard_pattern
                }
            );
            currency.standard_pattern.positive.prefix = NumberAffix::Literal("");
            currency.standard_pattern.positive.suffix = affix;
            assert_eq!(
                select_pattern(&currency, markers("$"), false),
                if suffix {
                    alternative
                } else {
                    currency.standard_pattern
                }
            );
        }
    }

    #[test]
    fn currency_selection_uses_category_l_at_the_correct_symbol_end() {
        assert_eq!(unicode_general_category::UNICODE_VERSION, (16, 0, 0));
        let currency = compiled_currency_formatting("en").unwrap();
        let alternative = *currency.standard_alpha_next_to_number.unwrap();
        for (symbol, letter) in [
            ("CHF", true),
            ("$US", true),
            ("US$", false),
            ("CN¥", false),
            ("ǅ", true),
            ("ʰ", true),
            ("𐐀", true),
            ("日", true),
            ("Ⅰ", false),
            ("\u{345}", false),
            ("\u{903}", false),
            ("A\u{301}", false),
            ("A\u{200f}", false),
            ("", false),
        ] {
            assert_eq!(
                select_pattern(&currency, markers(symbol), false),
                if letter {
                    alternative
                } else {
                    currency.standard_pattern
                },
                "prefix {symbol:?}"
            );
        }
        let currency = compiled_currency_formatting("km").unwrap();
        for (symbol, letter) in [
            ("US$", true),
            ("$US", false),
            ("\u{301}A", false),
            ("A\u{301}", true),
        ] {
            assert_eq!(
                select_pattern(&currency, markers(symbol), false),
                if letter {
                    *currency.standard_alpha_next_to_number.unwrap()
                } else {
                    currency.standard_pattern
                },
                "suffix {symbol:?}"
            );
        }
    }

    #[test]
    fn currency_style_fallback_and_literal_marks_do_not_select_unrelated_alternatives() {
        let mut currency = compiled_currency_formatting("en").unwrap();
        let base = currency.standard_pattern;
        currency.standard_alpha_next_to_number = None;
        assert_eq!(select_pattern(&currency, markers("CHF"), false), base);
        currency.accounting_pattern = None;
        assert_eq!(select_pattern(&currency, markers("CHF"), true), base);
        let mut currency = compiled_currency_formatting("en").unwrap();
        currency.standard_pattern.positive.prefix = NumberAffix::Literal("¤");
        assert_eq!(
            select_pattern(&currency, markers("CHF"), false),
            currency.standard_pattern
        );
        currency.standard_pattern.positive.prefix = NumberAffix::Parts(&[
            NumberAffixPart::Literal("v1:"),
            NumberAffixPart::CurrencySymbol,
        ]);
        assert_eq!(
            select_pattern(&currency, markers("CHF"), false),
            *currency.standard_alpha_next_to_number.unwrap()
        );
        assert_eq!(
            NumberFormatPlan::parse_currency("en", "chf", true),
            NumberFormatPlan::parse_currency("en", "CHF", true)
        );
        let unknown = NumberFormatPlan::parse_currency("en", "zzz", false).unwrap();
        assert_eq!(unknown.affixes.prefix, "ZZZ\u{a0}");
        assert!(NumberFormatPlan::parse_currency("en", "bad-code", false).is_none());
    }
}

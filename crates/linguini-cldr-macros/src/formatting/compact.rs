mod currency;

use super::{
    compile_affix, find_number_skeleton, parse_number_pattern, split_number_subpatterns,
    CompiledAffix, NumberAffixSymbols, NumberPatternPart,
};
use linguini_cldr::{CardinalCategory, CompactCount, NumberAffixPart};
use proc_macro2::{Ident, Span, TokenStream};
use quote::quote;
use serde_json::Value;
use std::collections::BTreeMap;

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Pattern {
    Decimal,
    Literal {
        positive: String,
        negative: String,
    },
    Scaled {
        prefix: String,
        suffix: String,
        negative_prefix: String,
        negative_suffix: String,
    },
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Tier<P> {
    magnitude: u8,
    divisor_exponent: u8,
    forms: Vec<(CompactCount, P)>,
}

type CompactTables<P = Pattern> = BTreeMap<Vec<Tier<P>>, Vec<String>>;

#[derive(Default)]
pub(super) struct CompactFormats {
    short: CompactTables,
    long: CompactTables,
    currency: CompactTables<currency::CurrencyPattern>,
}

impl CompactFormats {
    pub(super) fn record(
        &mut self,
        value: &Value,
        locale: &str,
        numbering_system: &str,
    ) -> Result<(), String> {
        let numbers = &value["main"][locale]["numbers"];
        let formats = &numbers[format!("decimalFormats-numberSystem-{numbering_system}")];
        let symbols = NumberAffixSymbols::extract(
            &numbers[format!("symbols-numberSystem-{numbering_system}")],
        )?;
        for (style, tables) in [("short", &mut self.short), ("long", &mut self.long)] {
            let patterns = formats[style]["decimalFormat"]
                .as_object()
                .ok_or_else(|| format!("missing {style} compact decimal patterns"))?;
            let tiers = parse_tiers(patterns.keys().map(String::as_str), |key| {
                let value = patterns[key]
                    .as_str()
                    .ok_or("compact pattern is not a string")?;
                parse_pattern(value, &symbols)
            })
            .map_err(|error| format!("{style} compact decimal: {error}"))?;
            tables.entry(tiers).or_default().push(locale.to_owned());
        }
        let tiers = currency::tiers(numbers, numbering_system, &symbols)?;
        self.currency
            .entry(tiers)
            .or_default()
            .push(locale.to_owned());
        Ok(())
    }

    pub(super) fn table_counts(&self) -> (usize, usize, usize) {
        (self.short.len(), self.long.len(), self.currency.len())
    }

    pub(super) fn generate(self) -> TokenStream {
        let short = table_tokens(&self.short, decimal_tokens);
        let long = table_tokens(&self.long, decimal_tokens);
        let currency = table_tokens(&self.currency, currency::tokens);
        quote! {
            fn generated_compact_short(locale: &str) -> Option<&'static [CompactTier]> {
                match locale { #(#short)* _ => None }
            }
            fn generated_compact_long(locale: &str) -> Option<&'static [CompactTier]> {
                match locale { #(#long)* _ => None }
            }
            fn generated_compact_currency(locale: &str) -> Option<&'static [CompactTier<CompactCurrencyPattern>]> {
                match locale { #(#currency)* _ => None }
            }
        }
    }
}

fn parse_tiers<'a, P>(
    keys: impl Iterator<Item = &'a str>,
    parse: impl Fn(&str) -> Result<(Option<u8>, P), String>,
) -> Result<Vec<Tier<P>>, String> {
    let mut tiers = BTreeMap::<u8, (Option<u8>, Vec<(CompactCount, P)>)>::new();
    for key in keys {
        let (power, count) = key
            .split_once("-count-")
            .ok_or_else(|| format!("invalid compact format key `{key}`"))?;
        let zeros = power
            .strip_prefix('1')
            .filter(|zeros| !zeros.is_empty() && zeros.bytes().all(|byte| byte == b'0'))
            .ok_or_else(|| format!("compact magnitude is not a power of ten: `{power}`"))?;
        let magnitude = u8::try_from(zeros.len()).map_err(|_| "compact magnitude is too large")?;
        let count = if count == "1" {
            CompactCount::ExactOne
        } else {
            CompactCount::Cardinal(
                CardinalCategory::parse(count)
                    .ok_or_else(|| format!("unsupported compact count `{count}`"))?,
            )
        };
        let (width, pattern) = parse(key)?;
        let (divisor, forms) = tiers.entry(magnitude).or_default();
        if let Some(width) = width {
            let exponent = magnitude
                .checked_add(1)
                .and_then(|digits| digits.checked_sub(width))
                .ok_or_else(|| format!("compact width exceeds magnitude: `{key}`"))?;
            if *divisor.get_or_insert(exponent) != exponent {
                return Err(format!("compact widths disagree at magnitude `{power}`"));
            }
        }
        forms.push((count, pattern));
    }
    let tiers = tiers
        .into_iter()
        .map(|(magnitude, (divisor, mut forms))| {
            if !forms
                .iter()
                .any(|(count, _)| *count == CompactCount::Cardinal(CardinalCategory::Other))
            {
                return Err(format!("compact magnitude {magnitude} has no other form"));
            }
            forms.sort_by_key(|(count, _)| *count);
            Ok(Tier {
                magnitude,
                divisor_exponent: divisor.unwrap_or(0),
                forms,
            })
        })
        .collect::<Result<Vec<_>, String>>()?;
    if tiers
        .windows(2)
        .any(|tiers| tiers[0].divisor_exponent > tiers[1].divisor_exponent)
    {
        return Err("compact divisors decrease as the magnitude grows".to_owned());
    }
    Ok(tiers)
}

fn parse_pattern(
    pattern: &str,
    symbols: &NumberAffixSymbols,
) -> Result<(Option<u8>, Pattern), String> {
    if pattern == "0" {
        return Ok((None, Pattern::Decimal));
    }
    if find_number_skeleton(pattern).is_none() {
        let parts = split_number_subpatterns(pattern)?;
        let [positive] = parts.as_slice() else {
            return Err(format!(
                "invalid literal compact number pattern `{pattern}`"
            ));
        };
        let (positive, scale) = compile_affix(positive, symbols)?;
        if scale != 1 {
            return Err(format!("invalid compact literal scale `{pattern}`"));
        }
        let positive = literal_affix(positive)?;
        let negative = format!("{}{positive}", symbols.minus);
        return Ok((None, Pattern::Literal { positive, negative }));
    }
    let compiled = parse_number_pattern(pattern, symbols)?;
    let width = compiled.positive.min_integer_digits;
    let (prefix, suffix) = compact_affixes(compiled.positive, width)?;
    let (negative_prefix, negative_suffix) = match compiled.negative {
        Some(negative) => compact_affixes(negative, width)?,
        None => (format!("{}{prefix}", symbols.minus), suffix.clone()),
    };
    Ok((
        Some(width),
        Pattern::Scaled {
            prefix,
            suffix,
            negative_prefix,
            negative_suffix,
        },
    ))
}

fn compact_affixes(part: NumberPatternPart, width: u8) -> Result<(String, String), String> {
    validate_shape(&part, width)?;
    Ok((literal_affix(part.prefix)?, literal_affix(part.suffix)?))
}

fn validate_shape(part: &NumberPatternPart, width: u8) -> Result<(), String> {
    if part.min_integer_digits != width
        || width == 0
        || part.max_integer_digits.is_some()
        || part.max_fraction_digits != 0
        || part.decimal_separator_always
        || part.primary_group_size.is_some()
        || part.max_significant_digits.is_some()
        || part.rounding_increment.is_some()
        || part.exponent_digits.is_some()
        || part.padding.is_some()
        || part.scale != 1
    {
        return Err("unsupported numeric operations in compact pattern".to_owned());
    }
    Ok(())
}

fn literal_affix(parts: CompiledAffix) -> Result<String, String> {
    parts
        .into_iter()
        .map(|part| match part {
            NumberAffixPart::Literal(text) => Ok(text),
            _ => Err("compact decimal affix is not literal".to_owned()),
        })
        .collect()
}

fn table_tokens<P>(tables: &CompactTables<P>, emit: fn(&P) -> TokenStream) -> Vec<TokenStream> {
    tables.iter().map(|(tiers, locales)| {
        let tiers = tiers.iter().map(|Tier { magnitude, divisor_exponent, forms }| {
            let forms = forms.iter().map(|(count, pattern)| {
                let count = match count {
                    CompactCount::ExactOne => quote! { CompactCount::ExactOne },
                    CompactCount::Cardinal(category) => {
                        let variant = Ident::new(&format!("{category:?}"), Span::call_site());
                        quote! { CompactCount::Cardinal(CardinalCategory::#variant) }
                    }
                };
                let pattern = emit(pattern);
                quote! { (#count, #pattern) }
            });
            quote! { CompactTier { magnitude: #magnitude, divisor_exponent: #divisor_exponent, forms: &[#(#forms),*] } }
        });
        quote! { #(#locales)|* => Some(&[#(#tiers),*]), }
    }).collect()
}

fn decimal_tokens(pattern: &Pattern) -> TokenStream {
    match pattern {
        Pattern::Decimal => quote! { CompactPattern::Decimal },
        Pattern::Literal { positive, negative } => {
            quote! { CompactPattern::Literal { positive: #positive, negative: #negative } }
        }
        Pattern::Scaled {
            prefix,
            suffix,
            negative_prefix,
            negative_suffix,
        } => {
            quote! { CompactPattern::Scaled { prefix: #prefix, suffix: #suffix, negative_prefix: #negative_prefix, negative_suffix: #negative_suffix } }
        }
    }
}

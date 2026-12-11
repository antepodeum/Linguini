use std::collections::BTreeSet;

use linguini_cldr::{CompactCurrencyLayout, CompactCurrencyPattern, NumberAffixPart};
use proc_macro2::TokenStream;
use quote::quote;
use serde_json::Value;

use super::super::affix_tokens;
use super::{
    parse_number_pattern, parse_tiers, validate_shape, CompiledAffix, NumberAffixSymbols,
    NumberPatternPart, Tier,
};

pub(super) type CurrencyPattern = CompactCurrencyPattern<CompiledAffix>;
type Layout = CompactCurrencyLayout<CompiledAffix>;

const ALPHA: &str = "-alt-alphaNextToNumber";

pub(super) fn tiers(
    numbers: &Value,
    system: &str,
    symbols: &NumberAffixSymbols,
) -> Result<Vec<Tier<CurrencyPattern>>, String> {
    // Some non-Latin systems supply symbols and digits but inherit the locale's Latin layout.
    let short = &numbers[format!("currencyFormats-numberSystem-{system}")]["short"]["standard"];
    let patterns = if short.is_null() {
        &numbers["currencyFormats-numberSystem-latn"]["short"]["standard"]
    } else {
        short
    }
    .as_object()
    .filter(|table| !table.is_empty())
    .ok_or("missing short compact currency patterns")?;
    let keys: BTreeSet<_> = patterns
        .keys()
        .map(|key| key.strip_suffix(ALPHA).unwrap_or(key))
        .collect();
    parse_tiers(keys.into_iter(), |key| {
        // Kabyle supplies a count-specific alternate without a matching base.
        let base = patterns
            .get(key)
            .or_else(|| {
                let (power, _) = key.split_once("-count-")?;
                patterns.get(&format!("{power}-count-other"))
            })
            .and_then(Value::as_str)
            .ok_or_else(|| format!("missing compact currency base for {key}"))?;
        let alpha = patterns.get(&format!("{key}{ALPHA}"));
        if base == "0" && alpha.is_none_or(|value| value == "0") {
            return Ok((None, CurrencyPattern::Standard));
        }
        let (width, base) = layout(base, symbols)?;
        let alpha = alpha
            .map(|value| {
                let (other_width, alternate) = layout(
                    value.as_str().ok_or("invalid compact currency alternate")?,
                    symbols,
                )?;
                if other_width != width {
                    return Err(format!(
                        "compact currency alternate has different width for {key}"
                    ));
                }
                Ok(alternate)
            })
            .transpose()?;
        Ok((Some(width), CurrencyPattern::Scaled { base, alpha }))
    })
}

fn layout(pattern: &str, symbols: &NumberAffixSymbols) -> Result<(u8, Layout), String> {
    let parsed = parse_number_pattern(pattern, symbols)?;
    let width = parsed.positive.min_integer_digits;
    let affixes = |part: NumberPatternPart| {
        validate_shape(&part, width)?;
        let mut slots = part
            .prefix
            .iter()
            .chain(&part.suffix)
            .filter(|part| !matches!(part, NumberAffixPart::Literal(_)));
        if !matches!(slots.next(), Some(NumberAffixPart::CurrencySymbol)) || slots.next().is_some()
        {
            return Err(format!("expected one currency symbol slot in `{pattern}`"));
        }
        Ok((part.prefix, part.suffix))
    };
    let (prefix, suffix) = affixes(parsed.positive)?;
    let negative = parsed.negative.map(affixes).transpose()?;
    Ok((
        width,
        Layout {
            prefix,
            suffix,
            negative,
        },
    ))
}

pub(super) fn tokens(pattern: &CurrencyPattern) -> TokenStream {
    match pattern {
        CurrencyPattern::Standard => quote! { CompactCurrencyPattern::Standard },
        CurrencyPattern::Scaled { base, alpha } => {
            let base = layout_tokens(base);
            let alpha = match alpha {
                Some(layout) => {
                    let layout = layout_tokens(layout);
                    quote! { Some(#layout) }
                }
                None => quote! { None },
            };
            quote! { CompactCurrencyPattern::Scaled { base: #base, alpha: #alpha } }
        }
    }
}

fn layout_tokens(layout: &Layout) -> TokenStream {
    let prefix = affix_tokens(&layout.prefix);
    let suffix = affix_tokens(&layout.suffix);
    let negative = match &layout.negative {
        Some((prefix, suffix)) => {
            let prefix = affix_tokens(prefix);
            let suffix = affix_tokens(suffix);
            quote! { Some((#prefix, #suffix)) }
        }
        None => quote! { None },
    };
    quote! { CompactCurrencyLayout { prefix: #prefix, suffix: #suffix, negative: #negative } }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn only_a_single_real_currency_slot_and_matching_scale_are_valid() {
        let symbols = NumberAffixSymbols {
            minus: "−".into(),
            plus: "+".into(),
            percent: "%".into(),
            per_mille: "‰".into(),
        };
        for pattern in ["'¤'0K", "¤0K¤", "¤¤0K", "¤0.0K", "¤0K;-0K"] {
            assert!(layout(pattern, &symbols).is_err(), "{pattern}");
        }
        let numbers = json!({"currencyFormats-numberSystem-latn": {"short": {"standard": {
            "1000-count-other": "¤0K",
            "1000-count-other-alt-alphaNextToNumber": "¤ 00K"
        }}}});
        assert!(tiers(&numbers, "latn", &symbols)
            .unwrap_err()
            .contains("different width"));
    }
}

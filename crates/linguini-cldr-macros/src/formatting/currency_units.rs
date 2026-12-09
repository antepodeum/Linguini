use linguini_cldr::CurrencyUnitCount as Count;
use proc_macro2::{Ident, Literal, Span, TokenStream};
use quote::quote;
use serde_json::Value;
use std::collections::BTreeMap;

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Names {
    general: Option<String>,
    counted: Vec<(Count, String)>,
}

type CurrencyNames = Vec<(String, Names)>;
type UnitLayouts = Vec<(Count, bool, String)>;

#[derive(Default)]
pub(super) struct CurrencyUnits {
    names: BTreeMap<CurrencyNames, Vec<String>>,
    layouts: BTreeMap<UnitLayouts, Vec<String>>,
}

impl CurrencyUnits {
    pub(super) fn name_table_count(&self) -> usize {
        self.names.len()
    }

    pub(super) fn record(
        &mut self,
        numbers: &Value,
        currencies: &Value,
        locale: &str,
    ) -> Result<(), String> {
        let currency_data = &numbers["main"][locale]["numbers"];
        let numbering_system =
            super::string_field(currency_data, "defaultNumberingSystem", "numbers")?;
        let formats = super::currency_formats(currency_data, &numbering_system)?;
        let mut layouts = Vec::new();
        for (key, value) in formats.as_object().ok_or("invalid currency formats")? {
            if let Some(key) = key.strip_prefix("unitPattern-count-") {
                let count = parse_count(key)?;
                let pattern = value
                    .as_str()
                    .ok_or("currency unit pattern is not a string")?;
                let (name_first, separator) = parse_layout(pattern)?;
                layouts.push((count, name_first, separator.to_owned()));
            }
        }
        layouts.sort();
        if !layouts.is_empty() {
            self.layouts
                .entry(layouts)
                .or_default()
                .push(locale.to_owned());
        }

        let currencies = super::currency_table(currencies, locale)?;
        let mut names = Vec::new();
        for (code, entry) in currencies {
            let entry = entry
                .as_object()
                .ok_or_else(|| format!("invalid currency record `{code}`"))?;
            if let Some(unit) = currency_names(entry, locale == "und")
                .map_err(|error| format!("{code}: {error}"))?
            {
                names.push((code.to_owned(), unit));
            }
        }
        names.sort();
        if !names.is_empty() {
            self.names.entry(names).or_default().push(locale.to_owned());
        }
        Ok(())
    }

    pub(super) fn generate(self) -> Result<TokenStream, String> {
        let layout_arms = self.layouts.iter().map(|(layouts, locales)| {
            let entries = layouts.iter().map(|(count, name_first, separator)| {
                let count = count_variant(*count);
                quote! {
                    (CurrencyUnitCount::#count, CurrencyUnitLayout { name_first: #name_first, separator: #separator })
                }
            });
            quote! { #(#locales)|* => Some(&[#(#entries),*]), }
        });
        let name_arms = self.names.iter().map(|(names, locales)| {
            let (codes, offsets, names) = pack_names(names)
                .map_err(|error| format!("{} currency names: {error}", locales[0]))?;
            Ok(quote! { #(#locales)|* => Some(CurrencyNameTable { codes: #codes, offsets: #offsets, names: #names }), })
        }).collect::<Result<Vec<_>, String>>()?;
        Ok(quote! {
            fn generated_currency_unit_layouts(locale: &str) -> Option<&'static [(CurrencyUnitCount, CurrencyUnitLayout)]> {
                match locale { #(#layout_arms)* _ => None }
            }
            fn generated_currency_names(locale: &str) -> Option<CurrencyNameTable> {
                match locale { #(#name_arms)* _ => None }
            }
        })
    }
}

fn pack_names(entries: &CurrencyNames) -> Result<(String, Literal, String), String> {
    let mut codes = String::new();
    let mut offsets = vec![0, 0];
    let mut values = String::new();
    for (code, names) in entries {
        if code.len() != 3 || !code.bytes().all(|byte| byte.is_ascii_uppercase()) {
            return Err(format!("invalid currency code `{code}`"));
        }
        codes.push_str(code);
        let mask: u8 = names
            .counted
            .iter()
            .map(|(count, _)| 1 << (*count as u8))
            .sum();
        values.push(char::from(mask));
        for value in names
            .counted
            .iter()
            .map(|(_, name)| name)
            .chain(names.general.iter())
        {
            if value.contains('\0') {
                return Err(format!("invalid embedded NUL in currency name `{code}`"));
            }
            values.push_str(value);
            values.push('\0');
        }
        let end =
            u16::try_from(values.len()).map_err(|_| "currency name table exceeds u16 offsets")?;
        offsets.extend_from_slice(&end.to_be_bytes());
    }
    Ok((codes, Literal::byte_string(&offsets), values))
}

fn currency_names(
    entry: &serde_json::Map<String, Value>,
    is_root: bool,
) -> Result<Option<Names>, String> {
    let text = |value: &Value| {
        value
            .as_str()
            .filter(|text| !text.is_empty())
            .map(str::to_owned)
            .ok_or_else(|| "invalid currency display name".to_owned())
    };
    let mut counted = Vec::new();
    for (key, value) in entry {
        if let Some(key) = key.strip_prefix("displayName-count-") {
            counted.push((parse_count(key)?, text(value)?));
        }
    }
    counted.sort();
    let general = entry.get("displayName").map(text).transpose()?;
    if counted.is_empty() && general.is_none() {
        return Ok(None);
    }
    // This locale's other-count name always takes precedence over its general name.
    let general = if !is_root && counted.iter().any(|(count, _)| *count == Count::Other) {
        None
    } else {
        general
    };
    Ok(Some(Names { general, counted }))
}

fn parse_layout(pattern: &str) -> Result<(bool, &str), String> {
    let (name_first, separator) = if let Some(separator) = pattern
        .strip_prefix("{0}")
        .and_then(|tail| tail.strip_suffix("{1}"))
    {
        (false, separator)
    } else if let Some(separator) = pattern
        .strip_prefix("{1}")
        .and_then(|tail| tail.strip_suffix("{0}"))
    {
        (true, separator)
    } else {
        return Err(format!("invalid currency unit pattern `{pattern}`"));
    };
    if separator.contains(['{', '}']) {
        return Err(format!("invalid currency unit pattern `{pattern}`"));
    }
    Ok((name_first, separator))
}

fn parse_count(key: &str) -> Result<Count, String> {
    Count::parse(key).ok_or_else(|| format!("unsupported currency unit count `{key}`"))
}

fn count_variant(count: Count) -> Ident {
    Ident::new(
        match count {
            Count::Zero => "Zero",
            Count::One => "One",
            Count::Two => "Two",
            Count::Few => "Few",
            Count::Many => "Many",
            Count::Other => "Other",
        },
        Span::call_site(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn currency_unit_patterns_are_validated_and_split_offline() {
        assert_eq!(parse_layout("{0} de {1}").unwrap(), (false, " de "));
        assert_eq!(parse_layout("{1}{0}").unwrap(), (true, ""));
        for pattern in ["{0}{0}{1}", "{0}{2}", "{1}", "{2} {0} {1}", "{0} {1}!"] {
            assert!(parse_layout(pattern).is_err(), "{pattern}");
        }
    }
}

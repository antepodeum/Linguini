use crate::source_paths::CldrSource;
use linguini_cldr::{HourCycle, HourFormat, HourPeriod};
use proc_macro2::TokenStream;
use quote::quote;
use serde_json::Value;
use std::{collections::BTreeMap, fs};

pub(crate) fn generate_hour_preferences(
    source: &CldrSource,
) -> Result<(TokenStream, usize), String> {
    let path = source.supplemental_path("timeData");
    let text = fs::read_to_string(&path).map_err(|error| format!("{}: {error}", path.display()))?;
    let document: Value =
        serde_json::from_str(&text).map_err(|error| format!("{}: {error}", path.display()))?;
    let records = document["supplemental"]["timeData"]
        .as_object()
        .filter(|records| records.contains_key("001"))
        .ok_or("time data lacks the world hour preferences")?;
    let mut groups = BTreeMap::<_, Vec<&str>>::new();
    for (key, value) in records {
        let preferred = value["_preferred"]
            .as_str()
            .and_then(parse_cycle)
            .ok_or_else(|| format!("{key}: invalid preferred hour cycle"))?;
        let allowed: Vec<_> = value["_allowed"]
            .as_str()
            .ok_or_else(|| format!("{key}: missing allowed hour formats"))?
            .split_ascii_whitespace()
            .map(|form| {
                parse_format(form)
                    .ok_or_else(|| format!("{key}: invalid allowed hour format {form}"))
            })
            .collect::<Result<_, _>>()?;
        if allowed.is_empty() {
            return Err(format!("{key}: empty allowed hour formats"));
        }
        groups.entry((preferred, allowed)).or_default().push(key);
    }

    let arms = groups.iter().map(|((preferred, allowed), keys)| {
        let preferred = cycle_tokens(*preferred);
        let allowed = allowed.iter().map(|form| {
            let cycle = cycle_tokens(form.cycle);
            let period = match form.period {
                None => quote!(None),
                Some(HourPeriod::AmPm) => quote!(Some(HourPeriod::AmPm)),
                Some(HourPeriod::Fixed) => quote!(Some(HourPeriod::Fixed)),
                Some(HourPeriod::Flexible) => quote!(Some(HourPeriod::Flexible)),
            };
            quote!(HourFormat { cycle: #cycle, period: #period })
        });
        quote!(#(#keys)|* => Some(HourPreferences { preferred: #preferred, allowed: &[#(#allowed),*] }),)
    });
    Ok((
        quote! {
            pub(crate) fn generated_hour_preferences(key: &str) -> Option<HourPreferences> {
                match key { #(#arms)* _ => None }
            }
        },
        records.len(),
    ))
}

fn cycle_tokens(cycle: HourCycle) -> TokenStream {
    match cycle {
        HourCycle::H11 => quote!(HourCycle::H11),
        HourCycle::H12 => quote!(HourCycle::H12),
        HourCycle::H23 => quote!(HourCycle::H23),
        HourCycle::H24 => quote!(HourCycle::H24),
    }
}

fn parse_cycle(source: &str) -> Option<HourCycle> {
    Some(match source {
        "K" => HourCycle::H11,
        "h" => HourCycle::H12,
        "H" => HourCycle::H23,
        "k" => HourCycle::H24,
        _ => return None,
    })
}

fn parse_format(source: &str) -> Option<HourFormat> {
    let boundary = source
        .char_indices()
        .nth(1)
        .map_or(source.len(), |(offset, _)| offset);
    let (hour, period) = source.split_at(boundary);
    let cycle = parse_cycle(hour)?;
    let period = match (cycle.is_twelve_hour(), period) {
        (false, "") => None,
        (true, "") => Some(HourPeriod::AmPm),
        (true, "b") => Some(HourPeriod::Fixed),
        (true, "B") => Some(HourPeriod::Flexible),
        _ => return None,
    };
    Some(HourFormat { cycle, period })
}

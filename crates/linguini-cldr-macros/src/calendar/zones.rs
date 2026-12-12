//! Compile localized zone labels once per unique locale table.

mod metazones;
mod regions;

use super::{read_json, CldrSource};
use proc_macro2::{Literal, TokenStream};
use quote::quote;
use serde_json::Value;
use std::collections::BTreeMap;

pub(crate) struct Coverage {
    pub(crate) ids: usize,
    pub(crate) city_tables: usize,
    pub(crate) region_tables: usize,
    pub(crate) primary_regions: usize,
    pub(crate) metazone_periods: usize,
    pub(crate) name_tables: usize,
}

struct ZoneIndex {
    // All spellings of a zone share its short ID and city slot.
    aliases: BTreeMap<String, (String, usize)>,
    locations: Vec<String>,
}

impl ZoneIndex {
    fn new(source: &CldrSource) -> Result<Self, String> {
        let path = source.bcp47().join("timezone.json");
        let data = read_json(&path)?;
        let zones = data
            .pointer("/keyword/u/tz")
            .and_then(Value::as_object)
            .ok_or("missing BCP 47 zone IDs")?;
        let mut aliases = BTreeMap::new();
        let mut locations = vec!["Etc/Unknown".to_owned()];
        for (short, record) in zones {
            if short.starts_with('_') || record.get("_deprecated") == Some(&Value::Bool(true)) {
                continue;
            }
            if !crate::locale::valid_extension_type(short) || short.contains('-') {
                return Err(format!("invalid short zone ID {short}"));
            }
            let names = record["_alias"].as_str().unwrap_or_default();
            // The first alias identifies the CLDR data key, even when IANA renamed it.
            let canonical = names
                .split_whitespace()
                .next()
                .ok_or_else(|| format!("missing aliases for zone {short}"))?;
            let slot = if canonical.starts_with("Etc/") {
                0
            } else {
                locations.push(canonical.to_owned());
                locations.len() - 1
            };
            for name in names.split_whitespace() {
                if aliases
                    .insert(name.to_owned(), (short.clone(), slot))
                    .is_some()
                {
                    return Err(format!("duplicate time zone {name}"));
                }
            }
        }
        Ok(Self { aliases, locations })
    }

    fn cities(&self, zones: &Value) -> Result<Vec<String>, String> {
        if !zones.is_object() {
            return Err("missing time zone names".to_owned());
        }
        self.locations
            .iter()
            .map(|name| {
                let zone = name.split('/').fold(zones, |entry, part| &entry[part]);
                match zone.get("exemplarCity") {
                    Some(city) => city
                        .as_str()
                        .filter(|value| !value.is_empty())
                        .map(str::to_owned)
                        .ok_or_else(|| format!("invalid exemplar city for {name}")),
                    None => Ok(name.rsplit('/').next().unwrap().replace('_', " ")),
                }
            })
            .collect()
    }
}

pub(crate) fn generate(source: &CldrSource) -> Result<(TokenStream, Coverage), String> {
    let index = ZoneIndex::new(source)?;
    let regions = regions::Regions::new(source, &index)?;
    let mut metazones = metazones::Metazones::new(source, &index)?;
    let territory_slots = regions.by_city.iter().map(|slot| match slot {
        Some((id, primary)) => quote! { Some((#id, #primary)) },
        None => quote! { None },
    });
    let mut territory_names = BTreeMap::<_, Vec<_>>::new();
    let ids = index.aliases.iter().map(|(name, (short, slot))| {
        quote! { #name => Some((#short,#slot)), }
    });
    let mut cities = BTreeMap::<_, Vec<_>>::new();
    let mut zones = Vec::new();
    for locale in source.locales() {
        let json = read_json(&source.dates_main().join(locale).join("timeZoneNames.json"))?;
        let data = &json["main"][locale]["dates"]["timeZoneNames"];
        metazones.add_locale(locale, data, &index)?;
        let row = index
            .cities(&data["zone"])
            .map_err(|error| format!("{locale}: {error}"))?;
        cities.entry(row).or_default().push(locale);
        let (prefix, suffix) = data["regionFormat"]
            .as_str()
            .and_then(|pattern| pattern.split_once("{0}"))
            .filter(|(_, suffix)| !suffix.contains("{0}"))
            .ok_or_else(|| format!("{locale}: invalid zone region format"))?;
        let fallback = data["fallbackFormat"]
            .as_str()
            .and_then(regions::FallbackFormat::parse)
            .ok_or_else(|| format!("{locale}: invalid zone fallback format"))?;
        let names = regions.names(source, locale)?;
        territory_names
            .entry((prefix.to_owned(), suffix.to_owned(), fallback, names))
            .or_default()
            .push(locale);
        let gmt = data["gmtFormat"].as_str().ok_or("missing gmtFormat")?;
        let zero = data["gmtZeroFormat"]
            .as_str()
            .ok_or("missing gmtZeroFormat")?;
        let hour = data["hourFormat"].as_str().ok_or("missing hourFormat")?;
        let utc_name = |width: &str| match data["zone"]["Etc"]["UTC"][width]["standard"].as_str() {
            Some(value) => quote! { Some(#value) },
            None => quote! { None },
        };
        let utc_long = utc_name("long");
        let utc_short = utc_name("short");
        zones.push(quote! { #locale => Some(TimeZoneFormatData { gmt_format: #gmt, gmt_zero_format: #zero, hour_format: #hour, utc_standard_long: #utc_long, utc_standard_short: #utc_short }), });
    }
    let coverage = Coverage {
        ids: index.aliases.len(),
        city_tables: cities.len(),
        region_tables: territory_names.len(),
        primary_regions: regions
            .by_city
            .iter()
            .flatten()
            .filter(|(_, primary)| *primary)
            .count(),
        metazone_periods: metazones.period_count,
        name_tables: metazones.table_count(),
    };
    let metazone_data = metazones.render()?;
    let mut city_arms = Vec::new();
    for (row, locales) in cities {
        let (offsets, names) = pack_names(row)?;
        city_arms.push(quote! { #(#locales)|* => Some((#offsets,#names)), });
    }
    let mut region_arms = Vec::new();
    for ((prefix, suffix, fallback, row), locales) in territory_names {
        let (offsets, names) = pack_names(row.names)?;
        let short = row
            .short
            .iter()
            .map(|(slot, name)| quote! { (#slot, #name) });
        let literals = fallback.literals;
        let place_first = fallback.place_first;
        region_arms.push(quote! { #(#locales)|* => Some(ZoneRegions {
            prefix:#prefix, suffix:#suffix, offsets:#offsets, names:#names,
            short: &[#(#short),*], fallback: [#(#literals),*], place_first: #place_first
        }), });
    }
    let codes = &regions.territories;
    Ok((
        quote! {
            #metazone_data
            const GENERATED_ZONE_COUNTRIES: &[&str] = &[#(#codes),*];
            const GENERATED_ZONE_TERRITORIES: &[Option<(usize, bool)>] = &[#(#territory_slots),*];
            fn generated_zone_regions(locale: &str) -> Option<ZoneRegions> {
                match locale { #(#region_arms)* _ => None }
            }
            fn generated_time_zone_id(name: &str) -> Option<(&'static str, usize)> {
                match name { #(#ids)* _ => None }
            }
            fn generated_time_zone_cities(locale: &str) -> Option<(&'static [u8], &'static str)> {
                match locale { #(#city_arms)* _ => None }
            }
            fn generated_time_zone_formatting(locale: &str) -> Option<TimeZoneFormatData> {
                match locale { #(#zones)* _ => None }
            }
        },
        coverage,
    ))
}

fn pack_names(row: Vec<String>) -> Result<(Literal, String), String> {
    let mut names = String::new();
    let mut offsets = vec![0, 0];
    for name in row {
        names.push_str(&name);
        let end = u16::try_from(names.len()).map_err(|_| "zone table exceeds u16 offsets")?;
        offsets.extend_from_slice(&end.to_be_bytes());
    }
    let offsets = Literal::byte_string(&offsets);
    Ok((offsets, names))
}

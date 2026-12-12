//! Compile UTC membership intervals and locale-specific names for LDML z and v.

use super::{pack_names, read_json, CldrSource, ZoneIndex};
use proc_macro2::TokenStream;
use quote::quote;
use serde_json::Value;
use std::collections::BTreeMap;

#[derive(Default, PartialEq, Eq, PartialOrd, Ord)]
struct Names {
    values: Vec<String>,
    overrides: Vec<(usize, usize)>,
}

impl Names {
    fn append(&mut self, data: &Value) -> Result<(), String> {
        for width in ["short", "long"] {
            for kind in ["standard", "daylight", "generic"] {
                let name = match data[width].get(kind) {
                    None => "",
                    Some(value) => value
                        .as_str()
                        .filter(|s| !s.is_empty())
                        .ok_or_else(|| format!("invalid {width} {kind} name"))?,
                };
                self.values.push(name.to_owned());
            }
        }
        Ok(())
    }
}

pub(super) struct Metazones {
    keys: Vec<String>,
    periods: Vec<TokenStream>,
    regional: Vec<TokenStream>,
    pub period_count: usize,
    tables: BTreeMap<Names, Vec<String>>,
}

impl Metazones {
    pub fn new(source: &CldrSource, index: &ZoneIndex) -> Result<Self, String> {
        let json = read_json(&source.supplemental_path("metaZones"))?;
        let data = &json["supplemental"]["metaZones"];
        let mut references = BTreeMap::new();
        let mut regional = BTreeMap::new();
        for entry in data["metazones"]
            .as_array()
            .ok_or("missing metazone mappings")?
        {
            let map = &entry["mapZone"];
            let territory = map["_territory"].as_str().ok_or("missing territory")?;
            let id = map["_other"].as_str().ok_or("missing metazone ID")?;
            let zone = map["_type"].as_str().ok_or("missing reference zone")?;
            let duplicate = if territory == "001" {
                references.insert(id, zone)
            } else {
                if territory.len() != 2 || !territory.bytes().all(|b| b.is_ascii_uppercase()) {
                    return Err(format!("invalid metazone territory {territory}"));
                }
                regional.insert((id, territory), zone)
            };
            if !index.aliases.contains_key(zone) || duplicate.is_some() {
                return Err(format!("invalid reference zone {zone} for {id}"));
            }
        }
        let mut slots = BTreeMap::new();
        let mut result = Self {
            keys: Vec::new(),
            periods: Vec::new(),
            regional: Vec::new(),
            period_count: 0,
            tables: BTreeMap::new(),
        };
        let mut zones = BTreeMap::new();
        collect_zones("", &data["metazoneInfo"]["timezone"], &mut zones)?;
        for (name, records) in zones {
            let (id, _) = index
                .aliases
                .get(&name)
                .ok_or_else(|| format!("unknown zone {name}"))?;
            let mut periods = Vec::new();
            let mut previous_end = i64::MIN;
            for record in records {
                let item = &record["usesMetazone"];
                let key = item["_mzone"].as_str().ok_or("missing metazone name")?;
                let reference = references
                    .get(key)
                    .ok_or_else(|| format!("no reference zone for {key}"))?;
                let slot = *slots.entry(key).or_insert_with(|| {
                    let slot = result.keys.len();
                    result.keys.push(key.to_owned());
                    slot
                });
                let from = boundary(item.get("_from"), i64::MIN)?;
                let until = boundary(item.get("_to"), i64::MAX)?;
                if from < previous_end || from >= until {
                    return Err(format!("invalid metazone interval for {name}"));
                }
                previous_end = until;
                let offsets = match (item.get("_stdOffset"), item.get("_dstOffset")) {
                    (None, None) => quote! { None },
                    (Some(standard), Some(daylight)) => {
                        let standard = offset(standard)?;
                        let daylight = offset(daylight)?;
                        if standard == daylight {
                            return Err(format!("identical seasonal offsets for {name}"));
                        }
                        quote! { Some((#standard, #daylight)) }
                    }
                    _ => return Err(format!("incomplete seasonal offsets for {name}")),
                };
                periods.push(quote! { MetazonePeriod {
                    from: #from, until: #until, slot: #slot, reference_zone: #reference,
                    seasonal_offsets: #offsets
                } });
            }
            result.period_count += periods.len();
            result.periods.push(quote! { #id => &[#(#periods),*], });
        }
        for ((key, region), zone) in regional {
            let slot = slots
                .get(key)
                .ok_or_else(|| format!("unknown metazone {key}"))?;
            result
                .regional
                .push(quote! { (#slot, #region) => Some(#zone), });
        }
        Ok(result)
    }

    pub fn add_locale(
        &mut self,
        locale: &str,
        data: &Value,
        index: &ZoneIndex,
    ) -> Result<(), String> {
        let mut row = Names::default();
        for key in &self.keys {
            row.append(&data["metazone"][key])?;
        }
        // Only a few locations supply their own names. Keep these sparse.
        for (city, name) in index.locations.iter().enumerate().skip(1) {
            let zone = name
                .split('/')
                .fold(&data["zone"], |zone, part| &zone[part]);
            if zone.get("short").is_some() || zone.get("long").is_some() {
                row.overrides.push((city, row.values.len()));
                row.append(zone)?;
            }
        }
        self.tables.entry(row).or_default().push(locale.to_owned());
        Ok(())
    }

    pub fn table_count(&self) -> usize {
        self.tables.len()
    }

    pub fn render(self) -> Result<TokenStream, String> {
        let periods = self.periods;
        let regional = self.regional;
        let mut tables = Vec::new();
        for (row, locales) in self.tables {
            let (offsets, names) = pack_names(row.values)?;
            let overrides = row
                .overrides
                .iter()
                .map(|(city, start)| quote! { (#city, #start) });
            tables.push(quote! { #(#locales)|* => Some(ZoneNameTable {
                names: #names, offsets: #offsets, overrides: &[#(#overrides),*],
            }), });
        }
        Ok(quote! {
            fn generated_reference_zone(slot: usize, region: &str) -> Option<&'static str> {
                match (slot, region) { #(#regional)* _ => None }
            }
            fn generated_metazones(id: &str) -> &'static [MetazonePeriod] {
                match id { #(#periods)* _ => &[] }
            }
            fn generated_zone_names(locale: &str) -> Option<ZoneNameTable> {
                match locale { #(#tables)* _ => None }
            }
        })
    }
}

fn collect_zones<'a>(
    prefix: &str,
    node: &'a Value,
    zones: &mut BTreeMap<String, &'a [Value]>,
) -> Result<(), String> {
    for (name, child) in node.as_object().ok_or("invalid metazone hierarchy")? {
        let key = format!("{prefix}{name}");
        if let Some(periods) = child.as_array() {
            zones.insert(key, periods);
        } else {
            collect_zones(&format!("{key}/"), child, zones)?;
        }
    }
    Ok(())
}

fn boundary(value: Option<&Value>, default: i64) -> Result<i64, String> {
    let Some(value) = value else {
        return Ok(default);
    };
    let invalid = || format!("invalid metazone UTC boundary {value}");
    let text = value.as_str().ok_or_else(invalid)?;
    let fields = text.split(['-', ' ', ':']).collect::<Vec<_>>();
    let [year, month, day, hour, minute] = fields.as_slice() else {
        return Err(invalid());
    };
    let number = |part: &str| part.parse::<u8>().map_err(|_| invalid());
    tz::UtcDateTime::new(
        year.parse().map_err(|_| invalid())?,
        number(month)?,
        number(day)?,
        number(hour)?,
        number(minute)?,
        0,
        0,
    )
    .map(|date| date.unix_time())
    .map_err(|_| invalid())
}

fn offset(value: &Value) -> Result<i32, String> {
    value
        .as_str()
        .filter(|s| s.len() == 3 && s.starts_with(['+', '-']))
        .and_then(|s| s.parse::<i32>().ok())
        .filter(|hours| hours.abs() < 24)
        .map(|hours| hours * 3600)
        .ok_or_else(|| format!("invalid metazone offset {value}"))
}

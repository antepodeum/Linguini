//! Map geographic zones to the territory or city used in a generic location label.

use super::{read_json, CldrSource, ZoneIndex};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

pub(super) struct Regions {
    pub territories: Vec<String>,
    pub by_city: Vec<Option<usize>>,
}

impl Regions {
    pub fn new(source: &CldrSource, index: &ZoneIndex) -> Result<Self, String> {
        let primary = read_json(&source.supplemental_path("primaryZones"))?;
        let primary = primary["supplemental"]["primaryZones"]
            .as_object()
            .ok_or("missing primary zones")?;
        let zones = read_json(&source.supplemental_path("windowsZones"))?;
        let mappings = zones["supplemental"]["windowsZones"]["mapTimezones"]
            .as_array()
            .ok_or("missing territory mappings")?;
        // Each territory's mappings enumerate its IANA zones. Count canonical
        // CLDR identities so duplicate aliases cannot make a territory multi-zone.
        let city = |name: &str| {
            index
                .aliases
                .get(name)
                .map(|&(_, slot)| slot)
                .ok_or_else(|| format!("unrecognized zone {name}"))
        };
        let mut members = BTreeMap::<_, BTreeSet<_>>::new();
        for mapping in mappings {
            let record = &mapping["mapZone"];
            let territory = record["_territory"]
                .as_str()
                .ok_or("missing zone territory")?;
            if matches!(territory, "001" | "ZZ") {
                continue;
            }
            let names = record["_type"].as_str().ok_or("missing zone list")?;
            for name in names.split_whitespace() {
                members.entry(territory).or_default().insert(city(name)?);
            }
        }
        let mut by_city = vec![None; index.locations.len()];
        let mut territories = Vec::new();
        for (region, cities) in members {
            let selected = if let Some(name) = primary.get(region) {
                city(name.as_str().ok_or("invalid primary zone")?)?
            } else if cities.len() == 1 {
                *cities.first().unwrap()
            } else {
                continue;
            };
            if selected == 0
                || !cities.contains(&selected)
                || by_city[selected].replace(territories.len()).is_some()
            {
                return Err(format!("invalid primary zone for {region}"));
            }
            territories.push(region.to_owned());
        }
        Ok(Self {
            territories,
            by_city,
        })
    }

    pub fn names(&self, source: &CldrSource, locale: &str) -> Result<Vec<String>, String> {
        let data = source.territory_names(locale).map(read_json).transpose()?;
        let names = match &data {
            Some(data) => Some(
                data["main"][locale]["localeDisplayNames"]["territories"]
                    .as_object()
                    .ok_or_else(|| format!("{locale}: invalid territory names"))?,
            ),
            None => None,
        };
        Ok(self
            .territories
            .iter()
            .map(|region| {
                names
                    .and_then(|table| {
                        table
                            .get(&format!("{region}-alt-short"))
                            .or_else(|| table.get(region))
                    })
                    .and_then(Value::as_str)
                    .unwrap_or(region)
                    .to_owned()
            })
            .collect())
    }
}

//! Map geographic zones to the territory or city used in a generic location label.

use super::{read_json, CldrSource, ZoneIndex};
use std::collections::{BTreeMap, BTreeSet};

pub(super) struct Regions {
    pub territories: Vec<String>,
    // All geographic zones need a territory for partial location names.
    // Only primary and single-zone territories use it for the VVVV label.
    pub by_city: Vec<Option<(usize, bool)>>,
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
                Some(city(name.as_str().ok_or("invalid primary zone")?)?)
            } else if cities.len() == 1 {
                cities.first().copied()
            } else {
                None
            };
            if selected.is_some_and(|id| !cities.contains(&id)) {
                return Err(format!("invalid primary zone for {region}"));
            }
            for id in cities {
                let slot = (territories.len(), selected == Some(id));
                if id == 0 || by_city[id].replace(slot).is_some() {
                    return Err(format!("invalid zone territory for {region}"));
                }
            }
            territories.push(region.to_owned());
        }
        Ok(Self {
            territories,
            by_city,
        })
    }

    pub fn names(&self, source: &CldrSource, locale: &str) -> Result<RegionNames, String> {
        let data = source.territory_names(locale).map(read_json).transpose()?;
        let names = match &data {
            Some(data) => Some(
                data["main"][locale]["localeDisplayNames"]["territories"]
                    .as_object()
                    .ok_or_else(|| format!("{locale}: invalid territory names"))?,
            ),
            None => None,
        };
        let mut row = RegionNames::default();
        for region in &self.territories {
            let lookup = |key: &str| names?.get(key)?.as_str();
            let name = lookup(region).unwrap_or(region);
            if let Some(short) = lookup(&format!("{region}-alt-short")).filter(|&s| s != name) {
                row.short.push((row.names.len(), short.to_owned()));
            }
            row.names.push(name.to_owned());
        }
        Ok(row)
    }
}

#[derive(Default, Eq, PartialEq, Ord, PartialOrd)]
pub(super) struct RegionNames {
    pub names: Vec<String>,
    pub short: Vec<(usize, String)>,
}

/// Split both arguments once so localized names can never be interpreted as patterns.
#[derive(Eq, PartialEq, Ord, PartialOrd)]
pub(super) struct FallbackFormat {
    pub place_first: bool,
    pub literals: [String; 3],
}

impl FallbackFormat {
    pub fn parse(pattern: &str) -> Option<Self> {
        let (prefix, rest) = pattern.split_once('{')?;
        let (first, rest) = rest.split_once('}')?;
        let (between, rest) = rest.split_once('{')?;
        let (second, suffix) = rest.split_once('}')?;
        let place_first = match (first, second) {
            ("0", "1") => true,
            ("1", "0") => false,
            _ => return None,
        };
        let literals = [prefix, between, suffix];
        if literals.iter().any(|part| part.contains(['{', '}'])) {
            return None;
        }
        Some(Self {
            place_first,
            literals: literals.map(str::to_owned),
        })
    }
}

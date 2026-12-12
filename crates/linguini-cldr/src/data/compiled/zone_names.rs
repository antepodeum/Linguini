//! Locale-resolved CLDR names and their UTC periods of applicability.

use super::{
    generated_metazones, generated_reference_zone, generated_time_zone_cities,
    generated_time_zone_id, generated_zone_names, generated_zone_regions, resolve_locale_tag,
    GENERATED_ZONE_COUNTRIES, GENERATED_ZONE_TERRITORIES,
};
use crate::LocaleFallbackComponent;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ZoneNameWidth {
    Short,
    Long,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ZoneNameKind {
    Standard,
    Daylight,
    Generic,
}

/// A half-open interval of Unix seconds. Unbounded ends use i64::MIN and i64::MAX.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MetazonePeriod {
    pub from: i64,
    pub until: i64,
    pub reference_zone: &'static str,
    pub(super) slot: usize,
    pub(super) seasonal_offsets: Option<(i32, i32)>,
}

impl MetazonePeriod {
    /// Some zones use negative daylight saving in TZif. CLDR can override its seasonal labels.
    pub fn is_daylight(self, offset: i32, daylight: bool) -> bool {
        match self.seasonal_offsets {
            Some((standard, _)) if offset == standard => false,
            Some((_, summer)) if offset == summer => true,
            _ => daylight,
        }
    }
}

#[derive(Clone, Copy)]
pub(super) struct ZoneNameTable {
    pub names: &'static str,
    pub offsets: &'static [u8],
    pub overrides: &'static [(usize, usize)],
}

#[derive(Clone, Copy)]
pub struct TimeZoneNames {
    table: ZoneNameTable,
    periods: &'static [MetazonePeriod],
    location: Option<usize>,
    id: &'static str,
    target: Option<[u8; 2]>,
    city: &'static str,
    country: Option<(&'static str, &'static str)>,
    fallback: [&'static str; 3],
    place_first: bool,
}

impl TimeZoneNames {
    /// The reference zone for this locale, unless the requested zone is itself the reference.
    pub fn comparison_zone(&self, period: MetazonePeriod) -> Option<&'static str> {
        let zone = self
            .target
            .as_ref()
            .and_then(|code| generated_reference_zone(period.slot, std::str::from_utf8(code).ok()?))
            .unwrap_or(period.reference_zone);
        (generated_time_zone_id(zone)?.0 != self.id).then_some(zone)
    }

    /// Qualify a metazone name when local clocks disagree at the same wall time.
    pub fn partial_location(&self, period: MetazonePeriod, name: &str) -> String {
        let place = self
            .country
            .and_then(|(code, country)| {
                let zone =
                    generated_reference_zone(period.slot, code).unwrap_or(period.reference_zone);
                (generated_time_zone_id(zone)?.0 == self.id).then_some(country)
            })
            .unwrap_or(self.city);
        let [before, middle, after] = self.fallback;
        let (first, last) = if self.place_first {
            (place, name)
        } else {
            (name, place)
        };
        [before, first, middle, last, after].concat()
    }

    pub fn periods(&self) -> &'static [MetazonePeriod] {
        self.periods
    }

    pub fn period_at(&self, seconds: i64) -> Option<MetazonePeriod> {
        let index = self
            .periods
            .partition_point(|period| period.until <= seconds);
        self.periods
            .get(index)
            .copied()
            .filter(|period| period.from <= seconds)
    }

    /// Look up the zone-specific name before its metazone fallback.
    pub fn name(
        &self,
        period: Option<MetazonePeriod>,
        width: ZoneNameWidth,
        kind: ZoneNameKind,
    ) -> Option<&'static str> {
        let base = match width {
            ZoneNameWidth::Short => 0,
            ZoneNameWidth::Long => 3,
        };
        let column = base
            + match kind {
                ZoneNameKind::Standard => 0,
                ZoneNameKind::Daylight => 1,
                ZoneNameKind::Generic => 2,
            };
        let lookup = |start| {
            let name =
                super::super::indexed_name(self.table.names, self.table.offsets, start + column);
            (!name.is_empty()).then_some(name)
        };
        self.location
            .and_then(lookup)
            .or_else(|| lookup(period?.slot * 6))
    }
}

/// Resolve the requested zone and locale once before compiling its labels.
pub fn compiled_time_zone_names(locale: &str, name: &str) -> Option<TimeZoneNames> {
    let (id, city) = generated_time_zone_id(name)?;
    let (table, regions, city_name) =
        resolve_locale_tag(locale, LocaleFallbackComponent::Main, |tag| {
            let (offsets, cities) = generated_time_zone_cities(tag)?;
            Some((
                generated_zone_names(tag)?,
                generated_zone_regions(tag)?,
                super::super::indexed_name(cities, offsets, city),
            ))
        })?;
    // Reference territories include regions without a distinct IANA location (e.g. XK).
    let target =
        crate::locale::zone_region(locale).and_then(|code| code.as_bytes().try_into().ok());
    let country = GENERATED_ZONE_TERRITORIES[city].map(|(slot, _)| {
        (
            GENERATED_ZONE_COUNTRIES[slot],
            super::super::indexed_name(regions.names, regions.offsets, slot),
        )
    });
    let location = table
        .overrides
        .iter()
        .find(|(slot, _)| *slot == city)
        .map(|(_, start)| *start);
    Some(TimeZoneNames {
        table,
        periods: generated_metazones(id),
        location,
        id,
        target,
        city: city_name,
        country,
        fallback: regions.fallback,
        place_first: regions.place_first,
    })
}

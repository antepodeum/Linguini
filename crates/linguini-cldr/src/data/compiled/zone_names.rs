//! Locale-resolved CLDR names and their UTC periods of applicability.

use super::{
    generated_metazones, generated_time_zone_id, generated_zone_names, resolve_locale_tag,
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
}

impl TimeZoneNames {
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
    let table = resolve_locale_tag(locale, LocaleFallbackComponent::Main, generated_zone_names)?;
    let location = table
        .overrides
        .iter()
        .find(|(slot, _)| *slot == city)
        .map(|(_, start)| *start);
    Some(TimeZoneNames {
        table,
        periods: generated_metazones(id),
        location,
    })
}

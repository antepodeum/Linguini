//! Compile differences between a local clock and its regional CLDR reference.
//! The reference transition takes effect at the new wall time. This selects the
//! later occurrence of a repeated hour and the prior offset during a skipped hour.

use super::{DateZone, ResolvedZone};
use crate::{RecurringOffset, ZoneOffsetPlan};
use linguini_cldr::{MetazonePeriod, TimeZoneNames, ZoneNameKind, ZoneNameWidth};
use std::collections::{BTreeMap, BTreeSet};

type WallClock = BTreeMap<i64, (i32, bool)>;
pub(super) const SAMPLE_YEARS: i32 = 14;

#[derive(Default)]
pub(super) struct Comparisons {
    clocks: BTreeMap<&'static str, WallClock>,
    pub first_year: Option<i32>,
}

fn year(seconds: i64) -> Option<i32> {
    Some(tz::UtcDateTime::from_timespec(seconds, 0).ok()?.year())
}

pub(super) fn extend_seasons(
    changes: &mut BTreeSet<i64>,
    rule: RecurringOffset,
    last_year: i32,
) -> Option<()> {
    let first = rule.first_second.unwrap_or(0);
    for y in year(first)?..=last_year {
        changes.extend(
            [rule.start.at(y), rule.end.at(y)]
                .into_iter()
                .filter(|&t| t >= first),
        );
    }
    Some(())
}

impl Comparisons {
    pub fn compile(
        zone: &ResolvedZone,
        locale: &str,
        names: TimeZoneNames,
        width: ZoneNameWidth,
        cuts: &mut BTreeSet<i64>,
        transitions: &mut BTreeSet<i64>,
    ) -> Option<Self> {
        let references = names
            .periods()
            .iter()
            .filter_map(|&period| {
                names.name(Some(period), width, ZoneNameKind::Generic)?;
                names.comparison_zone(period)
            })
            .collect::<BTreeSet<_>>();
        if references.is_empty() {
            return Some(Self::default());
        }
        let mut last = *cuts.last()?;
        let mut sources = Vec::new();
        for reference in references {
            let db = tzdb_data::find_tz(reference.as_bytes())?;
            if let Some(change) = db.transitions().last() {
                last = last.max(change.unix_leap_time());
            }
            sources.push((reference, db));
        }
        // Past this point both clocks follow fixed offsets or annual rules.
        // Fourteen years cover every March 1 weekday, including non-leap centuries.
        let first_year = year(last)? + 2;
        let last_year = first_year + SAMPLE_YEARS - 1;
        if let Some(rule) = zone.offsets.as_ref().and_then(|offsets| offsets.recurring) {
            extend_seasons(transitions, rule, last_year)?;
            cuts.extend(transitions.iter().copied());
        }
        let offsets = match &zone.offsets {
            Some(plan) => plan.offsets().collect::<BTreeSet<_>>(),
            None => BTreeSet::from([i32::from(zone.utc_offset.minutes()) * 60]),
        };
        let mut clocks = BTreeMap::new();
        for (reference, db) in sources {
            let metadata = linguini_cldr::compiled_time_zone_names(locale, reference)?;
            let mut changes = db
                .transitions()
                .iter()
                .map(|t| t.unix_leap_time())
                .collect::<BTreeSet<_>>();
            changes.extend(
                metadata
                    .periods()
                    .iter()
                    .flat_map(|period| [period.from, period.until])
                    .filter(|&time| time != i64::MIN && time != i64::MAX),
            );
            if let DateZone::Named(id) = DateZone::parse(reference)? {
                if let Some(rule) = ZoneOffsetPlan::for_zone(id)?.recurring {
                    extend_seasons(&mut changes, rule, last_year)?;
                }
            }
            let initial = db.local_time_types().first()?;
            let mut clock = BTreeMap::from([(i64::MIN, (initial.ut_offset(), initial.is_dst()))]);
            for change in changes {
                let time = db.find_local_time_type(change).ok()?;
                let wall = change + i64::from(time.ut_offset());
                let daylight = metadata.period_at(change).map_or(time.is_dst(), |period| {
                    period.is_daylight(time.ut_offset(), time.is_dst())
                });
                clock.insert(wall, (time.ut_offset(), daylight));
                for &offset in &offsets {
                    let instant = wall - i64::from(offset);
                    if instant >= 0 {
                        cuts.insert(instant);
                    }
                }
            }
            clocks.insert(reference, clock);
        }
        Some(Self {
            clocks,
            first_year: Some(first_year),
        })
    }

    pub fn differs(
        &self,
        names: TimeZoneNames,
        period: MetazonePeriod,
        instant: i64,
        offset: i32,
        daylight: bool,
    ) -> bool {
        let Some(reference) = names.comparison_zone(period) else {
            return false;
        };
        let wall = instant + i64::from(offset);
        let (_, &other) = self.clocks[reference].range(..=wall).next_back().unwrap();
        other != (offset, daylight)
    }
}

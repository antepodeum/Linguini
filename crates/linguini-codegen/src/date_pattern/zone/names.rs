//! Resolve names at the union of CLDR membership and TZif clock/season boundaries.

mod comparison;
mod schedule;
pub use schedule::{ZoneNameCycle, ZoneNameSchedule};

use super::{DatePatternError, DatePatternPart, DateZone, ResolvedZone};
use linguini_cldr::{compiled_time_zone_names, ZoneNameKind, ZoneNameWidth};
use std::collections::{BTreeMap, BTreeSet};

/// A half-open UTC period with the labels reachable at each effective offset.
/// A single label is independent of the offset throughout this period.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ZoneNameInterval {
    from: i64,
    labels: Vec<(i32, String)>,
}

impl ZoneNameInterval {
    /// First UTC second covered by this interval.
    pub fn from(&self) -> i64 {
        self.from
    }

    /// Compiled literals sorted by UTC offset. A single entry covers every offset.
    pub fn labels(&self) -> &[(i32, String)] {
        &self.labels
    }

    pub fn label(&self, seconds: i32) -> Option<&str> {
        if let [(_, value)] = self.labels.as_slice() {
            return Some(value);
        }
        let index = self
            .labels
            .binary_search_by_key(&seconds, |(offset, _)| *offset)
            .ok()?;
        Some(&self.labels[index].1)
    }
}

const HALF_YEAR: i64 = 184 * 86_400;
const FIRST_INSTANT: i64 = -8_640_000_000_000;

impl ResolvedZone {
    pub(crate) fn display_name(
        &self,
        locale: &str,
        symbol: char,
        width: usize,
    ) -> Result<Option<DatePatternPart>, DatePatternError> {
        let DateZone::Named(id) = self.zone else {
            return Ok(None);
        };
        let style = match (symbol, width) {
            ('z', 1..=3) | ('v', 1) => ZoneNameWidth::Short,
            ('z' | 'v', 4) => ZoneNameWidth::Long,
            _ => return Ok(None),
        };
        let Some(names) = compiled_time_zone_names(locale, id.name()) else {
            return Ok(None);
        };
        if names.periods().is_empty() {
            return Ok(None);
        }
        let invalid = || DatePatternError::UnsupportedTimeZone { name: id.name() };
        let db = tzdb_data::find_tz(id.name().as_bytes()).ok_or_else(invalid)?;
        let generic = symbol == 'v';
        let location = generic.then(|| self.location_label(locale, 4)).flatten();
        let recurring = self.offsets.as_ref().and_then(|zone| zone.recurring);
        let (mut cuts, mut transitions) =
            observation_times(db, names, recurring, generic).ok_or_else(invalid)?;
        let comparisons = if generic {
            comparison::Comparisons::compile(
                self,
                locale,
                names,
                style,
                &mut cuts,
                &mut transitions,
            )
            .ok_or_else(invalid)?
        } else {
            comparison::Comparisons::default()
        };
        let mut qualified = false;
        let mut timeline = Timeline::default();
        let mut fallback = BTreeMap::<i32, String>::new();
        for from in cuts {
            let time = db.find_local_time_type(from).map_err(|_| invalid())?;
            let offset = time.ut_offset();
            // The unqualified ICU metazone range starts at the Unix epoch.
            // Earlier dates can still use explicit names for this particular location.
            let period = (from >= 0).then(|| names.period_at(from)).flatten();
            let daylight = period.map_or(time.is_dst(), |period| {
                period.is_daylight(offset, time.is_dst())
            });
            let partial;
            let label = if generic {
                let seasonal = recurring
                    .is_some_and(|rule| rule.first_second.is_none_or(|start| from >= start))
                    || transitions
                        .range((from - HALF_YEAR + 1)..=from + HALF_YEAR)
                        .next()
                        .is_some();
                let standard = (!daylight && !seasonal)
                    .then(|| names.name(period, style, ZoneNameKind::Standard))
                    .flatten();
                let general = names.name(period, style, ZoneNameKind::Generic);
                if let Some(standard) = standard.filter(|name| Some(*name) != general) {
                    Some(standard)
                } else if let (Some(period), Some(name)) = (period, general) {
                    if comparisons.differs(names, period, from, offset, daylight) {
                        qualified = true;
                        partial = names.partial_location(period, name);
                        Some(partial.as_str())
                    } else {
                        Some(name)
                    }
                } else {
                    general.or(location.as_deref())
                }
            } else {
                let kind = if daylight {
                    ZoneNameKind::Daylight
                } else {
                    ZoneNameKind::Standard
                };
                names.name(period, style, kind)
            };
            let label: &str = match label {
                Some(label) => label,
                None => match fallback.entry(offset) {
                    std::collections::btree_map::Entry::Occupied(value) => value.into_mut(),
                    std::collections::btree_map::Entry::Vacant(slot) => slot.insert(
                        super::literal(locale, symbol, width, offset, false)?
                            .ok_or_else(invalid)?,
                    ),
                },
            };
            timeline.record(from, offset, label);
        }
        if qualified {
            let year = comparisons.first_year.ok_or_else(invalid)?;
            let schedule = ZoneNameSchedule::compile(timeline.runs, year).ok_or_else(invalid)?;
            return Ok(Some(DatePatternPart::ZoneSchedule(schedule)));
        }
        Ok(Some(timeline.finish(recurring.is_some())))
    }
}

fn observation_times(
    db: &tz::TimeZoneRef<'_>,
    names: linguini_cldr::TimeZoneNames,
    recurring: Option<crate::RecurringOffset>,
    generic: bool,
) -> Option<(BTreeSet<i64>, BTreeSet<i64>)> {
    // TZif can change the daylight flag without changing the numeric offset.
    let mut cuts = BTreeSet::from([FIRST_INSTANT, 0]);
    for period in names.periods() {
        if period.from != i64::MIN {
            cuts.insert(period.from);
        }
        if period.until != i64::MAX {
            cuts.insert(period.until);
        }
    }
    let mut transitions = BTreeSet::new();
    let mut previous = db.local_time_types()[0];
    for change in db.transitions() {
        let time = db.local_time_types()[change.local_time_type_index()];
        if (previous.ut_offset(), previous.is_dst()) != (time.ut_offset(), time.is_dst()) {
            transitions.insert(change.unix_leap_time());
        }
        previous = time;
    }
    if let Some(rule) = recurring {
        // Cover both seasons in the final period. Recurrence selects them thereafter.
        let first = rule.first_second.unwrap_or(0);
        let last = *cuts.last().unwrap();
        let year = |seconds| {
            tz::UtcDateTime::from_timespec(seconds, 0)
                .map(|date| date.year())
                .ok()
        };
        comparison::extend_seasons(&mut transitions, rule, year(last.max(first))? + 1)?;
    }
    cuts.extend(transitions.iter().copied());
    if generic {
        for &time in &transitions {
            // In the recurring tail every year has both seasonal transitions.
            if recurring.is_none_or(|rule| {
                rule.first_second
                    .is_some_and(|first| time <= first + HALF_YEAR)
            }) {
                cuts.extend([time - HALF_YEAR, time + HALF_YEAR]);
            }
        }
    }
    Some((cuts, transitions))
}

#[derive(Default)]
struct Timeline {
    intervals: Vec<ZoneNameInterval>,
    runs: Vec<ZoneNameInterval>,
    current: BTreeMap<i32, String>,
    start: i64,
}

impl Timeline {
    fn record(&mut self, from: i64, offset: i32, label: &str) {
        if self.runs.last().is_none_or(|run| run.labels[0].1 != label) {
            self.runs.push(ZoneNameInterval {
                from,
                labels: vec![(offset, label.to_owned())],
            });
        }
        // Merge consecutive seasons until the same offset would mean two different names.
        if self
            .current
            .get(&offset)
            .is_some_and(|known| known != label)
        {
            self.close();
        }
        if self.current.is_empty() {
            self.start = from;
        }
        self.current
            .entry(offset)
            .or_insert_with(|| label.to_owned());
    }

    fn close(&mut self) {
        let mut labels: Vec<_> = std::mem::take(&mut self.current).into_iter().collect();
        if labels.iter().all(|(_, label)| *label == labels[0].1) {
            labels.truncate(1);
        }
        self.intervals.push(ZoneNameInterval {
            from: self.start,
            labels,
        });
    }

    fn finish(mut self, recurring: bool) -> DatePatternPart {
        self.close();
        // A handful of historical name changes can be cheaper than computing any offset.
        let constant_tail = !recurring || self.intervals.last().unwrap().labels.len() == 1;
        if constant_tail && self.runs.len() <= self.intervals.len() + 1 {
            self.intervals = self.runs;
        }
        if self.intervals.len() == 1 {
            let mut labels = self.intervals.pop().unwrap().labels;
            if labels.len() == 1 {
                DatePatternPart::Literal(labels.pop().unwrap().1)
            } else {
                DatePatternPart::OffsetLiteral(labels)
            }
        } else {
            DatePatternPart::ZoneName(self.intervals)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use linguini_core::formatting::IanaZone;

    #[test]
    fn generic_zone_schedules_cover_pinned_zones_and_a_full_calendar_cycle() {
        let mut schedules = 0;
        for &name in IanaZone::names() {
            let Some(DateZone::Named(id)) = DateZone::parse(name) else {
                continue;
            };
            let zone = ResolvedZone::new(DateZone::Named(id)).unwrap();
            for width in [1, 4] {
                let part = zone
                    .display_name("en", 'v', width)
                    .unwrap_or_else(|error| panic!("{name} width {width}: {error}"));
                let Some(DatePatternPart::ZoneSchedule(schedule)) = part else {
                    continue;
                };
                schedules += 1;
                assert!(
                    schedule
                        .history
                        .windows(2)
                        .all(|pair| { pair[0].0 < pair[1].0 && pair[0].1 != pair[1].1 }),
                    "{name}"
                );
                assert!(schedule.labels.iter().all(|s| !s.is_empty()));
                if width != 4
                    || !matches!(
                        name,
                        "Europe/Berlin" | "America/Detroit" | "Australia/Hobart"
                    )
                {
                    continue;
                }
                // In these pairs the reference has the same annual cutovers. Only
                // the first occurrence of the repeated hour takes a qualifier.
                let rule = zone.offsets.as_ref().unwrap().recurring.unwrap();
                let names = compiled_time_zone_names("en", name).unwrap();
                let period = names.period_at(rule.end.at(2200)).unwrap();
                let ordinary = names
                    .name(Some(period), ZoneNameWidth::Long, ZoneNameKind::Generic)
                    .unwrap();
                let qualified = names.partial_location(period, ordinary);
                for year in 2200..2600 {
                    let end = rule.end.at(year);
                    let start = end - i64::from(rule.daylight_seconds - rule.standard_seconds);
                    for (at, label) in [
                        (start - 1, ordinary),
                        (start, &qualified),
                        (end - 1, &qualified),
                        (end, ordinary),
                        (rule.start.at(year), ordinary),
                    ] {
                        assert_eq!(schedule.label(at, year), label, "{name} {year} {at}");
                    }
                }
            }
        }
        assert!(schedules > 0);
    }

    #[test]
    fn specific_names_match_the_selected_season_at_zone_and_metazone_boundaries() {
        for &name in IanaZone::names() {
            let Some(DateZone::Named(id)) = DateZone::parse(name) else {
                continue;
            };
            let zone = ResolvedZone::new(DateZone::Named(id)).unwrap();
            let Some(part) = zone.display_name("en", 'z', 4).unwrap() else {
                continue;
            };
            let names = compiled_time_zone_names("en", name).unwrap();
            let db = tzdb_data::find_tz(name.as_bytes()).unwrap();
            let mut offsets = BTreeMap::new();
            let mut check = |seconds| {
                let time = db.find_local_time_type(seconds).unwrap();
                let offset = time.ut_offset();
                let period = (seconds >= 0).then(|| names.period_at(seconds)).flatten();
                let daylight = period.map_or(time.is_dst(), |period| {
                    period.is_daylight(offset, time.is_dst())
                });
                let kind = if daylight {
                    ZoneNameKind::Daylight
                } else {
                    ZoneNameKind::Standard
                };
                let expected: &str = match names.name(period, ZoneNameWidth::Long, kind) {
                    Some(label) => label,
                    None => offsets.entry(offset).or_insert_with(|| {
                        super::super::literal("en", 'z', 4, offset, false)
                            .unwrap()
                            .unwrap()
                    }),
                };
                let actual = match &part {
                    DatePatternPart::Literal(text) => text.as_str(),
                    DatePatternPart::OffsetLiteral(labels) => {
                        &labels.iter().find(|(key, _)| *key == offset).unwrap().1
                    }
                    DatePatternPart::ZoneName(intervals) => {
                        let end = intervals.partition_point(|interval| interval.from <= seconds);
                        intervals[end - 1].label(offset).unwrap()
                    }
                    DatePatternPart::Field { .. } | DatePatternPart::ZoneSchedule(_) => {
                        unreachable!()
                    }
                };
                assert_eq!(actual, expected, "{name} at {seconds}");
            };
            for instant in [FIRST_INSTANT, -1, 0, -FIRST_INSTANT] {
                check(instant);
            }
            for boundary in db.transitions().iter().map(|t| t.unix_leap_time()).chain(
                names
                    .periods()
                    .iter()
                    .flat_map(|period| [period.from, period.until])
                    .filter(|&time| (FIRST_INSTANT..-FIRST_INSTANT).contains(&time)),
            ) {
                check(boundary - 1);
                check(boundary);
            }
            if let Some(rule) = zone.offsets.and_then(|plan| plan.recurring) {
                for boundary in [rule.start.at(2500), rule.end.at(2500)] {
                    check(boundary - 1);
                    check(boundary);
                }
            }
        }
    }
}

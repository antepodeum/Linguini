//! Reduce a pinned IANA zone to seconds of offset, keeping only changes that affect fields.

use linguini_core::formatting::IanaZone;
use linguini_core::UtcOffset;
use tz::timezone::{AlternateTime, RuleDay, TransitionRule};

/// March through December occupy the last 306 days of every Gregorian year.
/// Counting from March 1 incorporates this year's leap day in the division by four.
pub(crate) fn march_day(year: i32) -> i64 {
    let year = i64::from(year);
    year * 365 + year.div_euclid(4) - year.div_euclid(100) + year.div_euclid(400) - 719_468
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OffsetChange {
    pub unix_seconds: i64,
    pub offset_seconds: i32,
}

/// A transition within one Gregorian year, at an exact UTC second.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RecurringTransition {
    /// January 1 is day zero in a common year.
    pub anchor_day: u16,
    /// Sunday is zero. Count forward from an nth-week anchor and back from a month end.
    pub weekday: u8,
    pub last_week: bool,
    pub utc_seconds: i32,
}

impl RecurringTransition {
    fn new(day: &RuleDay, utc_seconds: i32) -> Option<Self> {
        // All pinned rules use a weekday in March–November. That puts even a
        // transition outside its nominal local day safely inside the UTC year.
        let RuleDay::MonthWeekDay(day) = day else {
            return None;
        };
        let month = day.month();
        if !(3..=11).contains(&month) || utc_seconds.abs() >= 7 * 86_400 {
            return None;
        }
        let last_week = day.week() == 5;
        let month_index = if last_week { month } else { month - 1 };
        let month_start = crate::gregorian_day_of_year(2001, month_index, 1);
        let anchor_day = if last_week {
            month_start - 2
        } else {
            month_start - 1 + 7 * u16::from(day.week() - 1)
        };
        Some(Self {
            anchor_day,
            weekday: day.week_day(),
            last_week,
            utc_seconds,
        })
    }

    /// The same anchor relative to March 1, independent of leap years.
    pub fn march_anchor(self) -> i32 {
        i32::from(self.anchor_day) - 59
    }

    pub fn at(self, year: i32) -> i64 {
        let anchor = march_day(year) + i64::from(self.march_anchor());
        let weekday = (anchor + 4).rem_euclid(7);
        let target = i64::from(self.weekday);
        let day = if self.last_week {
            anchor - (weekday - target).rem_euclid(7)
        } else {
            anchor + (target - weekday).rem_euclid(7)
        };
        day * 86_400 + i64::from(self.utc_seconds)
    }
}

/// Annual continuation selected by the bundled TZif rules.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RecurringOffset {
    pub first_second: Option<i64>,
    pub standard_seconds: i32,
    pub daylight_seconds: i32,
    pub start: RecurringTransition,
    pub end: RecurringTransition,
    pub daylight_wraps_year: bool,
}

impl RecurringOffset {
    fn new(rule: &AlternateTime, first_second: Option<i64>) -> Option<Self> {
        let standard_seconds = rule.std().ut_offset();
        let daylight_seconds = rule.dst().ut_offset();
        let start =
            RecurringTransition::new(rule.dst_start(), rule.dst_start_time() - standard_seconds)?;
        let end = RecurringTransition::new(rule.dst_end(), rule.dst_end_time() - daylight_seconds)?;
        Some(Self {
            first_second,
            standard_seconds,
            daylight_seconds,
            start,
            end,
            daylight_wraps_year: start.at(2001) > end.at(2001),
        })
    }

    pub fn offset_at(self, unix_seconds: i64, year: i32) -> i32 {
        let start = self.start.at(year);
        let end = self.end.at(year);
        let after_start = unix_seconds >= start;
        let before_end = unix_seconds < end;
        let daylight = if self.daylight_wraps_year {
            after_start || before_end
        } else {
            after_start && before_end
        };
        if daylight {
            self.daylight_seconds
        } else {
            self.standard_seconds
        }
    }
}

/// Numeric offset program shared by native rendering and ECMAScript emission.
/// All times use Unix seconds and all offsets use signed seconds east of UTC.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ZoneOffsetPlan {
    pub initial_seconds: i32,
    pub changes: Vec<OffsetChange>,
    pub recurring: Option<RecurringOffset>,
}

impl ZoneOffsetPlan {
    pub fn for_zone(id: IanaZone) -> Option<Self> {
        let zone = tzdb_data::find_tz(id.name().as_bytes())?;
        if !zone.leap_seconds().is_empty() {
            return None;
        }
        let initial_seconds = zone.local_time_types().first()?.ut_offset();
        let mut plan = Self {
            initial_seconds,
            changes: Vec::new(),
            recurring: None,
        };
        let transitions = zone.transitions();
        let (history, cutoff) = if let Some((last, history)) = transitions.split_last() {
            (history, Some(last.unix_leap_time()))
        } else {
            (transitions, None)
        };
        for transition in history {
            let offset = zone.local_time_types()[transition.local_time_type_index()].ut_offset();
            plan.add_change(transition.unix_leap_time(), offset);
        }
        match zone.extra_rule() {
            Some(TransitionRule::Fixed(rule)) => {
                if let Some(cutoff) = cutoff {
                    plan.add_change(cutoff, rule.ut_offset());
                } else {
                    plan.initial_seconds = rule.ut_offset();
                }
            }
            Some(TransitionRule::Alternate(rule)) => {
                plan.recurring = Some(RecurringOffset::new(rule, cutoff)?);
            }
            None if cutoff.is_some() => return None,
            None => {}
        }
        Some(plan)
    }

    fn add_change(&mut self, unix_seconds: i64, offset_seconds: i32) {
        let previous = self
            .changes
            .last()
            .map_or(self.initial_seconds, |change| change.offset_seconds);
        if previous != offset_seconds {
            self.changes.push(OffsetChange {
                unix_seconds,
                offset_seconds,
            });
        }
    }

    pub(crate) fn fixed_offset(&self) -> Option<UtcOffset> {
        if !self.changes.is_empty() || self.recurring.is_some() || self.initial_seconds % 60 != 0 {
            return None;
        }
        UtcOffset::from_minutes(i16::try_from(self.initial_seconds / 60).ok()?)
    }

    /// Full hours cannot affect a minute display, nor full minutes a second display.
    /// Transition instants have already been converted to UTC and stay unchanged.
    pub(crate) fn retain_clock_remainder(&mut self, period: i32) {
        self.initial_seconds = self.initial_seconds.rem_euclid(period);
        let mut previous = self.initial_seconds;
        self.changes.retain_mut(|change| {
            change.offset_seconds = change.offset_seconds.rem_euclid(period);
            let distinct = change.offset_seconds != previous;
            previous = change.offset_seconds;
            distinct
        });
        if let Some(mut rule) = self.recurring.take() {
            rule.standard_seconds = rule.standard_seconds.rem_euclid(period);
            rule.daylight_seconds = rule.daylight_seconds.rem_euclid(period);
            if rule.standard_seconds != rule.daylight_seconds {
                self.recurring = Some(rule);
            } else if let Some(first) = rule.first_second {
                self.add_change(first, rule.standard_seconds);
            } else {
                self.initial_seconds = rule.standard_seconds;
                self.changes.clear();
            }
        }
    }

    pub fn offsets(&self) -> impl Iterator<Item = i32> + '_ {
        std::iter::once(self.initial_seconds)
            .chain(self.changes.iter().map(|change| change.offset_seconds))
            .chain(
                self.recurring
                    .into_iter()
                    .flat_map(|rule| [rule.standard_seconds, rule.daylight_seconds]),
            )
    }

    pub fn offset_at(&self, unix_seconds: i64, year: i32) -> i32 {
        if let Some(rule) = self
            .recurring
            .filter(|rule| rule.first_second.is_none_or(|first| unix_seconds >= first))
        {
            return rule.offset_at(unix_seconds, year);
        }
        let index = self
            .changes
            .partition_point(|change| change.unix_seconds <= unix_seconds);
        if index == 0 {
            self.initial_seconds
        } else {
            self.changes[index - 1].offset_seconds
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use linguini_core::formatting::DateZone;

    #[test]
    fn compiled_offsets_match_the_pinned_database_at_every_historic_boundary() {
        for &name in IanaZone::names() {
            let Some(DateZone::Named(id)) = DateZone::parse(name) else {
                assert_eq!(name, "UTC");
                continue;
            };
            let source = tzdb_data::find_tz(name.as_bytes()).unwrap();
            let plan = ZoneOffsetPlan::for_zone(id).unwrap_or_else(|| panic!("{name}"));
            assert!(plan.offsets().all(|offset| offset.abs() < 86_400), "{name}");
            let clocks = [60, 3600].map(|period| {
                let mut clock = plan.clone();
                clock.retain_clock_remainder(period);
                let mut previous = clock.initial_seconds;
                for change in &clock.changes {
                    assert_ne!(previous, change.offset_seconds, "{name} mod {period}");
                    previous = change.offset_seconds;
                }
                if let Some(rule) = clock.recurring {
                    assert_ne!(
                        rule.standard_seconds, rule.daylight_seconds,
                        "{name} mod {period}"
                    );
                }
                (period, clock)
            });
            let compare = |seconds| {
                let year = tz::UtcDateTime::from_timespec(seconds, 0).unwrap().year();
                let offset = source.find_local_time_type(seconds).unwrap().ut_offset();
                assert_eq!(plan.offset_at(seconds, year), offset, "{name} @ {seconds}");
                for (period, clock) in &clocks {
                    assert_eq!(
                        clock.offset_at(seconds, year),
                        offset.rem_euclid(*period),
                        "{name} @ {seconds} mod {period}"
                    );
                }
            };
            for seconds in [-8_640_000_000_000, 0, 8_640_000_000_000] {
                compare(seconds);
            }
            for transition in source.transitions() {
                let time = transition.unix_leap_time();
                compare(time - 1);
                compare(time);
                compare(time + 1);
            }
            if let Some(rule) = plan.recurring {
                for year in 2500..2900 {
                    for time in [rule.start.at(year), rule.end.at(year)] {
                        compare(time - 1);
                        compare(time);
                        compare(time + 1);
                    }
                }
            }
        }
    }
}

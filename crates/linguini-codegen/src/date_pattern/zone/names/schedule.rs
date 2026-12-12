//! A generic name can change while the zone's offset stays fixed. Store only
//! observable changes, independently of the two clocks used to select them.

use super::ZoneNameInterval;
use crate::zone_offset::march_day as march;
use std::collections::BTreeMap;

/// UTC seconds and label slots. The first entry covers the earliest input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ZoneNameSchedule {
    pub labels: Vec<String>,
    pub history: Vec<(i64, usize)>,
    pub cycle: Option<Box<ZoneNameCycle>>,
}

/// All recurring TZif transitions in the pinned database are in March–November.
/// Once both clocks reach their annual rules, March 1's weekday determines every
/// transition. A row holds seconds from March 1 and the resulting label slot.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ZoneNameCycle {
    pub from: i64,
    pub initial: usize,
    pub changes: [Vec<(i64, usize)>; 7],
}

const DAY: i64 = 86_400;
fn january(year: i32) -> i64 {
    march(year - 1) + 306
}

fn weekday(day: i64) -> usize {
    (day + 4).rem_euclid(7) as usize
}

impl ZoneNameCycle {
    /// Some TZif histories spell out decades of the same annual rule. Move
    /// the cutoff only across years with identical labels at every boundary.
    fn fold_history(&mut self, history: &mut Vec<(i64, usize)>, first_year: i32) {
        for year in (1970..first_year).rev() {
            let start = january(year) * DAY;
            let index = history.partition_point(|&(time, _)| time < start);
            let anchor = march(year);
            let expected = self.changes[weekday(anchor)]
                .iter()
                .map(|&(time, label)| (anchor * DAY + time, label));
            if history[index - 1].1 != self.initial
                || !history[index..].iter().copied().eq(expected)
            {
                break;
            }
            self.from = start;
            history.truncate(index);
        }
    }
}

impl ZoneNameSchedule {
    pub(super) fn compile(runs: Vec<ZoneNameInterval>, year: i32) -> Option<Self> {
        let mut labels = Vec::new();
        let mut history = Vec::new();
        let mut changes = std::array::from_fn(|_| Vec::new());
        let from = january(year) * DAY;
        let mut samples = BTreeMap::new();
        for run in runs {
            let name = run.labels.into_iter().next()?.1;
            let index = labels
                .iter()
                .position(|label| label == &name)
                .unwrap_or_else(|| {
                    labels.push(name);
                    labels.len() - 1
                });
            if run.from < from {
                history.push((run.from, index));
            } else {
                samples.insert(run.from, index);
            }
        }
        let cycle = if samples.is_empty() {
            None
        } else {
            let initial = history.last()?.1;
            let mut observed = [false; 7];
            for y in year..year + super::comparison::SAMPLE_YEARS {
                let anchor = march(y);
                let slot = weekday(anchor);
                let row: Vec<_> = samples
                    .range(january(y) * DAY..january(y + 1) * DAY)
                    .map(|(&time, &index)| (time - anchor * DAY, index))
                    .collect();
                if row.last().is_some_and(|&(_, index)| index != initial)
                    || (observed[slot] && changes[slot] != row)
                {
                    return None;
                }
                observed[slot] = true;
                changes[slot] = row;
            }
            if observed.contains(&false) {
                return None;
            }
            let mut cycle = ZoneNameCycle {
                from,
                initial,
                changes,
            };
            cycle.fold_history(&mut history, year);
            Some(Box::new(cycle))
        };
        Some(Self {
            labels,
            history,
            cycle,
        })
    }

    pub fn label(&self, seconds: i64, year: i32) -> &str {
        let index = if let Some(cycle) = self.cycle.as_ref().filter(|cycle| seconds >= cycle.from) {
            let anchor = march(year);
            let elapsed = seconds - anchor * DAY;
            let changes = &cycle.changes[weekday(anchor)];
            let end = changes.partition_point(|&(time, _)| time <= elapsed);
            changes[..end]
                .last()
                .map_or(cycle.initial, |&(_, index)| index)
        } else {
            let end = self.history.partition_point(|&(time, _)| time <= seconds);
            self.history[end - 1].1
        };
        &self.labels[index]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folding_requires_the_starting_label_and_every_transition_to_match() {
        let mut cycle = ZoneNameCycle {
            from: january(2025) * DAY,
            initial: 1,
            changes: std::array::from_fn(|_| vec![(0, 2), (3600, 1)]),
        };
        let earlier = march(2023) * DAY;
        let last = march(2024) * DAY;
        for (initial, change, label) in [(0, 0, 2), (1, 1, 2), (1, 0, 3)] {
            let mut history = vec![
                (super::super::FIRST_INSTANT, initial),
                (earlier + change, label),
                (earlier + 3600, 1),
                (last, 2),
                (last + 3600, 1),
            ];
            cycle.from = january(2025) * DAY;
            cycle.fold_history(&mut history, 2025);
            assert_eq!(cycle.from, january(2024) * DAY);
            assert_eq!(history.len(), 3);
        }
    }
}

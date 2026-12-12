//! Project the selected zone's offset lookup and labels into authored templates.

use linguini_codegen::{RecurringTransition, ZoneNameCycle, ZoneNameSchedule, ZoneOffsetPlan};
use minijinja::{context, Value};

pub(super) fn share_offset_binding(
    plan: &ZoneOffsetPlan,
    formatter: &str,
    shared: &mut Vec<(ZoneOffsetPlan, String)>,
) -> (Value, String) {
    if let (None, [change]) = (plan.recurring, plan.changes.as_slice()) {
        return (
            context! {
                cutoff => change.unix_seconds * 1000,
                before => plan.initial_seconds,
                after => change.offset_seconds,
            },
            String::new(),
        );
    }
    let (binding, source) =
        if let Some((_, name)) = shared.iter().find(|(existing, _)| existing == plan) {
            (name.clone(), String::new())
        } else {
            let name = format!("{formatter}_offsetSeconds");
            let source = render_offset_lookup(&name, plan);
            shared.push((plan.clone(), name.clone()));
            (name, source)
        };
    (
        context! { binding, needs_year => plan.recurring.is_some() },
        source,
    )
}

fn render_offset_lookup(name: &str, plan: &ZoneOffsetPlan) -> String {
    let recurring = plan.recurring.map(|rule| {
        let transition = |date: RecurringTransition| {
            context! {
                march_anchor => date.march_anchor(), last_week => date.last_week,
                weekday => date.weekday, utc_seconds => date.utc_seconds,
            }
        };
        context! {
            first => rule.first_second, wraps_year => rule.daylight_wraps_year,
            first_milliseconds => rule.first_second.map(|seconds| seconds * 1000),
            standard => rule.standard_seconds, daylight => rule.daylight_seconds,
            start => transition(rule.start), end => transition(rule.end),
        }
    });
    let render = |unit| {
        let changes = plan
            .changes
            .iter()
            .map(|change| {
                context! { time => change.unix_seconds / unit, offset => change.offset_seconds }
            })
            .collect::<Vec<_>>();
        crate::templates::render(
            "formatters/date_zone",
            context! {
                name, recurring => &recurring, changes, initial => plan.initial_seconds,
                scaled_history => unit != 1, history_unit_ms => unit * 1000,
            },
        )
    };
    let seconds = render(1);
    if plan.changes.len() <= 2 {
        return seconds;
    }
    // Choose the largest unit that preserves every historical cutover exactly.
    let unit = history_unit(plan.changes.iter().map(|change| change.unix_seconds));
    if unit == 1 {
        return seconds;
    }
    let scaled = render(unit);
    if scaled.len() < seconds.len() {
        scaled
    } else {
        seconds
    }
}

fn history_unit(times: impl Iterator<Item = i64> + Clone) -> i64 {
    [86_400, 3600, 1800, 900, 60]
        .into_iter()
        .find(|&unit| times.clone().all(|time| time % unit == 0))
        .unwrap_or(1)
}

fn annual_changes(cycle: &ZoneNameCycle) -> Value {
    let windows = cycle.changes.each_ref().map(|row| match row.as_slice() {
        [(start, alternate), (end, normal)] if *normal == cycle.initial => {
            Some((*start, end - start, *alternate))
        }
        _ => None,
    });
    let from = cycle.from * 1000;
    let initial = cycle.initial;
    if let Some((_, duration, alternate)) = windows[0] {
        if windows.iter().all(|row| matches!(row, Some((_, width, label)) if *width == duration && *label == alternate)) {
            let starts = windows.map(|window| window.unwrap().0);
            return context! {from, initial, starts, duration, alternate};
        }
    }
    let rows = cycle.changes.each_ref().map(|row| {
        row.iter()
            .flat_map(|&(time, slot)| [time, slot as i64])
            .collect::<Vec<_>>()
    });
    context! {from, initial, rows}
}

pub(super) fn schedule(
    plan: &ZoneNameSchedule,
    formatter: &str,
    shared: &mut Vec<(ZoneNameSchedule, String)>,
    source: &mut String,
) -> String {
    let name = if let Some((_, binding)) = shared.iter().find(|(existing, _)| existing == plan) {
        binding
    } else {
        let name = format!("{formatter}_zoneName{}", shared.len());
        let unit = history_unit(plan.history[1..].iter().map(|&(time, _)| time));
        let changes = plan.history[1..]
            .iter()
            .map(|&(time, slot)| (time / unit, slot))
            .collect::<Vec<_>>();
        let cycle = plan.cycle.as_deref().map(annual_changes);
        source.push_str(&crate::templates::render(
            "formatters/date_zone_schedule",
            context! {
                name, labels => &plan.labels, initial => plan.history[0].1,
                changes, unit_ms => unit * 1000, cycle,
            },
        ));
        shared.push((plan.clone(), name));
        &shared.last().unwrap().1
    };
    crate::templates::DateFragment::ZoneSchedule
        .render(context! {name, needs_year => plan.cycle.is_some()})
        .trim_end()
        .to_owned()
}

pub(super) fn name(intervals: &[linguini_codegen::ZoneNameInterval]) -> String {
    let choices: Vec<_> = intervals
        .windows(2)
        .map(|pair| {
            context! {
                until => pair[1].from() * 1000, value => literal(pair[0].labels())
            }
        })
        .collect();
    let fallback = literal(intervals.last().expect("zone name intervals").labels());
    crate::templates::DateFragment::ZoneName
        .render(context! {choices, fallback})
        .trim_end()
        .to_owned()
}

pub(super) fn literal(labels: &[(i32, String)]) -> String {
    if let [(_, value)] = labels {
        return crate::ecmascript::string_literal(value);
    }
    let mut groups = Vec::<(&str, Vec<i32>)>::new();
    for (offset, label) in labels {
        if let Some((_, offsets)) = groups.iter_mut().find(|(existing, _)| *existing == label) {
            offsets.push(*offset);
        } else {
            groups.push((label, vec![*offset]));
        }
    }
    let fallback = groups
        .iter()
        .enumerate()
        .max_by_key(|(_, (_, offsets))| offsets.len())
        .map(|(index, _)| index)
        .expect("reachable timezone label");
    let (fallback, _) = groups.remove(fallback);
    let groups = groups
        .into_iter()
        .map(|(value, offsets)| context! {value, offsets})
        .collect::<Vec<_>>();
    crate::templates::DateFragment::OffsetLiteral
        .render(context! {groups, fallback})
        .trim_end()
        .to_owned()
}

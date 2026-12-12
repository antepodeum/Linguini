//! Project the selected zone's offset lookup and labels into authored templates.

use linguini_codegen::{RecurringTransition, ZoneOffsetPlan};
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
                anchor_day => date.anchor_day, last_week => date.last_week,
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
    let Some(unit) = [86_400, 3600, 1800, 900, 60].into_iter().find(|&unit| {
        plan.changes
            .iter()
            .all(|change| change.unix_seconds % unit == 0)
    }) else {
        return seconds;
    };
    let scaled = render(unit);
    if scaled.len() < seconds.len() {
        scaled
    } else {
        seconds
    }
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

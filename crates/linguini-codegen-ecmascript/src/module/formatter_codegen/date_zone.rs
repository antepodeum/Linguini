//! Project the selected zone's offset lookup and labels into authored templates.

use linguini_codegen::{RecurringTransition, ZoneOffsetPlan};
use minijinja::{context, Value};

pub(super) fn share_offset_binding(
    plan: &ZoneOffsetPlan,
    formatter: &str,
    shared: &mut Vec<(ZoneOffsetPlan, String)>,
) -> (Value, String) {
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
            standard => rule.standard_seconds, daylight => rule.daylight_seconds,
            start => transition(rule.start), end => transition(rule.end),
        }
    });
    let changes = plan
        .changes
        .iter()
        .map(|change| {
            context! {
                time => change.unix_seconds, offset => change.offset_seconds,
            }
        })
        .collect::<Vec<_>>();
    crate::templates::render(
        "formatters/date_zone",
        context! {
            name, recurring, changes, initial => plan.initial_seconds,
        },
    )
}

pub(super) fn literal(labels: &[(i32, String)]) -> String {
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

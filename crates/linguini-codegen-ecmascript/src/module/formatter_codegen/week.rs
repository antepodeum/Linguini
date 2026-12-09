//! Target projection of shared finite Gregorian week-format plans.

use linguini_codegen::DateFieldKind as Field;

use super::date_fields::{compose, DateExpression};
use super::{DateHelperRequirements, DateTables};
use crate::templates::DateFragment;
use minijinja::context;

pub(super) fn generate(
    locale: &str,
    dates: &linguini_cldr::DateFormatData,
    plan: &linguini_codegen::WeekDatePlan,
    name: &str,
    exported: bool,
    shared_tables: &mut DateTables,
) -> (String, DateHelperRequirements) {
    let mut helpers = DateHelperRequirements {
        month_days: plan.patterns[0].offset_fields().civil,
        ..DateHelperRequirements::default()
    };
    let mut patterns = Vec::new();
    for pattern in &plan.patterns {
        let compiled = super::project_date_parts(pattern, dates, name, locale, shared_tables);
        helpers.month_days |= compiled.helpers.month_days;
        helpers.padding |= compiled.helpers.padding;
        helpers.digits |= compiled.helpers.digits;
        helpers.timestamp |= compiled.helpers.timestamp;
        helpers.japanese |= compiled.helpers.japanese;
        helpers.japanese_year |= compiled.helpers.japanese_year;
        patterns.push(compiled);
    }
    helpers.date_coercion = !helpers.timestamp;
    let contexts: Vec<_> = patterns
        .iter()
        .map(|pattern| {
            context! {
                result => compose(&pattern.parts, pattern.localize_result),
                tables => &pattern.tables, periods => &pattern.periods, clock => &pattern.clock,
                zone_source => &pattern.zone_source,
            }
        })
        .collect();
    let mut choice = linguini_codegen::DateLiteralChoice::for_patterns(&plan.patterns);
    // Keep first-use remainder evaluation when a later branch introduces new arithmetic.
    let moduli_for = |rule: &linguini_cldr::PluralRule| {
        rule.conditions
            .iter()
            .flat_map(|condition| &condition.relations)
            .filter_map(|relation| relation.expression.modulo)
            .collect::<std::collections::BTreeSet<_>>()
    };
    let first_moduli = plan
        .selection
        .branches
        .first()
        .map(|branch| moduli_for(&branch.rule))
        .unwrap_or_default();
    if plan
        .selection
        .branches
        .iter()
        .any(|branch| !moduli_for(&branch.rule).is_subset(&first_moduli))
    {
        choice = None;
    }
    let mut defined = std::collections::BTreeSet::new();
    let mut branches = Vec::new();
    for branch in &plan.selection.branches {
        let mut moduli = Vec::new();
        let test = crate::plural::predicate::rule(&branch.rule, |relation| {
            let modulo_name = relation.expression.modulo.map(|modulus| {
                let name = format!("weekNumberModulo{modulus}");
                if defined.insert(modulus) {
                    moduli.push(context! { name => &name, binding => "weekNumber", modulo => modulus, bigint => false });
                }
                name
            });
            crate::plural::predicate::integer(
                relation,
                modulo_name.as_deref().unwrap_or("weekNumber"),
            )
        });
        branches.push(
            context! { test, moduli, pattern => &contexts[branch.result],
            value => choice.as_ref().map(|choice| &choice.values[branch.result]) },
        );
    }
    let factored = choice.as_ref().map(|choice| {
        let base = &patterns[0];
        let mut parts = base.parts[..choice.prefix.len()].to_vec();
        let selected = DateFragment::LiteralChoice.render(context! {
            branches => &branches, fallback => &choice.values[plan.selection.fallback],
        });
        parts.push(DateExpression::plain(selected));
        parts.extend_from_slice(&base.parts[base.parts.len() - choice.suffix.len()..]);
        context! {
            result => compose(&parts, base.helpers.digits && choice.can_localize_whole_result),
            clock => &base.clock, periods => &base.periods,
        }
    });
    let output = crate::templates::render(
        "formatters/week_date",
        context! {
            name, exported, branches, factored,
            timestamp => helpers.timestamp,
            month_week => plan.kind == linguini_codegen::WeekDateKind::Month,
            month_field => plan.patterns.iter().any(|pattern| pattern.fields.iter().any(|field| matches!(field, Field::Month | Field::StandaloneMonth | Field::Quarter | Field::StandaloneQuarter | Field::DayOfYear))),
            prepared_day => helpers.japanese && plan.kind == linguini_codegen::WeekDateKind::Year,
            offset => super::offset_context(&plan.patterns[0], true),
            zone => &patterns[0].zone,
            julian_day => plan.patterns.iter().any(|pattern| pattern.fields.contains(&Field::JulianDay)),
            month_anchor_offset => i16::from(plan.week.anchor_offset) - 1, patterns => &contexts,
            fallback => &contexts[plan.selection.fallback],
            week_year => plan.patterns.iter().any(|pattern| pattern.fields.contains(&Field::WeekYear)),
            previous => plan.week.previous_last_day.is_some(), next => plan.week.next_first_day.is_some(),
            anchor_offset => plan.week.anchor_offset, weekday_shift => plan.week.weekday_shift,
        },
    );
    (output, helpers)
}

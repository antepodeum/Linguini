//! Select calendar calculations for the fields used by each formatter.

use linguini_codegen::{DateFieldKind as Field, DateFormatPart, DatePatternPlan, IndianDate};
use minijinja::{context, Value};

pub(super) fn indian_body(plan: &DatePatternPlan, minus_sign: Option<&str>) -> String {
    let has = |kind| plan.fields.contains(&kind);
    let month = has(Field::Month)
        || has(Field::StandaloneMonth)
        || has(Field::Quarter)
        || has(Field::StandaloneQuarter);
    let day = has(Field::Day) || has(Field::WeekdayInMonth) || has(Field::WeekOfMonth);
    let week_year = has(Field::WeekYear);
    let week_number = has(Field::WeekOfYear);
    let year = has(Field::Year) || has(Field::ExtendedYear);
    let related = has(Field::RelatedYear);
    let signed = |kind| {
        plan.parts.iter().any(|part| {
            matches!(part, DateFormatPart::Field(field)
                if field.kind == kind && (field.width > 1 || minus_sign != Some("-")))
        })
    };
    let offset = plan.offset_fields();
    crate::templates::DateFragment::IndianBody.render(context! {
        civil => offset.civil, weekday => offset.weekday, month, day, year, related, minus_sign,
        year_sign => signed(Field::Year) || signed(Field::ExtendedYear),
        related_sign => signed(Field::RelatedYear), week_year, week_number,
        ordinal => month || day || has(Field::DayOfYear) || week_number || week_year,
        era_start => IndianDate::ERA_START,
        preceding_days => IndianDate::NEW_YEAR_ORDINAL - 1,
        weekday_shift => plan.week.map(|rules| rules.weekday_shift),
        anchor_offset => plan.week.map(|rules| rules.anchor_offset),
        previous => plan.week.is_some_and(|rules| rules.previous_last_day.is_some()),
        next => plan.week.is_some_and(|rules| rules.next_first_day.is_some()),
    })
}

pub(super) fn japanese_tree(eras: &[(u16, i32, u8, u8)]) -> Value {
    if eras.len() == 1 {
        let (era, ..) = eras[0];
        return context! { era };
    }
    let middle = eras.len() / 2;
    let (_, year, month, day) = eras[middle];
    context! {
        before => year * 512 + i32::from(month - 1) * 32 + i32::from(day),
        lower => japanese_tree(&eras[..middle]),
        upper => japanese_tree(&eras[middle..]),
    }
}

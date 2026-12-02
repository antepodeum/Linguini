//! Demand-selected numeric, date, and digit helper templates.

use crate::templates;
use minijinja::context;

/// Stable bindings for the digit alphabets used by one emitted formatter module.
/// Date templates use the primary binding; numeric requests can add distinct alphabets.
#[derive(Default)]
pub(super) struct DigitBindings {
    alphabets: Vec<String>,
}

impl DigitBindings {
    pub(super) fn new(date_digits: Option<&str>) -> Self {
        let mut bindings = Self::default();
        if let Some(digits) = date_digits {
            bindings.binding(digits);
        }
        bindings
    }

    pub(super) fn binding(&mut self, digits: &str) -> Option<String> {
        if digits == "0123456789" {
            return None;
        }
        let index = self
            .alphabets
            .iter()
            .position(|alphabet| alphabet == digits)
            .unwrap_or_else(|| {
                self.alphabets.push(digits.to_owned());
                self.alphabets.len() - 1
            });
        Some(if index == 0 {
            "localizeDigit".to_owned()
        } else {
            format!("__lgl_digit{}", index + 1)
        })
    }
}

pub(super) fn digit_lookup(digits: &str) -> minijinja::Value {
    let symbols =
        linguini_codegen::decimal_digit_symbols(digits).expect("validated CLDR decimal symbols");
    let single_unit = symbols.iter().all(|symbol| symbol.len_utf16() == 1);
    let code_point_offset = linguini_codegen::contiguous_decimal_digit_zero(&symbols)
        .filter(|_| !single_unit)
        .map(|zero| u32::from(zero) - u32::from('0'));
    let symbols = symbols.map(|symbol| symbol.to_string());
    context! { digits, symbols, single_unit, code_point_offset }
}

pub(super) fn digit_formatter_helper(digits: &str) -> String {
    templates::render("digit_helpers", context! { lookup => digit_lookup(digits) })
}

#[cfg(test)]
pub(super) fn date_formatter_helpers(padding: bool) -> String {
    templates::render("date_helpers", context! { padding })
}

pub(super) fn week_year_binding(
    locale: &str,
    plan: linguini_codegen::GregorianWeekYearPlan,
) -> String {
    if Some(plan) == linguini_codegen::GregorianWeekYearPlan::for_locale(locale) {
        return "getWeekYear".to_owned();
    }
    let weekday = [
        "Sunday",
        "Monday",
        "Tuesday",
        "Wednesday",
        "Thursday",
        "Friday",
        "Saturday",
    ][usize::from((7 - plan.weekday_shift) % 7)];
    format!("getWeekYear{weekday}{}Days", 7 - plan.anchor_offset)
}

pub(super) fn week_year_formatter_helper(
    name: &str,
    plan: linguini_codegen::GregorianWeekYearPlan,
) -> String {
    templates::render(
        "week_year_helpers",
        context! {
            name,
            weekday_shift => plan.weekday_shift, anchor_offset => plan.anchor_offset,
            previous_last_day => plan.previous_last_day, next_first_day => plan.next_first_day,
        },
    )
}

pub(super) fn week_year_parts_formatter_helper(
    name: &str,
    plan: linguini_codegen::GregorianWeekYearPlan,
) -> String {
    templates::render(
        "week_year_helpers",
        context! { name, parts => true,
            weekday_shift => plan.weekday_shift, anchor_offset => plan.anchor_offset,
            previous_last_day => plan.previous_last_day, next_first_day => plan.next_first_day,
        },
    )
}

pub(super) fn render_week_year_helper(
    locale: &str,
    plan: linguini_codegen::GregorianWeekYearPlan,
    from_parts: bool,
) -> String {
    let mut name = week_year_binding(locale, plan);
    if from_parts {
        name.push_str("FromParts");
        week_year_parts_formatter_helper(&name, plan)
    } else {
        week_year_formatter_helper(&name, plan)
    }
}

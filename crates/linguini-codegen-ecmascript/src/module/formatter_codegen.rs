//! Locale formatter lowering and demand-selected runtime assembly.

use linguini_codegen::DateFieldKind as Field;

mod calendar;
mod date_fields;
mod number_output;
mod week;

#[cfg(test)]
use super::formatter_helpers::{date_formatter_helpers, week_year_formatter_helper};
#[cfg(test)]
use linguini_cldr::NumberPattern;
use linguini_cldr::{compiled_date_formatting, compiled_number_formatting, NumberPaddingPosition};

use super::formatter_helpers::{digit_formatter_helper, digit_lookup, DigitBindings};

pub(super) fn formatter_data_declaration(
    locale: &str,
    requests: &[super::formatters::FormatterRequest],
    export_helpers: bool,
) -> String {
    use linguini_core::formatting::Formatter;
    use minijinja::context;
    let needs_number = requests.iter().any(|request| {
        matches!(
            request.options(),
            Formatter::Number(_) | Formatter::Currency(_)
        )
    });
    let needs_date = requests
        .iter()
        .any(|request| matches!(request.options(), Formatter::Date(_)));
    let mut digit_bindings = DigitBindings::new(needs_date.then(|| {
        compiled_date_formatting(locale)
            .expect("validated date locale")
            .digits
    }));
    let mut output = crate::templates::render("formatters/types", context! { needs_number });
    let mut plans = Vec::new();
    let mut numeric_bindings: Vec<(linguini_codegen::NumberFormatPlan, String)> = Vec::new();
    let mut date_bindings: Vec<(DateFormatterPlan, String)> = Vec::new();
    let mut date_helpers = DateHelperRequirements::default();
    let mut week_plans = Vec::new();
    let mut date_tables = DateTables::new();
    for request in requests {
        let name = super::formatters::formatter_binding(request);
        match request.options() {
            Formatter::Number(_) | Formatter::Currency(_) => {
                let selected = match request.options() {
                    Formatter::Number(options) => {
                        linguini_codegen::NumberFormatPlan::number(locale, options.style)
                    }
                    Formatter::Currency(options) => {
                        linguini_codegen::NumberFormatPlan::currency(locale, options)
                    }
                    Formatter::Date(_) => unreachable!("numeric request"),
                }
                .expect("validated CLDR number formatting plan");
                if let Some((_, binding)) =
                    numeric_bindings.iter().find(|(plan, _)| *plan == selected)
                {
                    output.push_str(&formatter_alias(&name, binding, export_helpers));
                    continue;
                }
                let plan = number_plan_context(&selected, &mut digit_bindings);
                plans.push(plan.clone());
                output.push_str(&crate::templates::render(
                    "formatters/number",
                    context! { name => &name, plan, exported => export_helpers },
                ));
                numeric_bindings.push((selected, name));
            }
            Formatter::Date(_) => {
                let dates = compiled_date_formatting(locale).expect("validated date locale");
                let selected = DateFormatterPlan::for_request(locale, &dates, request);
                if let Some((_, binding)) = date_bindings.iter().find(|(plan, _)| *plan == selected)
                {
                    output.push_str(&formatter_alias(&name, binding, export_helpers));
                    continue;
                }
                let (source, helpers) = generated_date_request(
                    locale,
                    &dates,
                    &selected,
                    &name,
                    export_helpers,
                    &mut date_tables,
                );
                output.push_str(&source);
                date_helpers.month_days |= helpers.month_days;
                date_helpers.padding |= helpers.padding;
                date_helpers.digits |= helpers.digits;
                if let Some(week) = helpers.week_year {
                    if !week_plans.contains(&(week, helpers.week_parts)) {
                        week_plans.push((week, helpers.week_parts));
                    }
                }
                date_helpers.japanese |= helpers.japanese;
                date_helpers.japanese_year |= helpers.japanese_year;
                date_bindings.push((selected, name));
            }
        }
    }
    if needs_number {
        output.push_str(&number_helpers(&plans));
    }
    if needs_date {
        output.push_str(&crate::templates::render(
            "date_helpers",
            context! { padding => date_helpers.padding, month_days => date_helpers.month_days },
        ));
    }
    if date_helpers.japanese {
        let eras = linguini_cldr::japanese_era_starts();
        let offsets = eras
            .iter()
            .map(|(_, year, ..)| year - 1)
            .collect::<Vec<_>>();
        output.push_str(&crate::templates::render("formatters/japanese_helpers", context! {tree => calendar::japanese_tree(eras), year => date_helpers.japanese_year, offsets}));
    }
    for (week, parts) in week_plans {
        output.push_str(&super::formatter_helpers::render_week_year_helper(
            locale, week, parts,
        ));
    }
    if date_helpers.digits {
        let dates = compiled_date_formatting(locale).expect("validated date locale");
        if !plans
            .iter()
            .any(|plan| plan.get_attr("digits").unwrap() == minijinja::Value::from(dates.digits))
        {
            output.push_str(&digit_formatter_helper(dates.digits));
        }
    }
    output
}

fn number_helpers(plans: &[minijinja::Value]) -> String {
    use minijinja::context;
    use std::collections::BTreeMap;
    let unique = |key: &str, selected: &dyn Fn(&minijinja::Value) -> bool| {
        plans
            .iter()
            .filter(|plan| selected(plan))
            .map(|plan| {
                (
                    plan.get_attr(key)
                        .expect("compiled number-plan field")
                        .to_string(),
                    plan.clone(),
                )
            })
            .collect::<BTreeMap<_, _>>()
            .into_values()
            .collect::<Vec<_>>()
    };
    let present = |plan: &minijinja::Value, key: &str| !plan.get_attr(key).unwrap().is_none();
    let precision = precision::PrecisionHelpers::for_plans(plans, MAX_NUMBER_DECIMAL_DIGITS);
    let mut output = crate::templates::render(
        "number_helpers",
        context! {
            rounding_plans => unique("rounding_helper", &|plan| !present(plan, "max_significant") && plan.get_attr("unlimited_precision").unwrap() != minijinja::Value::from(true)),
            scale_plans => unique("scale", &|plan| plan.get_attr("scale").unwrap() != minijinja::Value::from(1)),
            significant_plans => precision.rounding,
            padding_plans => precision.padding,
            significant_fraction_rounding => precision.variable_rounding,
            significant_fraction_bounded => precision.fraction_bounded,
            max_decimal_digits => MAX_NUMBER_DECIMAL_DIGITS,
            scientific_plans => unique("scientific_helper", &|plan| present(plan, "exponent_digits")),
            scientific_shift => plans.iter().any(|plan| present(plan, "exponent_digits") && !present(plan, "carry_fraction") && plan.get_attr("unlimited_precision").unwrap() != minijinja::Value::from(true)),
        },
    );
    for plan in unique("digit_helper", &|plan| present(plan, "digit_helper")) {
        output.push_str(&crate::templates::render(
            "digit_helpers",
            context! { name => plan.get_attr("digit_helper").unwrap(), lookup => plan.get_attr("digit_lookup").unwrap() },
        ));
    }
    output
}

const MAX_NUMBER_DECIMAL_DIGITS: usize = 8192;

mod precision;

#[cfg(test)]
fn number_plan(
    pattern: &NumberPattern,
    symbol: Option<&str>,
    numbers: &linguini_cldr::NumberFormatData,
    rounding: Option<&str>,
    digit_bindings: &mut DigitBindings,
) -> minijinja::Value {
    let plan = linguini_codegen::NumberFormatPlan::new(pattern, symbol, numbers, rounding)
        .expect("validated CLDR number formatting plan");
    number_plan_context(&plan, digit_bindings)
}

fn number_plan_context(
    plan: &linguini_codegen::NumberFormatPlan,
    digit_bindings: &mut DigitBindings,
) -> minijinja::Value {
    use minijinja::context;
    let rounding = &plan.rounding;
    let grouping = plan.grouping;
    let scientific = plan.scientific.as_ref();
    let significant = match plan.precision() {
        linguini_codegen::NumberPrecisionPlan::Significant { minimum, maximum } => {
            Some((minimum, maximum))
        }
        _ => None,
    };
    let scientific_helper = scientific.map(|scientific| {
        if scientific.exponent_step > 1 {
            format!("engineeringWith{}IntegerDigits", scientific.exponent_step)
        } else if scientific.integer_digits != 1 {
            format!("scientificWith{}IntegerDigits", scientific.integer_digits)
        } else {
            "scientificGeneratedDecimal".to_owned()
        }
    });
    // Significant rounding already pads nonzero mantissas. Zero alone needs a
    // literal suffix; engineering carries may shorten the remaining fraction.
    let fixed_significant_zero = scientific
        .and(significant)
        .filter(|(minimum, maximum)| {
            minimum == maximum
                && *maximum > 0
                && plan.minimum_significant_digits() == Some(*minimum)
        })
        .map(|(_, maximum)| "0".repeat(usize::from(maximum) - 1));
    let padding = number_padding_context(plan);
    let output = number_output::layout(
        plan,
        padding.as_ref().map(|(position, _)| *position),
        fixed_significant_zero.as_deref(),
    );
    let padding = padding.map(|(_, values)| values);
    let rounding_helper = if rounding.increment == "1" {
        format!("roundTo{}FractionDigits", rounding.fraction_digits)
    } else {
        format!(
            "roundTo{}FractionDigitsIncrement{}",
            rounding.fraction_digits, rounding.increment
        )
    };
    context! {
        output, prefix => &plan.affixes.prefix, suffix => &plan.affixes.suffix,
        negative_prefix => &plan.affixes.negative_prefix, negative_suffix => &plan.affixes.negative_suffix,
        min_integer => plan.min_integer_digits, min_fraction => plan.minimum_fraction_digits(),
        omit_integer_zero => plan.can_omit_integer_zero(),
        max_fraction => plan.max_fraction_digits, primary_group => grouping.map(|group| group.primary_size),
        grouping_threshold => grouping.map(|group| group.threshold), secondary_group => grouping.map(|group| group.secondary_size),
        decimal_symbol => plan.decimal_symbol, group_symbol => plan.group_symbol, digits => plan.digits, digit_lookup => digit_lookup(plan.digits),
        decimal_separator_always => plan.decimal_separator_always,
        digit_helper => digit_bindings.binding(plan.digits),
        scale => plan.scale, scale_shift => plan.scale_shift,
        min_significant => plan.minimum_significant_digits(),
        max_significant => significant.map(|(_, maximum)| maximum),
        fixed_significant_zero,
        rounding_helper, rounding => &rounding.increment, rounding_half => &rounding.half_integer,
        rounding_half_fraction => rounding.half_fraction,
        exponent_digits => scientific.map(|scientific| scientific.exponent_digits),
        exponential_symbol => scientific.map(|scientific| scientific.separator),
        minus_sign => scientific.map(|scientific| scientific.negative_sign),
        exponent_plus => scientific.map(|scientific| scientific.positive_sign),
        carry_fraction => scientific.and_then(|scientific| scientific.carry_fraction.as_deref()), padding,
        scientific_helper,
        scientific_integer_digits => scientific.map_or(1, |scientific| scientific.integer_digits),
        scientific_exponent_step => scientific.map_or(1, |scientific| scientific.exponent_step),
        scientific_carry_width => scientific.map_or(1, |scientific| scientific.integer_digits.max(scientific.exponent_step)),
        scientific_carry_integer => scientific.map(|scientific| if scientific.integer_digits == 0 { "0".to_owned() } else { "1".to_owned() + &"0".repeat(usize::from(scientific.integer_digits) - 1) }),
        unlimited_precision => plan.precision() == linguini_codegen::NumberPrecisionPlan::Unlimited,
    }
}

fn number_padding_context(
    plan: &linguini_codegen::NumberFormatPlan,
) -> Option<(NumberPaddingPosition, minijinja::Value)> {
    use minijinja::context;
    let padding = plan.padding.as_ref()?;
    let exponent_sign_width = plan.scientific.as_ref().and_then(|scientific| {
        let positive = scientific.positive_sign.chars().count();
        let negative = scientific.negative_sign.chars().count();
        (positive != negative).then(|| context! { positive, negative })
    });
    let scientific_width = plan.scientific.as_ref().map_or(0, |scientific| {
        scientific.separator.chars().count()
            + if exponent_sign_width.is_none() {
                scientific.positive_sign.chars().count()
            } else {
                0
            }
    });
    let available_width = |prefix: &str, suffix: &str| {
        usize::from(padding.width)
            .saturating_sub(prefix.chars().count() + suffix.chars().count() + scientific_width)
    };
    let positive_width = available_width(&plan.affixes.prefix, &plan.affixes.suffix);
    let negative_width =
        available_width(&plan.affixes.negative_prefix, &plan.affixes.negative_suffix);
    if positive_width == 0 && negative_width == 0 {
        return None;
    }
    // Each digit substitution replaces one scalar with one scalar. Measure the body
    // before substitution and correct only the selected separators' UTF-16 widths.
    let surrogates = |text: &str| text.encode_utf16().count() - text.chars().count();
    Some((
        padding.position,
        context! {
            character => padding.character.to_string(), positive_width, negative_width, exponent_sign_width,
            decimal_surrogates => surrogates(plan.decimal_symbol), group_surrogates => surrogates(plan.group_symbol),
        },
    ))
}

#[derive(Default)]
struct DateHelperRequirements {
    month_days: bool,
    week_parts: bool,
    japanese: bool,
    japanese_year: bool,
    week_year: Option<linguini_codegen::GregorianWeekYearPlan>,
    padding: bool,
    digits: bool,
}

type DateTables = std::collections::BTreeMap<String, Vec<&'static str>>;

fn formatter_alias(name: &str, binding: &str, exported: bool) -> String {
    if exported {
        super::exports::ValueExport::alias(name, binding).statement(true)
    } else {
        crate::templates::render(
            "module/constant",
            minijinja::context! {name, value => binding, exported},
        )
    }
}

/// Common semantic plans wrapped only to select target syntax and share target bindings.
#[derive(PartialEq, Eq)]
enum DateFormatterPlan {
    Pattern(linguini_codegen::DatePatternPlan),
    Week(linguini_codegen::WeekDatePlan),
}

impl DateFormatterPlan {
    fn for_request(
        locale: &str,
        dates: &linguini_cldr::DateFormatData,
        request: &super::formatters::FormatterRequest,
    ) -> Self {
        if let Some(plan) = linguini_codegen::week_date_request_plan(locale, request)
            .expect("validated CLDR week request")
        {
            Self::Week(plan)
        } else {
            Self::Pattern(
                linguini_codegen::DatePatternPlan::for_request(locale, dates, request)
                    .expect("validated CLDR date request"),
            )
        }
    }
}

fn generated_date_request(
    locale: &str,
    dates: &linguini_cldr::DateFormatData,
    plan: &DateFormatterPlan,
    name: &str,
    exported: bool,
    shared_tables: &mut DateTables,
) -> (String, DateHelperRequirements) {
    let plan = match plan {
        DateFormatterPlan::Week(plan) => {
            return week::generate(locale, dates, plan, name, exported, shared_tables);
        }
        DateFormatterPlan::Pattern(plan) => plan,
    };
    let pattern = project_date_parts(plan, dates, name, locale, shared_tables);
    (pattern.render(name, exported), pattern.helpers)
}

struct CompiledDatePattern {
    parts: Vec<date_fields::DateExpression>,
    tables: Vec<minijinja::Value>,
    periods: Vec<minijinja::Value>,
    helpers: DateHelperRequirements,
    clock: minijinja::Value,
    localize_result: bool,
}

impl CompiledDatePattern {
    fn render(&self, name: &str, exported: bool) -> String {
        crate::templates::render(
            "formatters/date",
            minijinja::context! {
                name, exported, result => date_fields::compose(&self.parts, self.localize_result),
                tables => &self.tables, periods => &self.periods, clock => &self.clock,
            },
        )
    }
}

#[cfg(test)]
fn date_parts(
    pattern: &str,
    dates: &linguini_cldr::DateFormatData,
    name: &str,
    requested_locale: &str,
    shared_tables: &mut DateTables,
) -> CompiledDatePattern {
    let calendar = linguini_cldr::compiled_calendar_formatting(dates.locale, "gregory")
        .expect("validated locale has pinned Gregorian symbols");
    let plan = linguini_codegen::DatePatternPlan::new(requested_locale, pattern, &calendar)
        .expect("validated date pattern and symbols");
    project_date_parts(&plan, dates, name, requested_locale, shared_tables)
}

fn project_date_parts(
    plan: &linguini_codegen::DatePatternPlan,
    dates: &linguini_cldr::DateFormatData,
    name: &str,
    requested_locale: &str,
    shared_tables: &mut DateTables,
) -> CompiledDatePattern {
    use minijinja::context;
    let mut helpers = DateHelperRequirements::default();
    let mut parts = Vec::new();
    let mut tables = std::collections::BTreeMap::<String, Vec<&str>>::new();
    let fields = &plan.fields;
    let offset = offset_context(plan, false);
    let shifted = plan.utc_offset.minutes() != 0;
    helpers.month_days = offset.get_attr("civil").unwrap().is_true();
    let mut has_periods = false;
    let mut exact_periods = false;
    let mut total_minutes = false;
    let mut exact_count = 0;
    let period_binding = |index| {
        if index == 0 {
            "dayPeriod".to_owned()
        } else {
            format!("dayPeriod{}", index + 1)
        }
    };
    let periods = plan.periods.iter().enumerate().map(|(index, plan)| {
        let binding = period_binding(index);
        has_periods |= !plan.exact.is_empty() || plan.spans.len() > 1;
        exact_periods |= !plan.exact.is_empty();
        exact_count += plan.exact.len();
        let minute_clock = plan.spans.iter().any(|span| span.before % 60 != 0);
        total_minutes |= minute_clock;
        let spans: Vec<_> = plan.spans.iter().map(|span| context! {
            before => if minute_clock { span.before } else { span.before / 60 }, value => span.value,
        }).collect();
        let exact: Vec<_> = plan.exact.iter().map(|period| context! {
            hour => period.at / 60, minute => period.at % 60, value => period.value,
        }).collect();
        context! { binding, spans, exact, minute_clock }
    }).collect();
    helpers.week_year = fields
        .contains(&Field::WeekYear)
        .then(|| plan.week.expect("validated week-year field rules"));
    helpers.week_parts = shifted && helpers.week_year.is_some();
    let week_year_binding = helpers.week_year.map(|week| {
        let mut binding = super::formatter_helpers::week_year_binding(requested_locale, week);
        if helpers.week_parts {
            binding.push_str("FromParts");
        }
        binding
    });
    helpers.japanese = plan.calendar_year == linguini_codegen::CalendarYearPlan::Japanese
        && (fields.contains(&Field::Year) || fields.contains(&Field::Era));
    helpers.japanese_year = helpers.japanese && fields.contains(&Field::Year);
    let signed_calendar_year = plan.calendar_year.signed_year() && fields.contains(&Field::Year);
    let minus_sign = (helpers.week_year.is_some() || signed_calendar_year).then(|| {
        compiled_number_formatting(requested_locale)
            .expect("validated numeric date symbols")
            .minus_sign
    });
    let signed_week_year = minus_sign.is_some_and(|sign| sign != "-")
        || plan.parts.iter().any(|part| matches!(part, linguini_codegen::DateFormatPart::Field(field) if field.kind == Field::WeekYear && field.width > 1));
    let japanese = helpers.japanese;
    let clock = context! {
        offset,
        uses_date => !fields.is_empty(),
        bound_month => shifted || japanese || fields.iter().any(|kind| matches!(kind, Field::DayOfYear | Field::WeekYear | Field::WeekOfMonth | Field::WeekOfYear)),
        ordinal_setup => date_fields::ordinal_setup(plan, japanese),
        exact_time => exact_count > 1 && (fields.contains(&Field::Minute) || fields.contains(&Field::Second) || fields.contains(&Field::FractionalSecond)),
        year => fields.contains(&Field::Year),
        prepared_year => fields.contains(&Field::WeekOfYear),
        prepared_day => fields.contains(&Field::WeekOfYear) && japanese,
        year_offset => match plan.calendar_year { linguini_codegen::CalendarYearPlan::Linear {offset,..} => offset, linguini_codegen::CalendarYearPlan::Japanese => 0 },
        japanese,
        single_era => plan.calendar_year.single_era(),
        signed_calendar_year,
        signed_calendar_year_parts => signed_calendar_year && (minus_sign != Some("-") || plan.parts.iter().any(|part| matches!(part, linguini_codegen::DateFormatPart::Field(field) if field.kind == Field::Year && field.width > 1))),
        week_year => fields.contains(&Field::WeekYear),
        week_year_binding,
        minus_sign,
        signed_week_year,
        era => fields.contains(&Field::Era) && !plan.calendar_year.single_era(),
        hours => has_periods,
        minutes => (exact_periods || total_minutes) && fields.contains(&Field::Minute),
        seconds => exact_periods && fields.contains(&Field::Second),
        milliseconds => exact_periods && fields.contains(&Field::FractionalSecond),
        total_minutes,
    };
    for part in &plan.parts {
        let field = match part {
            linguini_codegen::DateFormatPart::Literal(value) => {
                parts.push(date_fields::DateExpression::plain(
                    crate::ecmascript::string_literal(value),
                ));
                continue;
            }
            linguini_codegen::DateFormatPart::Field(field) => field,
        };
        let kind = field.kind;
        let width = field.width;
        let period = field
            .period
            .map(|index| context! { binding => period_binding(index) });
        let mut table = None;
        let symbols = &field.symbols;
        if let Some(values) = &symbols.names {
            let proposed = format!(
                "{name}_{}{}_{width}",
                if matches!(
                    kind,
                    Field::StandaloneMonth | Field::StandaloneWeekday | Field::StandaloneQuarter
                ) {
                    "standalone_"
                } else {
                    ""
                },
                match kind
                    .symbol_group()
                    .expect("compiled names have an index group")
                {
                    linguini_codegen::DateSymbolGroup::Month => "months",
                    linguini_codegen::DateSymbolGroup::Quarter => "quarters",
                    linguini_codegen::DateSymbolGroup::Weekday => "weekdays",
                    linguini_codegen::DateSymbolGroup::Era => "eras",
                }
            );
            let binding = shared_tables
                .iter()
                .find(|(_, existing)| existing.as_slice() == values.as_slice())
                .map(|(binding, _)| binding.clone())
                .unwrap_or(proposed);
            if !shared_tables.contains_key(&binding) {
                shared_tables.insert(binding.clone(), values.clone());
                tables.insert(binding.clone(), values.clone());
            }
            table = Some(binding);
        }
        let numeric = kind.is_numeric(width);
        helpers.padding |= kind == Field::FractionalSecond
            || (numeric && width == 2)
            || (kind == Field::DayOfYear && width > 1)
            || (matches!(kind, Field::Year | Field::WeekYear) && width > 2);
        helpers.digits |= numeric && dates.digits != "0123456789";
        // Short static suffixes replace a padEnd call without expanding large widths.
        let fraction_zeros = (kind == Field::FractionalSecond && (4..=12).contains(&width))
            .then(|| "0".repeat(width - 3));
        let values = context! {
            width, table, weekday_shift => field.weekday_shift, period, fraction_zeros,
            am => symbols.am, pm => symbols.pm, ad => symbols.ad, bc => symbols.bc,
            first_year => symbols.first_year,
        };
        parts.push(date_fields::DateExpression {
            source: date_fields::render(field, values, &clock),
            localize_digits: numeric && dates.digits != "0123456789",
        });
    }
    CompiledDatePattern {
        localize_result: helpers.digits && plan.can_localize_whole_result,
        parts,
        tables: tables
            .into_iter()
            .map(|(name, values)| context! { name, values })
            .collect(),
        periods,
        helpers,
        clock,
    }
}

/// A static getter/rollover demand plan; no time-zone option is interpreted by the runtime.
fn offset_context(plan: &linguini_codegen::DatePatternPlan, week: bool) -> minijinja::Value {
    use minijinja::context;
    let minutes = plan.utc_offset.minutes();
    let any = |kinds: &[Field]| plan.fields.iter().any(|field| kinds.contains(field));
    let civil = minutes != 0
        && (week
            || any(&[
                Field::Year,
                Field::WeekYear,
                Field::Month,
                Field::StandaloneMonth,
                Field::Quarter,
                Field::StandaloneQuarter,
                Field::Day,
                Field::DayOfYear,
                Field::WeekdayInMonth,
                Field::Era,
                Field::WeekOfYear,
                Field::WeekOfMonth,
            ]));
    let weekday = minutes != 0
        && (week
            || any(&[
                Field::Weekday,
                Field::LocalWeekday,
                Field::StandaloneWeekday,
                Field::WeekYear,
                Field::WeekOfYear,
                Field::WeekOfMonth,
            ]));
    let hours = minutes != 0 && plan.clock_uses_hour();
    let minute = minutes % 60 != 0 && any(&[Field::Minute]);
    let day = civil || weekday;
    let hour = day || hours;
    context! { civil, weekday, hours, minute, day, hour,
        carry => hour && minutes % 60 != 0,
        hour_offset => minutes / 60, minute_offset => minutes % 60,
        positive => minutes > 0,
    }
}

#[cfg(test)]
mod tests;

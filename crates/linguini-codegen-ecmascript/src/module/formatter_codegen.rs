//! Locale formatter lowering and demand-selected runtime assembly.

use linguini_codegen::{DateFieldKind as Field, NumberFormatPlan};

mod calendar;
mod compact;
mod date_fields;
mod date_zone;
mod number;
mod number_helpers;
mod number_output;
mod precision;
mod week;

use number::{compile_number, CompiledNumber};
use number_helpers::number_helpers;

#[cfg(test)]
use super::formatter_helpers::{date_formatter_helpers, week_year_formatter_helper};
use linguini_cldr::{compiled_date_formatting, compiled_number_formatting};
#[cfg(test)]
use linguini_cldr::{NumberPaddingPosition, NumberPattern};
#[cfg(test)]
use linguini_codegen::NumberPrecisionPlan;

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
    let mut numeric_bindings: Vec<(CompiledNumber, String)> = Vec::new();
    let mut compact_divisors = std::collections::BTreeMap::new();
    let mut date_bindings: Vec<(DateFormatterPlan, String)> = Vec::new();
    let mut date_helpers = DateHelperRequirements::default();
    let mut week_plans = Vec::new();
    let mut date_tables = DateTables::new();
    for request in requests {
        let name = super::formatters::formatter_binding(request);
        match request.options() {
            Formatter::Number(_) | Formatter::Currency(_) => {
                let selected = match request.options() {
                    Formatter::Number(options) => NumberFormatPlan::number(locale, options.style),
                    Formatter::Currency(options) => NumberFormatPlan::currency(locale, options),
                    Formatter::Date(_) => unreachable!("numeric request"),
                }
                .expect("validated CLDR number formatting plan");
                if let Some((_, binding)) = numeric_bindings
                    .iter()
                    .find(|(number, _)| number.model == selected)
                {
                    output.push_str(&formatter_alias(&name, binding, export_helpers));
                    continue;
                }
                let number = compile_number(selected, &mut digit_bindings);
                let divisor = compact::reuse_divisor(
                    number.model.compact.as_deref(),
                    &mut compact_divisors,
                    &name,
                );
                output.push_str(&number.render_using_divisor(&name, export_helpers, divisor));
                numeric_bindings.push((number, name));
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
                date_helpers.timestamp |= helpers.timestamp;
                date_helpers.date_coercion |= helpers.date_coercion;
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
        output.push_str(&number_helpers(
            numeric_bindings.iter().map(|(number, _)| number),
        ));
    }
    if needs_date {
        output.push_str(&crate::templates::render(
            "date_helpers",
            context! {
                march => date_tables.march,
                padding => date_helpers.padding, month_days => date_helpers.month_days,
                timestamp => date_helpers.timestamp, date_coercion => date_helpers.date_coercion,
            },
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
        if !numeric_bindings
            .iter()
            .any(|(number, _)| number.model.digits == dates.digits)
        {
            output.push_str(&digit_formatter_helper(dates.digits));
        }
    }
    output
}

const MAX_NUMBER_DECIMAL_DIGITS: usize = 8192;

#[cfg(test)]
fn number_plan(
    pattern: &NumberPattern,
    symbol: Option<&str>,
    numbers: &linguini_cldr::NumberFormatData,
    rounding: Option<&str>,
    digit_bindings: &mut DigitBindings,
) -> CompiledNumber {
    let plan = NumberFormatPlan::new(pattern, symbol, numbers, rounding)
        .expect("validated CLDR number formatting plan");
    compile_number(plan, digit_bindings)
}

#[derive(Default)]
struct DateHelperRequirements {
    timestamp: bool,
    date_coercion: bool,
    month_days: bool,
    week_parts: bool,
    japanese: bool,
    japanese_year: bool,
    week_year: Option<linguini_codegen::GregorianWeekYearPlan>,
    padding: bool,
    digits: bool,
}

#[derive(Default)]
struct DateTables {
    march: bool,
    symbols: std::collections::BTreeMap<String, Vec<&'static str>>,
    zones: Vec<(linguini_codegen::ZoneOffsetPlan, String)>,
    schedules: Vec<(linguini_codegen::ZoneNameSchedule, String)>,
}

impl DateTables {
    fn new() -> Self {
        Self::default()
    }
}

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
    zone: Option<minijinja::Value>,
    zone_source: String,
    localize_result: bool,
}

impl CompiledDatePattern {
    fn render(&self, name: &str, exported: bool) -> String {
        crate::templates::render(
            "formatters/date",
            minijinja::context! {
                name, exported, result => date_fields::compose(&self.parts, self.localize_result),
                tables => &self.tables, periods => &self.periods, clock => &self.clock,
                timestamp => self.helpers.timestamp, zone => &self.zone, zone_source => &self.zone_source,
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
    let shifted_fields = plan.offset_fields();
    let offset = offset_context(plan, false);
    let march = date_zone::March::for_plan(plan);
    shared_tables.march |= march.is_some();
    let (zone, mut zone_source) = plan
        .zone_offsets
        .as_ref()
        .map(|plan| {
            let (values, source) =
                date_zone::share_offset_binding(plan, march, name, &mut shared_tables.zones);
            (Some(values), source)
        })
        .unwrap_or_default();
    let shifted = shifted_fields.civil;
    helpers.month_days = shifted_fields.civil;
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
    let indian = plan.calendar_year == linguini_codegen::CalendarYearPlan::Indian;
    helpers.week_year = (!indian && fields.contains(&Field::WeekYear))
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
    let extended_year =
        fields.contains(&Field::ExtendedYear) || fields.contains(&Field::RelatedYear);
    let julian_day = fields.contains(&Field::JulianDay);
    helpers.timestamp = julian_day
        || zone.is_some()
        || plan.parts.iter().any(|part| {
            matches!(
                part,
                linguini_codegen::DateFormatPart::ZoneName(_)
                    | linguini_codegen::DateFormatPart::ZoneSchedule(_)
            )
        });
    helpers.date_coercion = !helpers.timestamp;
    let minus_sign =
        (fields.contains(&Field::WeekYear) || signed_calendar_year || extended_year || julian_day)
            .then(|| {
                compiled_number_formatting(requested_locale)
                    .expect("validated numeric date symbols")
                    .minus_sign
            });
    let signed_week_year = minus_sign.is_some_and(|sign| sign != "-")
        || plan.parts.iter().any(|part| matches!(part, linguini_codegen::DateFormatPart::Field(field) if field.kind == Field::WeekYear && field.width > 1));
    let japanese = helpers.japanese;
    let milliseconds_in_day = fields.contains(&Field::MillisecondOfDay);
    let clock = context! {
        offset, march => march.map(|anchor| context! {from => anchor.from}),
        uses_date => march.is_some() || fields.len() > usize::from(julian_day),
        julian_day,
        julian_day_epoch => linguini_codegen::JULIAN_DAY_UNIX_EPOCH,
        timestamp_offset => i64::from(plan.utc_offset.minutes().unsigned_abs()) * 60_000,
        timestamp_offset_negative => plan.utc_offset.minutes() < 0,
        signed_julian_day => julian_day && (minus_sign != Some("-") || plan.parts.iter().any(|part| matches!(part, linguini_codegen::DateFormatPart::Field(field) if field.kind == Field::JulianDay && field.width > 1))),
        bound_month => shifted || japanese || fields.iter().any(|kind| matches!(kind, Field::DayOfYear | Field::WeekYear | Field::WeekOfMonth | Field::WeekOfYear)),
        indian_setup => indian.then(|| calendar::indian_body(plan, minus_sign)),
        ordinal_setup => if indian { String::new() } else { date_fields::ordinal_setup(plan, japanese) },
        exact_time => exact_count > 1 && (milliseconds_in_day || fields.contains(&Field::Minute) || fields.contains(&Field::Second) || fields.contains(&Field::FractionalSecond)),
        year => fields.contains(&Field::Year),
        extended_year,
        signed_extended_year => extended_year && (minus_sign != Some("-") || plan.parts.iter().any(|part| matches!(part, linguini_codegen::DateFormatPart::Field(field) if matches!(field.kind, Field::ExtendedYear | Field::RelatedYear) && field.width > 1))),
        prepared_year => fields.contains(&Field::WeekOfYear),
        prepared_day => fields.contains(&Field::WeekOfYear) && japanese,
        year_offset => match plan.calendar_year { linguini_codegen::CalendarYearPlan::Linear {offset,..} => offset, linguini_codegen::CalendarYearPlan::Japanese | linguini_codegen::CalendarYearPlan::Indian => 0 },
        japanese,
        single_era => plan.calendar_year.single_era(),
        signed_calendar_year,
        signed_calendar_year_parts => signed_calendar_year && (minus_sign != Some("-") || plan.parts.iter().any(|part| matches!(part, linguini_codegen::DateFormatPart::Field(field) if field.kind == Field::Year && field.width > 1))),
        week_year => fields.contains(&Field::WeekYear),
        week_year_binding,
        minus_sign,
        signed_week_year,
        era => fields.contains(&Field::Era) && !plan.calendar_year.single_era(),
        hours => has_periods || milliseconds_in_day,
        minutes => milliseconds_in_day || ((exact_periods || total_minutes) && fields.contains(&Field::Minute)),
        seconds => milliseconds_in_day || (exact_periods && fields.contains(&Field::Second)),
        milliseconds => milliseconds_in_day || (exact_periods && fields.contains(&Field::FractionalSecond)),
        milliseconds_in_day,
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
            linguini_codegen::DateFormatPart::OffsetLiteral(labels) => {
                parts.push(date_fields::DateExpression::plain(date_zone::literal(
                    labels,
                )));
                continue;
            }
            linguini_codegen::DateFormatPart::ZoneName(intervals) => {
                parts.push(date_fields::DateExpression::plain(date_zone::name(
                    intervals,
                )));
                continue;
            }
            linguini_codegen::DateFormatPart::ZoneSchedule(schedule) => {
                let expression = date_zone::schedule(
                    schedule,
                    march,
                    name,
                    &mut shared_tables.schedules,
                    &mut zone_source,
                );
                parts.push(date_fields::DateExpression::plain(expression));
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
                .symbols
                .iter()
                .find(|(_, existing)| existing.as_slice() == values.as_slice())
                .map(|(binding, _)| binding.clone())
                .unwrap_or(proposed);
            if !shared_tables.symbols.contains_key(&binding) {
                shared_tables
                    .symbols
                    .insert(binding.clone(), values.clone());
                tables.insert(binding.clone(), values.clone());
            }
            table = Some(binding);
        }
        let numeric = kind.is_numeric(width);
        helpers.padding |= kind == Field::FractionalSecond
            || (numeric && width == 2)
            || (matches!(
                kind,
                Field::DayOfYear
                    | Field::JulianDay
                    | Field::MillisecondOfDay
                    | Field::ExtendedYear
                    | Field::RelatedYear
            ) && width > 1)
            || (matches!(kind, Field::Year | Field::WeekYear) && width > 2);
        helpers.digits |= numeric && dates.digits != "0123456789";
        // Short static suffixes replace a padEnd call without expanding large widths.
        let fraction_zeros = (kind == Field::FractionalSecond && (4..=12).contains(&width))
            .then(|| "0".repeat(width - 3));
        let values = context! {
            width, table, weekday_shift => field.weekday_shift, period, fraction_zeros,
            related => kind == Field::RelatedYear,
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
        zone,
        zone_source,
    }
}

/// A static getter/rollover demand plan; no time-zone option is interpreted by the runtime.
fn offset_context(plan: &linguini_codegen::DatePatternPlan, week_number: bool) -> minijinja::Value {
    use minijinja::context;
    let minutes = plan.utc_offset.minutes();
    let fields = plan.offset_fields();
    let named = plan.zone_offsets.as_ref();
    let shifted_week = week_number && (minutes != 0 || named.is_some());
    let civil = shifted_week || fields.civil;
    let weekday = shifted_week || fields.weekday;
    let hours = fields.hour;
    let minute = fields.minute;
    let day = civil || weekday;
    let hour = day || hours;
    context! { civil, weekday, hours, minute, day, hour, second => fields.second,
        named => named.is_some(),
        forward => named.is_some_and(|zone| zone.offsets().any(|offset| offset > 0)),
        backward => named.is_some_and(|zone| zone.offsets().any(|offset| offset < 0)),
        carry => hour && minutes % 60 != 0,
        hour_offset => minutes / 60, minute_offset => minutes % 60,
        wrapped_minute_offset => minutes.rem_euclid(60),
        positive => minutes > 0,
    }
}

#[cfg(test)]
mod tests;

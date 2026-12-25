//! Native previews of ISO strings and numeric timestamps through the shared CLDR planner.

use linguini_codegen::DateFieldKind as Field;

use linguini_cldr::compiled_date_formatting;
use linguini_codegen::{decimal_digit_symbols, DateFormatPart, DatePatternPlan, FormatterRequest};
use linguini_ir::IrFormatter;
#[cfg(test)]
use linguini_ir::{IrFormatterArgument, IrFormatterKind};

use super::{append_localized_digits, RenderError, SampleValue};

#[cfg(test)]
pub(super) fn format_date(
    locale: &str,
    value: &str,
    arguments: &[IrFormatterArgument],
) -> Result<String, RenderError> {
    let request = FormatterRequest::new(&IrFormatter::new(
        IrFormatterKind::Date,
        arguments.to_owned(),
    ));
    format_date_input(locale, DateInput::Iso(value), &request)
}

pub(super) fn format_sample_date(
    locale: &str,
    value: &SampleValue,
    options: &linguini_core::formatting::DateOptions,
) -> Result<String, RenderError> {
    let request = FormatterRequest::new(&IrFormatter::from_options(
        linguini_core::formatting::Formatter::Date(options.clone()),
    ));
    match value {
        SampleValue::String(value) => format_date_input(locale, DateInput::Iso(value), &request),
        SampleValue::Number(value) => {
            format_date_input(locale, DateInput::Timestamp(value), &request)
        }
        SampleValue::Boolean(_) => Err(RenderError::InvalidDate {
            value: value.as_text(),
        }),
    }
}

enum DateInput<'a> {
    Iso(&'a str),
    Timestamp(&'a str),
}

fn format_date_input(
    locale: &str,
    value: DateInput<'_>,
    request: &FormatterRequest,
) -> Result<String, RenderError> {
    let dates = compiled_date_formatting(locale)
        .ok_or_else(|| super::missing_cldr_data("date formatting", locale))?;
    let week = linguini_codegen::week_date_request_plan(locale, request).map_err(pattern_error)?;
    let ordinary = if week.is_none() {
        Some(DatePatternPlan::for_request(locale, &dates, request).map_err(pattern_error)?)
    } else {
        None
    };
    let offset_plan = week
        .as_ref()
        .map(|plan| &plan.patterns[0])
        .or(ordinary.as_ref())
        .expect("selected date plan");
    let date = match value {
        DateInput::Iso(value) => parse_date(value)?,
        DateInput::Timestamp(value) => input::parse_timestamp(value)?,
    };
    let instant = date;
    let offset = match &offset_plan.zone_offsets {
        Some(zone) => zone.offset_at(instant.unix_seconds(), instant.year),
        None => i32::from(offset_plan.utc_offset.minutes()) * 60,
    };
    let date = date.with_offset(offset);
    let indian = (offset_plan.calendar_year == linguini_codegen::CalendarYearPlan::Indian)
        .then(|| linguini_codegen::IndianDate::from_gregorian(date.year, date.month, date.day));
    let month = indian.map_or(date.month, |d| d.month());
    let day = indian.map_or(date.day, |d| d.day());
    let week_number = week.as_ref().map(|plan| {
        if plan.kind == linguini_codegen::WeekDateKind::Month {
            plan.week.month_week_number(day, date.weekday)
        } else if let Some(local) = indian {
            local.week(plan.week, date.weekday).1
        } else {
            plan.week
                .week_number(date.year, date.month - 1, date.day, date.weekday)
        }
    });
    let plan = if let Some(week) = &week {
        let index = *week
            .selection
            .result_for_integer(u64::from(week_number.expect("week date")))
            .expect("week is inside the compiled domain");
        &week.patterns[index]
    } else {
        ordinary.as_ref().expect("ordinary date plan")
    };
    let milliseconds_in_day = plan.fields.contains(&Field::MillisecondOfDay);
    let julian_day = plan
        .fields
        .contains(&Field::JulianDay)
        .then(|| date.days_since_epoch() + linguini_codegen::JULIAN_DAY_UNIX_EPOCH);
    let displayed_minutes = if milliseconds_in_day || plan.fields.contains(&Field::Minute) {
        date.minute
    } else {
        0
    };
    let exact_period = (!(milliseconds_in_day || plan.fields.contains(&Field::Second))
        || date.second == 0)
        && (!(milliseconds_in_day || plan.fields.contains(&Field::FractionalSecond))
            || date.millisecond == 0);
    let period_minute = u16::from(date.hour) * 60 + u16::from(displayed_minutes);
    let digits = decimal_digit_symbols(dates.digits)
        .ok_or_else(|| super::missing_cldr_data("numeric date symbols", locale))?;
    let mut output = String::new();
    for part in &plan.parts {
        match part {
            DateFormatPart::Literal(value) => output.push_str(value),
            DateFormatPart::ZoneSchedule(schedule) => {
                output.push_str(schedule.label(instant.unix_seconds(), instant.year));
            }
            DateFormatPart::ZoneName(intervals) => {
                let seconds = instant.unix_seconds();
                let end = intervals.partition_point(|interval| interval.from() <= seconds);
                output.push_str(
                    intervals[end - 1]
                        .label(offset)
                        .expect("reachable zone label"),
                );
            }
            DateFormatPart::OffsetLiteral(labels) => {
                let index = labels
                    .binary_search_by_key(&offset, |(seconds, _)| *seconds)
                    .expect("reachable timezone offset has a compiled label");
                output.push_str(&labels[index].1);
            }
            DateFormatPart::Field(field) => {
                let kind = field.kind;
                let width = field.width;
                let symbols = &field.symbols;
                if let Some(names) = &symbols.names {
                    let index = match kind
                        .symbol_group()
                        .expect("compiled names have an index group")
                    {
                        linguini_codegen::DateSymbolGroup::Month => usize::from(month - 1),
                        linguini_codegen::DateSymbolGroup::Quarter => usize::from((month - 1) / 3),
                        linguini_codegen::DateSymbolGroup::Weekday => usize::from(date.weekday),
                        linguini_codegen::DateSymbolGroup::Era => {
                            usize::from(plan.calendar_year.era(date.year, date.month, date.day))
                        }
                    };
                    output.push_str(names[index]);
                    continue;
                }
                let numeric = match kind {
                    Field::Year => {
                        let year = indian.map_or_else(
                            || plan.calendar_year.year(date.year, date.month, date.day),
                            |d| d.year(),
                        );
                        if year == 1 {
                            if let Some(first) = symbols.first_year {
                                output.push_str(first);
                                continue;
                            }
                        }
                        format_signed_field(year, width, true, locale)?
                    }
                    Field::ExtendedYear | Field::RelatedYear => {
                        let year = indian.map_or(i64::from(date.year), |d| {
                            if kind == Field::RelatedYear {
                                d.related_year()
                            } else {
                                d.year()
                            }
                        });
                        format_signed_field(year, width, false, locale)?
                    }
                    Field::WeekYear => {
                        let plan = plan
                            .week
                            .ok_or_else(|| super::missing_cldr_data("week rules", locale))?;
                        let year = indian.map_or_else(
                            || {
                                i64::from(date.year)
                                    + i64::from(plan.year_offset(month - 1, day, date.weekday))
                            },
                            |d| d.week(plan, date.weekday).0,
                        );
                        format_signed_field(year, width, true, locale)?
                    }
                    Field::LocalWeekday | Field::StandaloneWeekday => pad(
                        (date.weekday + field.weekday_shift.expect("compiled local weekday")) % 7
                            + 1,
                        width,
                    ),
                    Field::WeekOfYear | Field::WeekOfMonth => {
                        pad(week_number.expect("compiled week field"), width)
                    }
                    Field::Month | Field::StandaloneMonth => pad(month, width),
                    Field::Quarter | Field::StandaloneQuarter => pad((month - 1) / 3 + 1, width),
                    Field::Day => pad(day, width),
                    Field::DayOfYear => pad(
                        indian.map_or_else(
                            || linguini_codegen::gregorian_day_of_year(date.year, month - 1, day),
                            |d| d.ordinal(),
                        ),
                        width,
                    ),
                    Field::WeekdayInMonth => pad((day - 1) / 7 + 1, width),
                    Field::JulianDay => format_signed_field(
                        julian_day.expect("compiled Julian day field"),
                        width,
                        false,
                        locale,
                    )?,
                    Field::Hour23 => pad(date.hour, width),
                    Field::Hour11 => pad(date.hour % 12, width),
                    Field::Hour12 => pad(
                        if date.hour % 12 == 0 {
                            12
                        } else {
                            date.hour % 12
                        },
                        width,
                    ),
                    Field::Hour24 => pad(if date.hour == 0 { 24 } else { date.hour }, width),
                    Field::Minute => pad(date.minute, width),
                    Field::Second => pad(date.second, width),
                    Field::MillisecondOfDay => pad(
                        ((u32::from(date.hour) * 60 + u32::from(date.minute)) * 60
                            + u32::from(date.second))
                            * 1000
                            + u32::from(date.millisecond),
                        width,
                    ),
                    Field::FractionalSecond => {
                        let mut fraction = pad(date.millisecond, 3);
                        fraction.truncate(width);
                        if width > 3 {
                            fraction.push_str(&"0".repeat(width - 3));
                        }
                        fraction
                    }
                    Field::Era => {
                        output.push_str(
                            if plan.calendar_year.era(date.year, date.month, date.day) == 0 {
                                symbols.bc
                            } else {
                                symbols.ad
                            }
                            .ok_or_else(|| super::missing_cldr_data("era symbols", locale))?,
                        );
                        continue;
                    }
                    Field::DayPeriod | Field::FixedDayPeriod | Field::FlexibleDayPeriod => {
                        let period = field
                            .period
                            .and_then(|index| plan.periods.get(index))
                            .and_then(|plan| {
                                plan.exact
                                    .iter()
                                    .find(|period| exact_period && period.at == period_minute)
                                    .map(|period| period.value)
                                    .or_else(|| {
                                        plan.spans
                                            .iter()
                                            .find(|span| period_minute < span.before)
                                            .map(|span| span.value)
                                    })
                            })
                            .or(if date.hour < 12 {
                                symbols.am
                            } else {
                                symbols.pm
                            })
                            .ok_or_else(|| {
                                super::missing_cldr_data("day-period symbols", locale)
                            })?;
                        output.push_str(period);
                        continue;
                    }
                    Field::Weekday => {
                        return Err(super::missing_cldr_data("weekday symbols", locale))
                    }
                };
                append_localized_digits(&mut output, &numeric, &digits);
            }
        }
    }
    Ok(output)
}

fn pattern_error(error: impl std::fmt::Display) -> RenderError {
    RenderError::Unsupported {
        detail: error.to_string(),
    }
}

fn format_signed_field(
    value: i64,
    width: usize,
    truncate_two_digit_year: bool,
    locale: &str,
) -> Result<String, RenderError> {
    let magnitude = value.unsigned_abs();
    let mut text = pad(
        if truncate_two_digit_year && width == 2 {
            magnitude % 100
        } else {
            magnitude
        },
        width,
    );
    if value < 0 {
        let numbers = linguini_cldr::compiled_number_formatting(locale)
            .ok_or_else(|| super::missing_cldr_data("numeric date symbols", locale))?;
        text.insert_str(0, numbers.minus_sign);
    }
    Ok(text)
}

fn pad(value: impl std::fmt::Display, width: usize) -> String {
    format!("{value:0>width$}")
}

mod input;
use input::parse_date;

#[cfg(test)]
mod tests;

//! Native previews of ISO strings and numeric timestamps through the shared CLDR planner.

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
    let offset = week
        .as_ref()
        .map(|plan| plan.patterns[0].utc_offset)
        .or_else(|| ordinary.as_ref().map(|plan| plan.utc_offset))
        .expect("selected date plan");
    let date = match value {
        DateInput::Iso(value) => parse_date(value)?,
        DateInput::Timestamp(value) => input::parse_timestamp(value)?,
    }
    .with_offset(offset);
    let week_number = week.as_ref().map(|plan| {
        if plan.kind == linguini_codegen::WeekDateKind::Month {
            plan.week.month_week_number(date.day, date.weekday)
        } else {
            plan.week
                .week_number(date.year, date.month - 1, date.day, date.weekday)
        }
    });
    let plan = if let Some(week) = &week {
        let index = *week
            .selection
            .result_for_integer(u64::from(week_number.expect("week date")))
            .expect("Gregorian week is inside the compiled domain");
        &week.patterns[index]
    } else {
        ordinary.as_ref().expect("ordinary date plan")
    };
    let displayed_minutes = if plan.fields.contains(&'m') {
        date.minute
    } else {
        0
    };
    let exact_period = (!plan.fields.contains(&'s') || date.second == 0)
        && (!plan.fields.contains(&'S') || date.millisecond == 0);
    let period_minute = u16::from(date.hour) * 60 + u16::from(displayed_minutes);
    let digits = decimal_digit_symbols(dates.digits)
        .ok_or_else(|| super::missing_cldr_data("numeric date symbols", locale))?;
    let mut output = String::new();
    for part in &plan.parts {
        match part {
            DateFormatPart::Literal(value) => output.push_str(value),
            DateFormatPart::Field(field) => {
                let symbol = field.symbol;
                let width = field.width;
                let symbols = &field.symbols;
                if let Some(names) = &symbols.names {
                    let index = match symbol {
                        'M' | 'L' => usize::from(date.month - 1),
                        'Q' | 'q' => usize::from((date.month - 1) / 3),
                        'G' => usize::from(plan.calendar_year.era(date.year, date.month, date.day)),
                        _ => usize::from(date.weekday),
                    };
                    output.push_str(names[index]);
                    continue;
                }
                let numeric = match symbol {
                    'y' => {
                        let year = plan.calendar_year.year(date.year, date.month, date.day);
                        if year == 1 {
                            if let Some(first) = symbols.first_year {
                                output.push_str(first);
                                continue;
                            }
                        }
                        let magnitude = year.unsigned_abs();
                        let mut text = pad(
                            if width == 2 {
                                magnitude % 100
                            } else {
                                magnitude
                            },
                            width,
                        );
                        if year < 0 {
                            let numbers = linguini_cldr::compiled_number_formatting(locale)
                                .ok_or_else(|| {
                                    super::missing_cldr_data("numeric date symbols", locale)
                                })?;
                            text.insert_str(0, numbers.minus_sign);
                        }
                        text
                    }
                    'Y' => {
                        let plan = plan
                            .week
                            .ok_or_else(|| super::missing_cldr_data("week rules", locale))?;
                        let year = i64::from(date.year)
                            + i64::from(plan.year_offset(date.month - 1, date.day, date.weekday));
                        let magnitude = year.unsigned_abs();
                        let mut text = pad(
                            if width == 2 {
                                magnitude % 100
                            } else {
                                magnitude
                            },
                            width,
                        );
                        if year < 0 {
                            let numbers = linguini_cldr::compiled_number_formatting(locale)
                                .ok_or_else(|| {
                                    super::missing_cldr_data("numeric date symbols", locale)
                                })?;
                            text.insert_str(0, numbers.minus_sign);
                        }
                        text
                    }
                    'e' | 'c' => pad(
                        (date.weekday + field.weekday_shift.expect("compiled local weekday")) % 7
                            + 1,
                        width,
                    ),
                    'w' | 'W' => pad(week_number.expect("compiled week field"), width),
                    'M' | 'L' => pad(date.month, width),
                    'Q' | 'q' => pad((date.month - 1) / 3 + 1, width),
                    'd' => pad(date.day, width),
                    'F' => pad((date.day - 1) / 7 + 1, width),
                    'H' => pad(date.hour, width),
                    'K' => pad(date.hour % 12, width),
                    'h' => pad(
                        if date.hour % 12 == 0 {
                            12
                        } else {
                            date.hour % 12
                        },
                        width,
                    ),
                    'k' => pad(if date.hour == 0 { 24 } else { date.hour }, width),
                    'm' => pad(date.minute, width),
                    's' => pad(date.second, width),
                    'S' => {
                        let mut fraction = pad(date.millisecond, 3);
                        fraction.truncate(width);
                        if width > 3 {
                            fraction.push_str(&"0".repeat(width - 3));
                        }
                        fraction
                    }
                    'G' => {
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
                    'a' | 'b' | 'B' => {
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
                    _ => {
                        return Err(RenderError::Unsupported {
                            detail: format!("date field `{symbol}` cannot be previewed"),
                        })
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

fn pad(value: impl std::fmt::Display, width: usize) -> String {
    format!("{value:0>width$}")
}

mod input;
use input::parse_date;

#[cfg(test)]
mod tests;

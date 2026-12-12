//! Build-time CLDR date-pattern compilation for the supported solar-calendar fields and static time zones.

use crate::{DateFieldKind as Field, FormatterRequest};
use linguini_cldr::{DateFormatData, FormatWidths};
use linguini_core::formatting::{
    DateCalendar, DateFormat, DateOptions, DateStyle, FormatError, Formatter,
};
use linguini_core::UtcOffset;
use std::fmt;

mod append;
mod skeleton;
pub(crate) use append::week_pattern as append_week_pattern;
mod zone;
pub(crate) use zone::ResolvedZone;
pub use zone::{ZoneNameCycle, ZoneNameInterval, ZoneNameSchedule};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DatePatternPart {
    Literal(String),
    OffsetLiteral(Vec<(i32, String)>),
    ZoneName(Vec<ZoneNameInterval>),
    ZoneSchedule(ZoneNameSchedule),
    Field { kind: Field, width: usize },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DatePatternError {
    InvalidOptions {
        errors: Vec<FormatError>,
    },
    UnsupportedCalendar {
        locale: String,
        calendar: String,
    },
    MissingSkeleton {
        locale: String,
        calendar: String,
        skeleton: String,
    },
    UnclosedQuote {
        offset: usize,
    },
    UnsupportedField {
        symbol: char,
        width: usize,
        offset: usize,
    },
    MissingTimeZoneData {
        locale: String,
    },
    UnsupportedTimeZone {
        name: &'static str,
    },
    MissingWeekData {
        locale: String,
    },
}

impl fmt::Display for DatePatternError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidOptions { errors } => {
                for (index, error) in errors.iter().enumerate() {
                    if index != 0 {
                        f.write_str("; ")?;
                    }
                    f.write_str(&error.message)?;
                }
                Ok(())
            }
            Self::UnsupportedCalendar { locale, calendar } => write!(
                f,
                "unsupported or unavailable date calendar {calendar:?} in {locale:?}"
            ),
            Self::MissingSkeleton {
                locale,
                calendar,
                skeleton,
            } => write!(
                f,
                "no pinned {} date pattern for skeleton {skeleton:?} in {locale:?}",
                if calendar == "gregory" {
                    "Gregorian"
                } else {
                    calendar
                }
            ),
            Self::UnclosedQuote { offset } => {
                write!(f, "unclosed date-pattern quote at byte {offset}")
            }
            Self::UnsupportedField {
                symbol,
                width,
                offset,
            } => write!(
                f,
                "unsupported date field `{symbol}` with width {width} at byte {offset}"
            ),
            Self::MissingTimeZoneData { locale } => {
                write!(f, "missing pinned time-zone data for `{locale}`")
            }
            Self::UnsupportedTimeZone { name } => {
                write!(f, "unable to compile time-zone rules for `{name}`")
            }
            Self::MissingWeekData { locale } => {
                write!(f, "missing pinned week data for `{locale}`")
            }
        }
    }
}

impl std::error::Error for DatePatternError {}

/// Resolve a supported static calendar through the pinned CLDR locale fallback policy.
pub fn date_request_calendar(
    locale: &str,
    request: &FormatterRequest,
) -> Result<linguini_cldr::CalendarFormatData, DatePatternError> {
    let calendar = request_date_options(request)?.calendar;
    linguini_cldr::compiled_calendar_formatting(locale, calendar.as_str()).ok_or_else(|| {
        DatePatternError::UnsupportedCalendar {
            locale: locale.to_owned(),
            calendar: calendar.as_str().to_owned(),
        }
    })
}

/// Select CLDR styles/skeleton widths, composing separately matched date/time fields if needed.
pub fn date_request_pattern(
    dates: &DateFormatData,
    request: &FormatterRequest,
) -> Result<String, DatePatternError> {
    let calendar = date_request_calendar(dates.locale, request)?;
    pattern_for_calendar(dates, request, &calendar, dates.locale)
}

pub(crate) fn pattern_for_calendar(
    dates: &DateFormatData,
    request: &FormatterRequest,
    calendar: &linguini_cldr::CalendarFormatData,
    locale: &str,
) -> Result<String, DatePatternError> {
    let options = request_date_options(request)?;
    if let DateFormat::Skeleton(skeleton) = &options.format {
        return self::skeleton::pattern_for_locale(calendar, skeleton.as_str(), locale).ok_or_else(
            || DatePatternError::MissingSkeleton {
                locale: dates.locale.to_owned(),
                calendar: calendar.calendar.to_owned(),
                skeleton: skeleton.as_str().to_owned(),
            },
        );
    }
    let select = |widths: FormatWidths, style: DateStyle| match style {
        DateStyle::Full => widths.full,
        DateStyle::Long => widths.long,
        DateStyle::Medium => widths.medium,
        DateStyle::Short => widths.short,
    };
    let (date_formats, time_formats, date_time_formats) = if matches!(
        options.calendar,
        DateCalendar::Gregorian | DateCalendar::Iso8601
    ) {
        (
            dates.date_formats,
            dates.time_formats,
            dates.date_time_formats,
        )
    } else {
        (
            calendar.date_formats,
            calendar.time_formats,
            calendar.date_time_formats,
        )
    };
    Ok(match &options.format {
        DateFormat::Date(style) => select(date_formats, *style).to_owned(),
        DateFormat::Time(style) => select(time_formats, *style).to_owned(),
        DateFormat::DateTime { date, time } => compose_date_time_pattern(
            select(date_time_formats, *date),
            select(date_formats, *date),
            select(time_formats, *time),
        ),
        DateFormat::Skeleton(_) => unreachable!("skeleton resolved above"),
    })
}

/// Resolve only the composition's markers; inserted CLDR patterns remain opaque.
/// Preserve quoting for the subsequent date-pattern compiler.
fn compose_date_time_pattern(composition: &str, date: &str, time: &str) -> String {
    compose_pattern(composition, &[time, date])
}

fn compose_pattern(composition: &str, values: &[&str]) -> String {
    let mut output = String::with_capacity(
        composition.len() + values.iter().map(|value| value.len()).sum::<usize>(),
    );
    let mut copied = 0;
    for (offset, _) in composition.match_indices('{') {
        let remaining = &composition[offset..];
        let replacement = match remaining.as_bytes() {
            [b'{', index @ b'0'..=b'9', b'}', ..] => values.get(usize::from(index - b'0')).copied(),
            _ => None,
        };
        if let Some(replacement) = replacement {
            output.push_str(&composition[copied..offset]);
            output.push_str(replacement);
            copied = offset + 3;
        }
    }
    output.push_str(&composition[copied..]);
    output
}

/// Parse CLDR quoting and specialize UTC zones to literals before target emission.
/// Unsupported fields fail here instead of becoming a fabricated runtime value.
pub fn compile_date_pattern(
    locale: &str,
    pattern: &str,
) -> Result<Vec<DatePatternPart>, DatePatternError> {
    compile_pattern(
        locale,
        pattern,
        false,
        &ResolvedZone::fixed(UtcOffset::default()),
    )
}

#[cfg(test)]
pub(crate) fn compile_week_pattern(
    locale: &str,
    pattern: &str,
    offset: linguini_core::UtcOffset,
) -> Result<Vec<DatePatternPart>, DatePatternError> {
    compile_pattern(locale, pattern, true, &ResolvedZone::fixed(offset))
}

pub(crate) fn compile_pattern(
    locale: &str,
    pattern: &str,
    week_fields: bool,
    zone: &ResolvedZone,
) -> Result<Vec<DatePatternPart>, DatePatternError> {
    let mut parts = Vec::new();
    let mut literal = String::new();
    let mut quoted = None;
    let mut chars = pattern.char_indices().peekable();
    while let Some((offset, symbol)) = chars.next() {
        if symbol == '\'' {
            if chars.peek().is_some_and(|(_, next)| *next == '\'') {
                chars.next();
                literal.push('\'');
            } else if quoted.is_some() {
                quoted = None;
            } else {
                quoted = Some(offset);
            }
            continue;
        }
        if quoted.is_some() || !symbol.is_ascii_alphabetic() {
            literal.push(symbol);
            continue;
        }
        let mut width = 1;
        while chars.peek().is_some_and(|(_, next)| *next == symbol) {
            chars.next();
            width += 1;
        }
        let unsupported = || DatePatternError::UnsupportedField {
            symbol,
            width,
            offset,
        };
        let symbol = if symbol == 'V' {
            if let Some(label) = zone.location_label(locale, width) {
                literal.push_str(&label);
                continue;
            }
            // Generic location names fall back to the long localized GMT form.
            if width != 4 {
                return Err(unsupported());
            }
            'O'
        } else {
            symbol
        };
        if matches!(symbol, 'z' | 'v') {
            if let Some(part) = zone.display_name(locale, symbol, width)? {
                if let DatePatternPart::Literal(name) = part {
                    literal.push_str(&name);
                } else {
                    if !literal.is_empty() {
                        parts.push(DatePatternPart::Literal(std::mem::take(&mut literal)));
                    }
                    parts.push(part);
                }
                continue;
            }
        }
        if matches!(symbol, 'z' | 'v' | 'O' | 'Z' | 'X' | 'x') {
            let zone_offsets = zone.offsets.as_ref();
            let label =
                |seconds| zone::literal(locale, symbol, width, seconds, zone_offsets.is_none());
            if let Some(zone_offsets) = zone_offsets {
                let mut labels = std::collections::BTreeMap::new();
                for seconds in zone_offsets.offsets() {
                    if let std::collections::btree_map::Entry::Vacant(entry) = labels.entry(seconds)
                    {
                        entry.insert(label(seconds)?.ok_or_else(unsupported)?);
                    }
                }
                let first = labels.values().next().expect("zone has an initial offset");
                if labels.values().all(|label| label == first) {
                    literal.push_str(first);
                } else {
                    if !literal.is_empty() {
                        parts.push(DatePatternPart::Literal(std::mem::take(&mut literal)));
                    }
                    parts.push(DatePatternPart::OffsetLiteral(labels.into_iter().collect()));
                }
            } else {
                let value =
                    label(i32::from(zone.utc_offset.minutes()) * 60)?.ok_or_else(unsupported)?;
                literal.push_str(&value);
            }
            continue;
        }
        let kind = Field::from_symbol(symbol)
            .filter(|kind| kind.supports_width(width, week_fields))
            .ok_or_else(unsupported)?;
        if matches!(symbol, 'Y' | 'w' | 'W')
            && crate::GregorianWeekYearPlan::for_locale(locale).is_none()
        {
            return Err(DatePatternError::MissingWeekData {
                locale: locale.to_owned(),
            });
        }
        if !literal.is_empty() {
            parts.push(DatePatternPart::Literal(std::mem::take(&mut literal)));
        }
        parts.push(DatePatternPart::Field { kind, width });
    }
    if let Some(offset) = quoted {
        return Err(DatePatternError::UnclosedQuote { offset });
    }
    if !literal.is_empty() {
        parts.push(DatePatternPart::Literal(literal));
    }
    Ok(parts)
}

pub(crate) fn request_date_options(
    request: &FormatterRequest,
) -> Result<&DateOptions, DatePatternError> {
    match request.formatter().options() {
        Ok(Formatter::Date(options)) => Ok(options),
        Ok(Formatter::Number(_) | Formatter::Currency(_)) => {
            Err(DatePatternError::InvalidOptions {
                errors: vec![FormatError {
                    code: "IR031",
                    argument: None,
                    message: "expected a date formatter".into(),
                }],
            })
        }
        Err(errors) => Err(DatePatternError::InvalidOptions {
            errors: errors.to_owned(),
        }),
    }
}

#[cfg(test)]
pub(crate) fn compile_offset_pattern(
    locale: &str,
    pattern: &str,
    offset: linguini_core::UtcOffset,
) -> Result<Vec<DatePatternPart>, DatePatternError> {
    compile_pattern(locale, pattern, false, &ResolvedZone::fixed(offset))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn date_time_composition_keeps_inserted_patterns_opaque_and_quotes_intact() {
        let mut dates = linguini_cldr::compiled_date_formatting("en").unwrap();
        dates.date_formats.long = "'date {0}' y";
        dates.time_formats.short = "HH:mm 'time {1}'";
        let request = FormatterRequest::new(&linguini_ir::IrFormatter::new(
            linguini_ir::IrFormatterKind::Date,
            [("style", "long"), ("time_style", "short")]
                .into_iter()
                .map(|(name, value)| linguini_ir::IrFormatterArgument {
                    name: name.into(),
                    value: value.into(),
                })
                .collect(),
        ));
        for (composition, expected) in [
            (
                "{1} / {0} / {1}",
                "'date {0}' y / HH:mm 'time {1}' / 'date {0}' y",
            ),
            (
                "'o''clock' — {0}; {1}",
                "'o''clock' — HH:mm 'time {1}'; 'date {0}' y",
            ),
        ] {
            dates.date_time_formats.long = composition;
            let actual = date_request_pattern(&dates, &request).unwrap();
            assert_eq!(actual, expected, "{composition}");
            compile_date_pattern("en", &actual).unwrap();
        }
    }

    #[test]
    fn exact_skeleton_selection_keeps_locale_patterns_and_rejects_missing_ids() {
        let request = |skeleton: &str| {
            FormatterRequest::new(&linguini_ir::IrFormatter::new(
                linguini_ir::IrFormatterKind::Date,
                vec![linguini_ir::IrFormatterArgument {
                    name: "skeleton".to_owned(),
                    value: skeleton.to_owned(),
                }],
            ))
        };
        let mut checked = 0;
        let mut quarters = 0;
        let mut locales = std::collections::BTreeSet::new();
        for locale in linguini_cldr::locale_resolution_candidates() {
            let Some(dates) = linguini_cldr::compiled_date_formatting(locale) else {
                continue;
            };
            if !locales.insert(dates.locale) {
                continue;
            }
            let calendar =
                linguini_cldr::compiled_calendar_formatting(dates.locale, "gregory").unwrap();
            for &(skeleton, expected) in calendar.skeletons {
                assert_eq!(
                    self::skeleton::pattern(&calendar, skeleton).as_deref(),
                    Some(expected),
                    "{}: {skeleton}",
                    dates.locale
                );
                if skeleton.bytes().all(|byte| byte.is_ascii_alphabetic()) {
                    assert_eq!(
                        date_request_pattern(&dates, &request(skeleton)).unwrap(),
                        expected,
                        "{}: {skeleton}",
                        dates.locale
                    );
                } else {
                    assert!(
                        matches!(
                            date_request_pattern(&dates, &request(skeleton)),
                            Err(DatePatternError::InvalidOptions { .. })
                        ),
                        "{}: {skeleton}",
                        dates.locale
                    );
                }
                checked += 1;
                if skeleton.bytes().all(|byte| byte.is_ascii_alphabetic()) {
                    compile_date_pattern(dates.locale, expected)
                        .unwrap_or_else(|error| panic!("{}: {skeleton}: {error}", dates.locale));
                }
                quarters += usize::from(skeleton.contains('Q'));
            }
            assert!(matches!(
                date_request_pattern(&dates, &request("notASkeleton")),
                Err(DatePatternError::MissingSkeleton { .. })
            ));
        }
        assert_eq!(locales.len(), 765);
        assert!(
            quarters > 900,
            "insufficient quarter skeleton coverage: {quarters}"
        );
        assert!(
            checked > 10_000,
            "insufficient pinned skeleton coverage: {checked}"
        );
        let dates = linguini_cldr::compiled_date_formatting("en").unwrap();
        let mut arguments = request("yMMMd").formatter().arguments();
        arguments.push(linguini_ir::IrFormatterArgument {
            name: "style".to_owned(),
            value: "long".to_owned(),
        });
        let conflicting = FormatterRequest::new(&linguini_ir::IrFormatter::new(
            linguini_ir::IrFormatterKind::Date,
            arguments,
        ));
        assert!(
            matches!(date_request_pattern(&dates, &conflicting), Err(DatePatternError::InvalidOptions { errors }) if errors.iter().any(|error| error.message.contains("cannot be combined")))
        );
    }

    #[test]
    fn gregorian_styles_reachable_from_the_pinned_resolution_graph_compile() {
        let mut locales = std::collections::BTreeMap::new();
        for locale in linguini_cldr::locale_resolution_candidates() {
            if let Some(dates) = linguini_cldr::compiled_date_formatting(locale) {
                locales.insert(dates.locale, dates);
            }
        }
        assert_eq!(locales.len(), 765);
        for (locale, dates) in locales {
            let widths = |patterns: FormatWidths| {
                [
                    patterns.full,
                    patterns.long,
                    patterns.medium,
                    patterns.short,
                ]
            };
            for date in widths(dates.date_formats) {
                compile_date_pattern(locale, date)
                    .unwrap_or_else(|error| panic!("{locale}: {date:?}: {error}"));
                for time in widths(dates.time_formats) {
                    compile_date_pattern(locale, time)
                        .unwrap_or_else(|error| panic!("{locale}: {time:?}: {error}"));
                    for composition in widths(dates.date_time_formats) {
                        let pattern = compose_date_time_pattern(composition, date, time);
                        assert_eq!(
                            pattern,
                            composition.replace("{1}", date).replace("{0}", time),
                            "existing pinned composition changed in {locale}"
                        );
                        compile_date_pattern(locale, &pattern)
                            .unwrap_or_else(|error| panic!("{locale}: {pattern:?}: {error}"));
                    }
                }
            }
        }
    }

    #[test]
    fn quoting_offsets_and_zone_constants_are_compiled_without_target_syntax() {
        assert_eq!(
            compile_date_pattern("en", "'at' zzzz 'on' y '' 'z'"),
            Ok(vec![
                DatePatternPart::Literal("at Coordinated Universal Time on ".to_owned()),
                DatePatternPart::Field {
                    kind: Field::Year,
                    width: 1
                },
                DatePatternPart::Literal(" ' z".to_owned()),
            ])
        );
        assert_eq!(
            compile_date_pattern("!", "Y"),
            Err(DatePatternError::MissingWeekData { locale: "!".into() })
        );
        assert!(compile_date_pattern("en-GB", "Y YY YYYY").is_ok());
        assert_eq!(
            compile_date_pattern("en", "é QQQQQQ"),
            Err(DatePatternError::UnsupportedField {
                symbol: 'Q',
                width: 6,
                offset: 3
            })
        );
        assert_eq!(
            compile_date_pattern("en", "é 'open"),
            Err(DatePatternError::UnclosedQuote { offset: 3 })
        );
        for pattern in [
            "w", "W", "FF", "ccccccc", "eeeeeee", "MMMMMM", "zzzzz", "OO", "vv", "XXXXXX",
        ] {
            assert!(
                matches!(
                    compile_date_pattern("en", pattern),
                    Err(DatePatternError::UnsupportedField { .. })
                ),
                "{pattern}"
            );
        }
        assert_eq!(
            compile_date_pattern("ar", "O OOOO ZZZZZ X x xx xxx xxxx xxxxx"),
            Ok(vec![DatePatternPart::Literal(
                "غرينتش غرينتش Z Z +00 +0000 +00:00 +0000 +00:00".to_owned()
            )])
        );
    }
}

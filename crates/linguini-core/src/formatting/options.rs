//! Semantic options and the single source-language parsing boundary.

use super::{
    CurrencyCode, CurrencyDisplay, CurrencyStyle, CurrencyUsage, DateCalendar, DateSkeleton,
    DateStyle, DateZone, IanaZone, NumberStyle,
};
use crate::FormatterKind;
use std::collections::BTreeSet;

/// A fully validated formatter; target backends must handle every variant.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Formatter {
    /// Numeric notation and scale.
    Number(NumberOptions),
    /// Explicit currency and presentation policy.
    Currency(CurrencyOptions),
    /// Calendar, field selection, and static zone.
    Date(DateOptions),
}

/// Validated numeric options.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct NumberOptions {
    /// Selected notation and scale.
    pub style: NumberStyle,
}

/// Validated currency options; an explicit code is required.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CurrencyOptions {
    /// Canonical currency identifier.
    pub code: CurrencyCode,
    /// Prefer the pinned accounting pattern.
    pub accounting: bool,
    /// Currency marker policy.
    pub display: CurrencyDisplay,
    /// Currency notation and scaling.
    pub style: CurrencyStyle,
    /// Currency rounding policy.
    pub usage: CurrencyUsage,
}

/// Mutually exclusive date field selection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DateFormat {
    /// Date fields only.
    Date(DateStyle),
    /// Clock fields only.
    Time(DateStyle),
    /// Date and clock fields with locale composition.
    DateTime {
        /// Date presentation width.
        date: DateStyle,
        /// Clock presentation width.
        time: DateStyle,
    },
    /// Explicit field request, resolved against pinned locale data.
    Skeleton(DateSkeleton),
}

/// Validated date options; impossible style/skeleton combinations cannot be represented.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DateOptions {
    /// Requested calendar policy.
    pub calendar: DateCalendar,
    /// Output time zone used before field extraction.
    pub time_zone: DateZone,
    /// Requested fields or presentation widths.
    pub format: DateFormat,
}

impl Default for DateOptions {
    fn default() -> Self {
        Self {
            calendar: DateCalendar::default(),
            time_zone: DateZone::default(),
            format: DateFormat::Date(DateStyle::default()),
        }
    }
}

/// A known option in its formatter-specific domain.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum FormatterOption {
    /// Number notation and scale.
    NumberStyle,
    /// Explicit currency code.
    CurrencyCode,
    /// Accounting pattern preference.
    Accounting,
    /// Currency symbol/code selection.
    CurrencyDisplay,
    /// Currency notation.
    CurrencyStyle,
    /// Standard/cash rounding.
    CurrencyUsage,
    /// Date width.
    DateStyle,
    /// Clock width.
    TimeStyle,
    /// Explicit date fields.
    Skeleton,
    /// Calendar policy.
    Calendar,
    /// Output time zone.
    TimeZone,
}

impl FormatterOption {
    /// Options accepted by a source formatter, in documentation/completion order.
    pub fn for_kind(kind: &FormatterKind) -> &'static [Self] {
        match kind {
            FormatterKind::Number => &[Self::NumberStyle],
            FormatterKind::Currency => &[
                Self::CurrencyCode,
                Self::Accounting,
                Self::CurrencyDisplay,
                Self::CurrencyUsage,
                Self::CurrencyStyle,
            ],
            FormatterKind::Date => &[
                Self::DateStyle,
                Self::TimeStyle,
                Self::Skeleton,
                Self::Calendar,
                Self::TimeZone,
            ],
            FormatterKind::Unknown(_) => &[],
        }
    }

    /// Resolve a source option name within its formatter domain.
    pub fn parse(kind: &FormatterKind, name: &str) -> Option<Self> {
        Self::for_kind(kind)
            .iter()
            .copied()
            .find(|option| option.name() == name)
    }

    /// Source spelling used in diagnostics, completion, and serialization.
    pub const fn name(self) -> &'static str {
        match self {
            Self::NumberStyle | Self::CurrencyStyle | Self::DateStyle => "style",
            Self::CurrencyCode => "code",
            Self::Accounting => "accounting",
            Self::CurrencyDisplay => "display",
            Self::CurrencyUsage => "usage",
            Self::TimeStyle => "time_style",
            Self::Skeleton => "skeleton",
            Self::Calendar => "calendar",
            Self::TimeZone => "time_zone",
        }
    }

    /// Suggested source values; closed domains include every accepted spelling.
    pub const fn values(self) -> &'static [&'static str] {
        match self {
            Self::NumberStyle => NumberStyle::spellings(),
            Self::CurrencyDisplay => CurrencyDisplay::spellings(),
            Self::CurrencyUsage => CurrencyUsage::spellings(),
            Self::CurrencyStyle => CurrencyStyle::spellings(),
            Self::DateStyle | Self::TimeStyle => DateStyle::spellings(),
            Self::Calendar => DateCalendar::spellings(),
            Self::Accounting => &["true", "false"],
            Self::TimeZone => IanaZone::names(),
            Self::CurrencyCode | Self::Skeleton => &[],
        }
    }

    /// Human-readable value domain for diagnostics and editor hints.
    pub const fn expected(self) -> &'static str {
        match self {
            Self::NumberStyle => {
                "decimal, percent, permille, scientific, engineering, compactShort, or compactLong"
            }
            Self::CurrencyCode => "a three-letter currency code",
            Self::Accounting => "`true` or `false`",
            Self::CurrencyDisplay => "symbol, code, narrowSymbol, or name",
            Self::CurrencyUsage => "standard or cash",
            Self::CurrencyStyle => "standard or compactShort",
            Self::DateStyle | Self::TimeStyle => "full, long, medium, or short",
            Self::Skeleton => "a nonempty sequence of ASCII field letters",
            Self::Calendar => "gregory, gregorian, iso8601, buddhist, roc, japanese, or indian",
            Self::TimeZone => {
                "UTC, a signed HH:MM offset within -23:59..+23:59, or an IANA zone name"
            }
        }
    }
}

/// A source-option diagnostic retained by recovery IR.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormatError {
    /// Source argument index, or `None` for a whole-annotation constraint.
    pub argument: Option<usize>,
    /// Stable IR diagnostic code.
    pub code: &'static str,
    /// Source-facing diagnostic description.
    pub message: String,
}

impl Formatter {
    /// Parse once at source lowering. Invalid options never become semantic defaults.
    pub fn parse<'a>(
        kind: &FormatterKind,
        arguments: impl IntoIterator<Item = (&'a str, &'a str)>,
    ) -> Result<Self, Vec<FormatError>> {
        let mut errors = Vec::new();
        let mut error = |code, message, argument| {
            errors.push(FormatError {
                code,
                message,
                argument,
            })
        };
        if let FormatterKind::Unknown(name) = kind {
            return Err(vec![FormatError {
                code: "IR028",
                argument: None,
                message: format!("unknown formatter `{name}`"),
            }]);
        }
        let mut number = NumberOptions::default();
        let mut code = None;
        let mut accounting = false;
        let mut display = CurrencyDisplay::default();
        let mut currency_style = CurrencyStyle::default();
        let mut usage = CurrencyUsage::default();
        let mut date = DateOptions::default();
        let (mut style, mut time_style, mut skeleton) = (None, None, None);
        let mut names = BTreeSet::new();
        for (index, (name, value)) in arguments.into_iter().enumerate() {
            if !names.insert(name) {
                error(
                    "IR029",
                    format!("duplicate formatter option `{name}`"),
                    Some(index),
                );
            }
            let Some(option) = FormatterOption::parse(kind, name) else {
                error(
                    "IR030",
                    format!(
                        "formatter `{}` does not support option `{name}`",
                        kind.as_str()
                    ),
                    Some(index),
                );
                continue;
            };
            let valid = match option {
                FormatterOption::NumberStyle => NumberStyle::parse(value)
                    .map(|value| number.style = value)
                    .is_some(),
                FormatterOption::CurrencyCode => {
                    code = CurrencyCode::parse(value);
                    code.is_some()
                }
                FormatterOption::Accounting => match value {
                    "true" => {
                        accounting = true;
                        true
                    }
                    "false" => {
                        accounting = false;
                        true
                    }
                    _ => false,
                },
                FormatterOption::CurrencyDisplay => CurrencyDisplay::parse(value)
                    .map(|value| display = value)
                    .is_some(),
                FormatterOption::CurrencyStyle => CurrencyStyle::parse(value)
                    .map(|value| currency_style = value)
                    .is_some(),
                FormatterOption::CurrencyUsage => CurrencyUsage::parse(value)
                    .map(|value| usage = value)
                    .is_some(),
                FormatterOption::DateStyle => {
                    style = DateStyle::parse(value);
                    style.is_some()
                }
                FormatterOption::TimeStyle => {
                    time_style = DateStyle::parse(value);
                    time_style.is_some()
                }
                FormatterOption::Skeleton => {
                    skeleton = DateSkeleton::parse(value);
                    skeleton.is_some()
                }
                FormatterOption::Calendar => DateCalendar::parse(value)
                    .map(|value| date.calendar = value)
                    .is_some(),
                FormatterOption::TimeZone => DateZone::parse(value)
                    .map(|value| date.time_zone = value)
                    .is_some(),
            };
            if !valid {
                error(
                    "IR031",
                    format!(
                        "{} formatter option `{name}` must be {}",
                        kind.as_str(),
                        option.expected()
                    ),
                    Some(index),
                );
            }
        }
        if kind == &FormatterKind::Date
            && names.contains("skeleton")
            && (names.contains("style") || names.contains("time_style"))
        {
            error(
                "IR031",
                "date formatter option `skeleton` cannot be combined with `style` or `time_style`"
                    .into(),
                None,
            );
        }
        if currency_style == CurrencyStyle::CompactShort {
            if usage == CurrencyUsage::Cash {
                error(
                    "IR031",
                    "compact currency cannot be combined with `usage = cash`".into(),
                    None,
                );
            }
            if display == CurrencyDisplay::Name {
                error(
                    "IR031",
                    "compact currency requires a symbol, narrow symbol, or code".into(),
                    None,
                );
            }
        }
        if kind == &FormatterKind::Currency && !names.contains("code") {
            error(
                "IR031",
                "currency formatter requires option `code`".into(),
                None,
            );
        }
        if !errors.is_empty() {
            return Err(errors);
        }
        date.format = match (skeleton, style, time_style) {
            (Some(value), None, None) => DateFormat::Skeleton(value),
            (None, Some(date), Some(time)) => DateFormat::DateTime { date, time },
            (None, None, Some(time)) => DateFormat::Time(time),
            (None, style, None) => DateFormat::Date(style.unwrap_or_default()),
            _ => unreachable!("conflicting date selection has diagnostics"),
        };
        Ok(match kind {
            FormatterKind::Number => Self::Number(number),
            FormatterKind::Currency => Self::Currency(CurrencyOptions {
                code: code.expect("required validated code"),
                accounting,
                style: currency_style,
                display,
                usage,
            }),
            FormatterKind::Date => Self::Date(date),
            FormatterKind::Unknown(_) => unreachable!("unknown formatter has diagnostics"),
        })
    }

    /// Source formatter identity, without parsing text.
    pub const fn kind(&self) -> FormatterKind {
        match self {
            Self::Number(_) => FormatterKind::Number,
            Self::Currency(_) => FormatterKind::Currency,
            Self::Date(_) => FormatterKind::Date,
        }
    }

    /// Serialize non-default options for stable bindings and human-readable diagnostics.
    /// Consumers must use the typed variants to select behavior.
    pub fn arguments(&self) -> Vec<(String, String)> {
        let mut result = Vec::new();
        let mut add = |name: &str, value: &str| result.push((name.to_owned(), value.to_owned()));
        match self {
            Self::Number(options) => {
                if options.style != NumberStyle::Decimal {
                    add("style", options.style.as_str());
                }
            }
            Self::Currency(options) => {
                add("code", options.code.as_str());
                if options.accounting {
                    add("accounting", "true");
                }
                if options.display != CurrencyDisplay::Symbol {
                    add("display", options.display.as_str());
                }
                if options.style != CurrencyStyle::Standard {
                    add("style", options.style.as_str());
                }
                if options.usage != CurrencyUsage::Standard {
                    add("usage", options.usage.as_str());
                }
            }
            Self::Date(options) => {
                if options.calendar != DateCalendar::Gregorian {
                    add("calendar", options.calendar.as_str());
                }
                match options.time_zone {
                    DateZone::Fixed(offset) if offset.minutes() != 0 => {
                        let minutes = offset.minutes();
                        add(
                            "time_zone",
                            &format!(
                                "{}{:02}:{:02}",
                                if minutes < 0 { "-" } else { "+" },
                                minutes.abs() / 60,
                                minutes.abs() % 60
                            ),
                        );
                    }
                    DateZone::Fixed(_) => {}
                    DateZone::Named(zone) => add("time_zone", zone.name()),
                }
                match &options.format {
                    DateFormat::Date(style) => {
                        if *style != DateStyle::Medium {
                            add("style", style.as_str());
                        }
                    }
                    DateFormat::Time(style) => add("time_style", style.as_str()),
                    DateFormat::DateTime { date, time } => {
                        add("style", date.as_str());
                        add("time_style", time.as_str());
                    }
                    DateFormat::Skeleton(skeleton) => add("skeleton", skeleton.as_str()),
                }
            }
        }
        result.sort();
        result
    }
}

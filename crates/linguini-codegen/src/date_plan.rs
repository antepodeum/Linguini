//! Resolve selected date fields, symbols, and shared day periods before target emission.

use crate::DateFieldKind as Field;

use std::collections::BTreeSet;

use linguini_cldr::CalendarFormatData;
use linguini_core::formatting::DateZone;
use linguini_core::UtcOffset;

use crate::{
    can_localize_date_result, date_field_symbols, day_period_plan, DateFieldSymbols,
    DatePatternError, DatePatternPart, DayPeriodPlan, ZoneOffsetPlan,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DatePlanError {
    Pattern(DatePatternError),
    MissingFieldSymbols {
        locale: String,
        kind: Field,
        width: usize,
    },
}

impl std::fmt::Display for DatePlanError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Pattern(error) => write!(f, "{error}"),
            Self::MissingFieldSymbols {
                locale,
                kind,
                width,
            } => {
                write!(
                    f,
                    "missing pinned date symbols for `{kind}` with width {width} in `{locale}`"
                )
            }
        }
    }
}

impl std::error::Error for DatePlanError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Pattern(error) => Some(error),
            Self::MissingFieldSymbols { .. } => None,
        }
    }
}

impl From<DatePatternError> for DatePlanError {
    fn from(error: DatePatternError) -> Self {
        Self::Pattern(error)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DateFieldPlan {
    pub kind: Field,
    pub width: usize,
    pub symbols: DateFieldSymbols,
    /// Build-selected weekday rotation for numeric local weekdays; Sunday is zero.
    pub weekday_shift: Option<u8>,
    /// Index into the containing pattern's deduplicated day-period plans.
    pub period: Option<usize>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DateFormatPart {
    Literal(String),
    OffsetLiteral(Vec<(i32, String)>),
    ZoneName(Vec<crate::ZoneNameInterval>),
    ZoneSchedule(crate::ZoneNameSchedule),
    Field(DateFieldPlan),
}

/// Retained date fields whose value changes under the selected UTC offset.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DateOffsetFields {
    /// Calendar year, month, or day (including fields computed from them).
    pub civil: bool,
    /// Weekday, including week rules that use both a date and a weekday.
    pub weekday: bool,
    /// Displayed hour or day-period selection.
    pub hour: bool,
    /// Displayed minute affected by a fractional-hour offset.
    pub minute: bool,
    /// Displayed second affected by a sub-minute historical offset.
    pub second: bool,
}

/// Selected symbol values and semantic field demand, without target bindings or syntax.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DatePatternPlan {
    /// Effective calendar arithmetic. Fields with identical arithmetic share a plan.
    /// Selected calendar symbols and constant era literals are already resolved.
    pub calendar_year: crate::CalendarYearPlan,
    /// Offset needed by retained fields; zero when those fields are offset-independent.
    /// Zone labels have already become literal parts.
    pub utc_offset: linguini_core::UtcOffset,
    /// Effective offsets for the retained fields. Partial clocks can omit whole hours or minutes.
    pub zone_offsets: Option<ZoneOffsetPlan>,
    /// Selected week rules, present only for `Y`, `w`, or `W` fields.
    pub week: Option<crate::GregorianWeekYearPlan>,
    pub parts: Vec<DateFormatPart>,
    pub periods: Vec<DayPeriodPlan>,
    pub fields: BTreeSet<Field>,
    pub can_localize_whole_result: bool,
}

/// Shared field evaluation around one literal choice. Variants must differ only in text;
/// fields keep their original order, and digit-localization proofs include every alternative.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DateLiteralChoice {
    pub prefix: Vec<DateFormatPart>,
    pub values: Vec<String>,
    pub suffix: Vec<DateFormatPart>,
    pub can_localize_whole_result: bool,
}

impl DateLiteralChoice {
    pub fn for_patterns(patterns: &[DatePatternPlan]) -> Option<Self> {
        let first = patterns.first()?;
        if patterns.len() < 2
            || patterns.iter().all(|pattern| pattern.parts == first.parts)
            || patterns.iter().any(|pattern| {
                pattern.periods != first.periods
                    || pattern.calendar_year != first.calendar_year
                    || pattern.week != first.week
                    || pattern.utc_offset != first.utc_offset
                    || pattern.zone_offsets != first.zone_offsets
            })
        {
            return None;
        }
        let shortest = patterns.iter().map(|pattern| pattern.parts.len()).min()?;
        let prefix = (0..shortest)
            .take_while(|&index| {
                patterns
                    .iter()
                    .all(|pattern| pattern.parts[index] == first.parts[index])
            })
            .count();
        let suffix = (0..shortest - prefix)
            .take_while(|&index| {
                patterns.iter().all(|pattern| {
                    pattern.parts[pattern.parts.len() - 1 - index]
                        == first.parts[first.parts.len() - 1 - index]
                })
            })
            .count();
        let mut values = Vec::with_capacity(patterns.len());
        for pattern in patterns {
            let mut value = String::new();
            for part in &pattern.parts[prefix..pattern.parts.len() - suffix] {
                match part {
                    DateFormatPart::Literal(text) => value.push_str(text),
                    DateFormatPart::Field(_)
                    | DateFormatPart::OffsetLiteral(_)
                    | DateFormatPart::ZoneName(_)
                    | DateFormatPart::ZoneSchedule(_) => return None,
                }
            }
            values.push(value);
        }
        Some(Self {
            prefix: first.parts[..prefix].to_vec(),
            values,
            suffix: first.parts[first.parts.len() - suffix..].to_vec(),
            can_localize_whole_result: patterns
                .iter()
                .all(|pattern| pattern.can_localize_whole_result),
        })
    }
}

impl DatePatternPlan {
    /// Resolve static calendar/pattern selection and field semantics together.
    pub fn for_request(
        locale: &str,
        dates: &linguini_cldr::DateFormatData,
        request: &crate::FormatterRequest,
    ) -> Result<Self, DatePlanError> {
        let calendar = crate::date_request_calendar(dates.locale, request)?;
        let pattern = crate::date_pattern::pattern_for_calendar(dates, request, &calendar, locale)?;
        Self::with_zone(
            locale,
            &pattern,
            &calendar,
            crate::date_pattern::request_date_options(request)?.time_zone,
            false,
        )
    }

    pub fn new(
        locale: &str,
        pattern: &str,
        calendar: &CalendarFormatData,
    ) -> Result<Self, DatePlanError> {
        Self::with_utc_offset(
            locale,
            pattern,
            calendar,
            linguini_core::UtcOffset::default(),
        )
    }

    /// Compile a pattern for a validated fixed offset, including localized zone literals.
    pub fn with_utc_offset(
        locale: &str,
        pattern: &str,
        calendar: &CalendarFormatData,
        utc_offset: UtcOffset,
    ) -> Result<Self, DatePlanError> {
        Self::with_zone(
            locale,
            pattern,
            calendar,
            DateZone::Fixed(utc_offset),
            false,
        )
    }

    fn with_zone(
        locale: &str,
        pattern: &str,
        calendar: &CalendarFormatData,
        zone: DateZone,
        week_fields: bool,
    ) -> Result<Self, DatePlanError> {
        let zone = crate::date_pattern::ResolvedZone::new(zone)?;
        let mut plan = Self::from_parts(
            locale,
            crate::date_pattern::compile_pattern(locale, pattern, week_fields, &zone)?,
            calendar,
            zone.utc_offset,
            zone.offsets,
        )?;
        plan.specialize_offsets();
        Ok(plan)
    }

    fn specialize_offsets(&mut self) {
        if self.fields.contains(&Field::JulianDay)
            || self.parts.iter().any(|part| match part {
                DateFormatPart::OffsetLiteral(_) => true,
                DateFormatPart::ZoneName(intervals) => {
                    intervals.iter().any(|interval| interval.labels().len() > 1)
                }
                DateFormatPart::Field(_)
                | DateFormatPart::Literal(_)
                | DateFormatPart::ZoneSchedule(_) => false,
            })
        {
            return;
        }
        let fields = self.offset_fields();
        if fields == DateOffsetFields::default() {
            self.utc_offset = UtcOffset::default();
            self.zone_offsets = None;
        } else if !fields.civil && !fields.weekday && !fields.hour {
            let Some(zone) = &mut self.zone_offsets else {
                return;
            };
            zone.retain_clock_remainder(if fields.minute { 3600 } else { 60 });
            if let Some(offset) = zone.fixed_offset() {
                self.utc_offset = offset;
                self.zone_offsets = None;
            }
        }
    }

    /// Whether retained clock/day-period fields need the hour before offset carry.
    /// Calendar rollover can separately require the hour even for a date-only pattern.
    pub fn clock_uses_hour(&self) -> bool {
        self.local_fields().hour
    }

    /// Which retained values must be shifted from UTC for this pattern.
    pub fn offset_fields(&self) -> DateOffsetFields {
        if let Some(zone) = &self.zone_offsets {
            let mut fields = self.local_fields();
            fields.minute &= zone.offsets().any(|seconds| seconds % 3600 != 0);
            fields.second &= zone.offsets().any(|seconds| seconds % 60 != 0);
            return fields;
        }
        let minutes = self.utc_offset.minutes();
        if minutes == 0 {
            return DateOffsetFields::default();
        }
        let mut fields = self.local_fields();
        fields.minute &= minutes % 60 != 0;
        fields.second = false;
        fields
    }

    fn local_fields(&self) -> DateOffsetFields {
        let mut fields = DateOffsetFields::default();
        for part in &self.parts {
            let DateFormatPart::Field(field) = part else {
                continue;
            };
            match field.kind {
                Field::Year
                | Field::ExtendedYear
                | Field::RelatedYear
                | Field::Month
                | Field::StandaloneMonth
                | Field::Quarter
                | Field::StandaloneQuarter
                | Field::Day
                | Field::DayOfYear
                | Field::WeekdayInMonth
                | Field::Era => fields.civil = true,
                Field::Weekday | Field::LocalWeekday | Field::StandaloneWeekday => {
                    fields.weekday = true
                }
                Field::WeekYear | Field::WeekOfYear | Field::WeekOfMonth => {
                    fields.civil = true;
                    fields.weekday = true;
                }
                Field::Hour23 | Field::Hour12 | Field::Hour11 | Field::Hour24 => fields.hour = true,
                Field::DayPeriod | Field::FixedDayPeriod | Field::FlexibleDayPeriod => {
                    fields.hour |= field.period.is_none_or(|index| {
                        let period = &self.periods[index];
                        !period.exact.is_empty() || period.spans.len() > 1
                    });
                }
                Field::MillisecondOfDay => {
                    fields.hour = true;
                    fields.minute = true;
                    fields.second = true;
                }
                Field::Minute => fields.minute = true,
                Field::Second => fields.second = true,
                Field::FractionalSecond | Field::JulianDay => {}
            }
        }
        fields
    }

    pub(crate) fn for_week(
        locale: &str,
        pattern: &str,
        calendar: &CalendarFormatData,
        zone: DateZone,
    ) -> Result<Self, DatePlanError> {
        Self::with_zone(locale, pattern, calendar, zone, true)
    }

    fn from_parts(
        locale: &str,
        parsed: Vec<DatePatternPart>,
        calendar: &CalendarFormatData,
        utc_offset: linguini_core::UtcOffset,
        zone_offsets: Option<ZoneOffsetPlan>,
    ) -> Result<Self, DatePlanError> {
        let calendar_kind = linguini_core::formatting::DateCalendar::parse(calendar.calendar)
            .ok_or_else(|| DatePatternError::UnsupportedCalendar {
                locale: locale.to_owned(),
                calendar: calendar.calendar.to_owned(),
            })?;
        let calendar_year = crate::CalendarYearPlan::for_calendar(calendar_kind);
        // CLDR's Japanese year override also applies to matched non-numeric
        // patterns containing the Han year marker, as in ICU SimpleDateFormat.
        let japanese_year = !calendar.japanese_year_patterns.is_empty()
            && parsed
                .iter()
                .any(|part| matches!(part, DatePatternPart::Literal(text) if text.contains('年')));
        let mut parts = Vec::with_capacity(parsed.len());
        let mut periods = Vec::new();
        let mut fields = BTreeSet::new();
        let mut textual_symbols = Vec::new();
        for part in &parsed {
            let (mut kind, mut width) = match part {
                DatePatternPart::Literal(value) => {
                    append_literal(&mut parts, value);
                    continue;
                }
                DatePatternPart::OffsetLiteral(labels) => {
                    parts.push(DateFormatPart::OffsetLiteral(labels.clone()));
                    continue;
                }
                DatePatternPart::ZoneName(intervals) => {
                    parts.push(DateFormatPart::ZoneName(intervals.clone()));
                    continue;
                }
                DatePatternPart::ZoneSchedule(schedule) => {
                    parts.push(DateFormatPart::ZoneSchedule(schedule.clone()));
                    continue;
                }
                DatePatternPart::Field { kind, width } => (*kind, *width),
            };
            let weekday_shift =
                if matches!(kind, Field::LocalWeekday | Field::StandaloneWeekday) && width <= 2 {
                    // Stand-alone c/cc never pads. Canonicalize equivalent numeric field bodies.
                    if kind == Field::StandaloneWeekday {
                        width = 1;
                        kind = Field::LocalWeekday;
                    }
                    Some(
                        crate::GregorianWeekYearPlan::for_calendar(locale, calendar_kind)
                            .ok_or_else(|| DatePatternError::MissingWeekData {
                                locale: locale.to_owned(),
                            })?
                            .weekday_shift,
                    )
                } else {
                    None
                };
            let mut symbols = date_field_symbols(calendar, kind, width).ok_or_else(|| {
                DatePlanError::MissingFieldSymbols {
                    locale: locale.to_owned(),
                    kind,
                    width,
                }
            })?;
            if kind == Field::Year && japanese_year {
                symbols.first_year = Some("元");
                // Algorithmic jpanyear ignores numeric padding/truncation widths.
                width = 1;
            }
            textual_symbols.extend(
                [
                    symbols.am,
                    symbols.pm,
                    symbols.ad,
                    symbols.bc,
                    symbols.first_year,
                ]
                .into_iter()
                .flatten(),
            );
            if kind == Field::Era && calendar_year.single_era() {
                append_literal(&mut parts, symbols.ad.expect("validated constant era"));
                continue;
            }
            fields.insert(kind);
            if let Some(names) = &symbols.names {
                textual_symbols.extend(names.iter().copied());
            }
            let period = day_period_plan(calendar, kind, width).map(|plan| {
                if let Some(index) = periods.iter().position(|existing| existing == &plan) {
                    return index;
                }
                textual_symbols.extend(plan.spans.iter().map(|span| span.value));
                textual_symbols.extend(plan.exact.iter().map(|period| period.value));
                periods.push(plan);
                periods.len() - 1
            });
            parts.push(DateFormatPart::Field(DateFieldPlan {
                kind,
                width,
                symbols,
                weekday_shift,
                period,
            }));
        }
        let week = if fields.iter().any(|field| {
            matches!(
                field,
                Field::WeekYear | Field::WeekOfYear | Field::WeekOfMonth
            )
        }) {
            Some(
                crate::GregorianWeekYearPlan::for_calendar(locale, calendar_kind).ok_or_else(
                    || DatePatternError::MissingWeekData {
                        locale: locale.to_owned(),
                    },
                )?,
            )
        } else {
            None
        };
        let signed_number = fields.contains(&Field::WeekYear)
            || fields.contains(&Field::ExtendedYear)
            || fields.contains(&Field::RelatedYear)
            || fields.contains(&Field::JulianDay)
            || (calendar_year.signed_year() && fields.contains(&Field::Year));
        let numbers = signed_number
            .then(|| linguini_cldr::compiled_number_formatting(locale))
            .flatten();
        if let Some(numbers) = numbers {
            textual_symbols.push(numbers.minus_sign);
        }
        let mut plan = Self {
            calendar_year,
            utc_offset,
            zone_offsets,
            week,
            can_localize_whole_result: (!signed_number || numbers.is_some())
                && can_localize_date_result(&parsed, textual_symbols),
            parts,
            periods,
            fields,
        };
        // Constant eras have already folded. Only the Indian calendar changes
        // civil fields beyond years and eras.
        let uses_calendar = match calendar_year {
            crate::CalendarYearPlan::Indian => plan.local_fields().civil,
            crate::CalendarYearPlan::Linear { .. } | crate::CalendarYearPlan::Japanese => {
                plan.fields.contains(&Field::Year) || plan.fields.contains(&Field::Era)
            }
        };
        if !uses_calendar {
            plan.calendar_year = crate::CalendarYearPlan::for_calendar(
                linguini_core::formatting::DateCalendar::Gregorian,
            );
        }
        Ok(plan)
    }
}

fn append_literal(parts: &mut Vec<DateFormatPart>, value: &str) {
    if value.is_empty() {
        return;
    }
    if let Some(DateFormatPart::Literal(previous)) = parts.last_mut() {
        previous.push_str(value);
    } else {
        parts.push(DateFormatPart::Literal(value.to_owned()));
    }
}

#[cfg(test)]
mod tests;

//! Resolve numeric week fields and plural-dependent Gregorian wording during compilation.

use crate::{
    DateFieldKind, DatePatternError, DatePatternPlan, DatePlanError, GregorianWeekYearPlan,
    IntegerPluralPlan,
};
use linguini_cldr::{CalendarFormatData, PluralRules};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WeekDateKind {
    Year,
    Month,
}

impl WeekDateKind {
    fn domain(self, week: GregorianWeekYearPlan) -> (u64, u64) {
        match self {
            Self::Year => (1, 53),
            Self::Month => (
                u64::from(week.anchor_offset == 6),
                u64::from((30 + week.anchor_offset) / 7 + 1),
            ),
        }
    }
}

/// Numeric week fields or exact `yw`/`MMMMW` families, specialized to reachable week numbers.
/// Patterns and predicates contain only live outcomes; backends need no CLDR pattern interpreter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WeekDatePlan {
    pub kind: WeekDateKind,
    pub week: GregorianWeekYearPlan,
    pub patterns: Vec<DatePatternPlan>,
    pub selection: IntegerPluralPlan<usize>,
}

impl WeekDatePlan {
    fn numeric(kind: WeekDateKind, week: GregorianWeekYearPlan, pattern: DatePatternPlan) -> Self {
        let (minimum, maximum) = kind.domain(week);
        Self {
            kind,
            week,
            patterns: vec![pattern],
            selection: IntegerPluralPlan {
                minimum,
                maximum,
                branches: Vec::new(),
                fallback: 0,
            },
        }
    }

    /// Resolve category variants with `other` fallback, sharing semantically equal patterns.
    /// An incomplete or invalid family reports the unavailable `yw` request.
    pub fn new(
        locale: &str,
        calendar: &CalendarFormatData,
        rules: &PluralRules,
    ) -> Result<Self, DatePlanError> {
        Self::for_skeleton(locale, calendar, rules, "yw")
    }

    /// Resolve a numeric field (`w`/`ww`/`W`) or exact `yw`/`MMMMW` wording family. Month-week
    /// bounds follow minimum days: week zero is impossible for one-day first weeks,
    /// and week six is impossible when the first week requires three or more days.
    pub fn for_skeleton(
        locale: &str,
        calendar: &CalendarFormatData,
        rules: &PluralRules,
        skeleton: &str,
    ) -> Result<Self, DatePlanError> {
        Self::compile(
            locale,
            calendar,
            Some(rules),
            skeleton,
            linguini_core::UtcOffset::default(),
        )
    }

    fn compile(
        locale: &str,
        calendar: &CalendarFormatData,
        rules: Option<&PluralRules>,
        skeleton: &str,
        utc_offset: linguini_core::UtcOffset,
    ) -> Result<Self, DatePlanError> {
        let missing = || {
            DatePlanError::Pattern(DatePatternError::MissingSkeleton {
                locale: locale.to_owned(),
                calendar: calendar.calendar.to_owned(),
                skeleton: skeleton.to_owned(),
            })
        };
        let kind = match skeleton {
            "w" | "ww" | "yw" => WeekDateKind::Year,
            "W" | "MMMMW" => WeekDateKind::Month,
            _ => return Err(missing()),
        };
        let numeric = matches!(skeleton, "w" | "ww" | "W");
        let week = GregorianWeekYearPlan::for_calendar(
            locale,
            linguini_core::formatting::DateCalendar::parse(calendar.calendar).ok_or_else(|| {
                DatePlanError::Pattern(DatePatternError::UnsupportedCalendar {
                    locale: locale.to_owned(),
                    calendar: calendar.calendar.to_owned(),
                })
            })?,
        )
        .ok_or_else(|| {
            DatePlanError::Pattern(DatePatternError::MissingWeekData {
                locale: locale.to_owned(),
            })
        })?;
        let lookup = |name: &str| {
            calendar
                .skeletons
                .iter()
                .find(|(candidate, _)| *candidate == name)
                .map(|(_, pattern)| *pattern)
        };
        if numeric {
            let pattern = DatePatternPlan::for_week(
                locale,
                lookup(skeleton).unwrap_or(skeleton),
                calendar,
                utc_offset,
            )?;
            return Ok(Self::numeric(kind, week, pattern));
        }
        let (minimum, maximum) = kind.domain(week);
        let fallback = lookup(&format!("{skeleton}-count-other"))
            .or_else(|| lookup(skeleton))
            .map(str::to_owned)
            .or_else(|| crate::date_pattern::append_week_pattern(calendar, skeleton))
            .ok_or_else(missing)?;
        let Some(rules) = rules else {
            // Cardinal data cannot affect a family whose compiled variants are equal.
            // Prove that equality rather than selecting an assumed default category.
            let pattern = DatePatternPlan::for_week(locale, &fallback, calendar, utc_offset)?;
            let prefix = format!("{skeleton}-count-");
            for &(name, source) in calendar.skeletons {
                if name.starts_with(&prefix)
                    && source != fallback
                    && DatePatternPlan::for_week(locale, source, calendar, utc_offset)? != pattern
                {
                    return Err(missing());
                }
            }
            return Ok(Self {
                kind,
                week,
                patterns: vec![pattern],
                selection: IntegerPluralPlan {
                    minimum,
                    maximum,
                    branches: Vec::new(),
                    fallback: 0,
                },
            });
        };
        let mut patterns = Vec::new();
        let mut outcomes = BTreeMap::new();
        for category in rules
            .categories
            .iter()
            .map(|category| category.category.as_str())
            .chain(std::iter::once("other"))
        {
            if outcomes.contains_key(category) {
                continue;
            }
            let source = lookup(&format!("{skeleton}-count-{category}")).unwrap_or(&fallback);
            let pattern = DatePatternPlan::for_week(locale, source, calendar, utc_offset)?;
            let index = patterns
                .iter()
                .position(|existing| existing == &pattern)
                .unwrap_or_else(|| {
                    patterns.push(pattern);
                    patterns.len() - 1
                });
            outcomes.insert(category, index);
        }
        let mut selection =
            IntegerPluralPlan::for_rules(rules, minimum, maximum, |category| outcomes[category])
                .ok_or_else(missing)?;
        let mut live = selection
            .branches
            .iter()
            .map(|branch| branch.result)
            .chain(std::iter::once(selection.fallback))
            .collect::<Vec<_>>();
        live.sort_unstable();
        live.dedup();
        let mut retained = Vec::with_capacity(live.len());
        for (index, pattern) in patterns.into_iter().enumerate() {
            if live.binary_search(&index).is_ok() {
                retained.push(pattern);
            }
        }
        for branch in &mut selection.branches {
            branch.result = live
                .binary_search(&branch.result)
                .expect("live week pattern");
        }
        selection.fallback = live
            .binary_search(&selection.fallback)
            .expect("live fallback pattern");
        Ok(Self {
            kind,
            week,
            patterns: retained,
            selection,
        })
    }
}

/// Resolve numeric week fields and canonical `yw`/`MMMMW` families.
pub fn week_date_request_plan(
    locale: &str,
    request: &crate::FormatterRequest,
) -> Result<Option<WeekDatePlan>, DatePlanError> {
    if request.formatter().kind() != linguini_ir::IrFormatterKind::Date {
        return Ok(None);
    }
    let options = crate::date_pattern::request_date_options(request)?;
    let linguini_core::formatting::DateFormat::Skeleton(skeleton) = &options.format else {
        return Ok(None);
    };
    let skeleton = skeleton.as_str();
    if !skeleton.contains(['w', 'W']) {
        return Ok(None);
    }
    let calendar = crate::date_request_calendar(locale, request)?;
    if matches!(skeleton, "w" | "ww" | "W" | "yw" | "MMMMW") {
        let rules = linguini_cldr::built_in_plural_rules(locale);
        return WeekDatePlan::compile(
            locale,
            &calendar,
            rules.as_ref(),
            skeleton,
            options.time_zone,
        )
        .map(Some);
    }
    let missing = || DatePatternError::MissingSkeleton {
        locale: locale.to_owned(),
        calendar: calendar.calendar.to_owned(),
        skeleton: skeleton.to_owned(),
    };
    let dates = linguini_cldr::compiled_date_formatting(locale).ok_or_else(missing)?;
    let source = crate::date_pattern::pattern_for_calendar(&dates, request, &calendar, locale)?;
    let pattern = DatePatternPlan::for_week(locale, &source, &calendar, options.time_zone)?;
    let kind = match (
        pattern.fields.contains(&DateFieldKind::WeekOfYear),
        pattern.fields.contains(&DateFieldKind::WeekOfMonth),
    ) {
        (true, false) => WeekDateKind::Year,
        (false, true) => WeekDateKind::Month,
        (false, false) => return Ok(None),
        (true, true) => return Err(missing().into()),
    };
    Ok(Some(WeekDatePlan::numeric(
        kind,
        pattern.week.expect("validated week rules"),
        pattern,
    )))
}

#[cfg(test)]
mod tests;

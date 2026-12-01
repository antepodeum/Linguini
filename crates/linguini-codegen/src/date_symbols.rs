//! Resolve used date-field symbols before target-language emission.

use crate::DateFieldKind as Field;

use linguini_cldr::CalendarFormatData;

/// Only the symbol values needed by one compiled date field.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DateFieldSymbols {
    pub names: Option<Vec<&'static str>>,
    pub am: Option<&'static str>,
    pub pm: Option<&'static str>,
    pub ad: Option<&'static str>,
    pub bc: Option<&'static str>,
    /// Algorithmic year-one spelling selected by the complete pattern plan.
    pub first_year: Option<&'static str>,
}

/// Resolve CLDR context/width choices in Rust, with no target syntax or runtime lookup data.
/// `None` indicates a required symbol is absent from the supplied calendar.
/// `day_period_plan` separately resolves fixed/flexible rules and their symbol fallbacks.
pub fn date_field_symbols(
    calendar: &CalendarFormatData,
    field: Field,
    width: usize,
) -> Option<DateFieldSymbols> {
    let symbol_width = match width {
        4 => "wide",
        5 => "narrow",
        6 => "short",
        _ => "abbreviated",
    };
    let mut symbols = DateFieldSymbols::default();
    match field {
        Field::Month | Field::StandaloneMonth | Field::Quarter | Field::StandaloneQuarter
            if width >= 3 =>
        {
            let (group, count) = if matches!(field, Field::Quarter | Field::StandaloneQuarter) {
                ("quarters", 4)
            } else {
                ("months", 12)
            };
            let context = if matches!(field, Field::StandaloneMonth | Field::StandaloneQuarter) {
                "stand-alone"
            } else {
                "format"
            };
            symbols.names = Some(
                (1..=count)
                    .map(|index| {
                        calendar.symbol(&format!("{group}.{context}.{symbol_width}.{index}"))
                    })
                    .collect::<Option<Vec<_>>>()?,
            );
        }
        Field::Weekday | Field::LocalWeekday | Field::StandaloneWeekday
            if field == Field::Weekday || width >= 3 =>
        {
            let context = if field == Field::StandaloneWeekday {
                "stand-alone"
            } else {
                "format"
            };
            symbols.names = Some(
                ["sun", "mon", "tue", "wed", "thu", "fri", "sat"]
                    .iter()
                    .map(|day| {
                        calendar
                            .symbol(&format!("days.{context}.{symbol_width}.{day}"))
                            .or_else(|| {
                                (symbol_width == "short")
                                    .then(|| {
                                        calendar
                                            .symbol(&format!("days.{context}.abbreviated.{day}"))
                                    })
                                    .flatten()
                            })
                    })
                    .collect::<Option<Vec<_>>>()?,
            );
        }
        Field::DayPeriod | Field::FixedDayPeriod | Field::FlexibleDayPeriod => {
            symbols.am = Some(calendar.symbol(&format!("dayPeriods.format.{symbol_width}.am"))?);
            symbols.pm = Some(calendar.symbol(&format!("dayPeriods.format.{symbol_width}.pm"))?);
        }
        Field::Era => {
            let era_width = match width {
                4 => "eraNames",
                5 => "eraNarrow",
                _ => "eraAbbr",
            };
            if calendar.calendar == "japanese" {
                symbols.names = Some(
                    linguini_cldr::japanese_era_starts()
                        .iter()
                        .map(|(era, ..)| calendar.symbol(&format!("eras.{era_width}.{era}")))
                        .collect::<Option<Vec<_>>>()?,
                );
                return Some(symbols);
            }
            let calendar_kind = linguini_core::formatting::DateCalendar::parse(calendar.calendar)?;
            let positive_era =
                u8::from(!crate::CalendarYearPlan::for_calendar(calendar_kind).single_era());
            symbols.ad = Some(calendar.symbol(&format!("eras.{era_width}.{positive_era}"))?);
            symbols.bc = Some(calendar.symbol(&format!("eras.{era_width}.0"))?);
        }
        _ => {}
    }
    Some(symbols)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quarter_symbols_cover_both_contexts_and_all_widths_in_pinned_locales() {
        let mut locales = std::collections::BTreeSet::new();
        for locale in linguini_cldr::locale_resolution_candidates() {
            let Some(calendar) = linguini_cldr::compiled_calendar_formatting(locale, "gregory")
            else {
                continue;
            };
            if !locales.insert(calendar.locale) {
                continue;
            }
            for (field, context) in [
                (Field::Quarter, "format"),
                (Field::StandaloneQuarter, "stand-alone"),
            ] {
                for width in 1..=5 {
                    let symbols =
                        date_field_symbols(&calendar, field, width).unwrap_or_else(|| {
                            panic!(
                                "{}: {field}/{width} has missing quarter symbols",
                                calendar.locale
                            )
                        });
                    if width <= 2 {
                        assert_eq!(symbols, DateFieldSymbols::default());
                        continue;
                    }
                    let names = symbols.names.unwrap();
                    assert_eq!(names.len(), 4);
                    let width = match width {
                        3 => "abbreviated",
                        4 => "wide",
                        _ => "narrow",
                    };
                    for (index, name) in names.into_iter().enumerate() {
                        assert_eq!(
                            Some(name),
                            calendar.symbol(&format!("quarters.{context}.{width}.{}", index + 1))
                        );
                    }
                }
            }
        }
        assert_eq!(locales.len(), 765);
    }
}

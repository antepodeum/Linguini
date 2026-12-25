//! Solar-calendar years and era boundaries, resolved before target emission.

#[cfg(test)]
use crate::DateFieldKind as Field;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CalendarYearPlan {
    Linear {
        /// Added to the proleptic Gregorian extended year before era conversion.
        offset: i32,
        /// A single era retains signed/zero years.
        single_era: bool,
    },
    Japanese,
    /// Month, day and week fields also follow the Indian national calendar.
    Indian,
}

impl CalendarYearPlan {
    pub fn for_calendar(calendar: linguini_core::formatting::DateCalendar) -> Self {
        use linguini_core::formatting::DateCalendar;
        match calendar {
            DateCalendar::Gregorian | DateCalendar::Iso8601 => Self::Linear {
                offset: 0,
                single_era: false,
            },
            DateCalendar::Buddhist => Self::Linear {
                offset: 543,
                single_era: true,
            },
            DateCalendar::Roc => Self::Linear {
                offset: -1911,
                single_era: false,
            },
            DateCalendar::Japanese => Self::Japanese,
            DateCalendar::Indian => Self::Indian,
        }
    }

    pub fn single_era(self) -> bool {
        matches!(
            self,
            Self::Indian
                | Self::Linear {
                    single_era: true,
                    ..
                }
        )
    }

    pub fn signed_year(self) -> bool {
        self.single_era() || self == Self::Japanese
    }

    pub fn year(self, gregorian_year: i32, month: u8, day: u8) -> i64 {
        match self {
            Self::Linear { offset, single_era } => {
                let relative = i64::from(gregorian_year) + i64::from(offset);
                if single_era || relative > 0 {
                    relative
                } else {
                    1 - relative
                }
            }
            Self::Indian => crate::IndianDate::from_gregorian(gregorian_year, month, day).year(),
            Self::Japanese => {
                i64::from(gregorian_year) - i64::from(japanese_era(gregorian_year, month, day).1)
                    + 1
            }
        }
    }

    pub fn era(self, gregorian_year: i32, month: u8, day: u8) -> u16 {
        match self {
            Self::Linear { offset, single_era } => {
                u16::from(!single_era && i64::from(gregorian_year) + i64::from(offset) > 0)
            }
            Self::Japanese => japanese_era(gregorian_year, month, day).0,
            Self::Indian => 0,
        }
    }
}

fn japanese_era(year: i32, month: u8, day: u8) -> &'static (u16, i32, u8, u8) {
    let eras = linguini_cldr::japanese_era_starts();
    let end = eras.partition_point(|&(_, y, m, d)| (y, m, d) <= (year, month, day));
    &eras[end.saturating_sub(1)]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn japanese_era_dates_use_exact_boundaries_and_preserve_signed_years() {
        let plan = CalendarYearPlan::Japanese;
        for (index, &(era, year, month, day)) in
            linguini_cldr::japanese_era_starts().iter().enumerate()
        {
            assert_eq!(usize::from(era), index);
            assert_eq!(plan.era(year, month, day), era);
            assert_eq!(plan.year(year, month, day), 1);
        }
        for (date, era, year) in [
            ((2019, 4, 30), 235, 31),
            ((2019, 5, 1), 236, 1),
            ((1989, 1, 7), 234, 64),
            ((1989, 1, 8), 235, 1),
            ((644, 1, 1), 0, 0),
            ((0, 1, 1), 0, -644),
        ] {
            assert_eq!(plan.era(date.0, date.1, date.2), era);
            assert_eq!(plan.year(date.0, date.1, date.2), year);
        }
    }

    #[test]
    fn constant_eras_fold_into_literals_and_mixed_year_plans_do_not_merge() {
        use crate::{DateFormatPart, DateLiteralChoice, DatePatternPlan};
        let buddhist = linguini_cldr::compiled_calendar_formatting("en", "buddhist").unwrap();
        let roc = linguini_cldr::compiled_calendar_formatting("en", "roc").unwrap();
        let plan = DatePatternPlan::new("en", "'Year: 'yyyy' / 'G'!'", &buddhist).unwrap();
        assert_eq!(plan.fields, std::collections::BTreeSet::from([Field::Year]));
        assert_eq!(
            plan.parts.last(),
            Some(&DateFormatPart::Literal(" / BE!".into()))
        );
        let before = DatePatternPlan::new("en", "y 'one'", &buddhist).unwrap();
        let after = DatePatternPlan::new("en", "y 'two'", &roc).unwrap();
        assert!(DateLiteralChoice::for_patterns(&[before, after]).is_none());
    }

    #[test]
    fn linear_years_preserve_signed_buddhist_years_and_roc_era_boundaries() {
        for (calendar, cases) in [
            (
                "gregory",
                [(-1, 2, 0), (0, 1, 0), (1, 1, 1), (2024, 2024, 1)],
            ),
            (
                "buddhist",
                [(-544, -1, 0), (-543, 0, 0), (-542, 1, 0), (2024, 2567, 0)],
            ),
            (
                "roc",
                [(0, 1912, 0), (1911, 1, 0), (1912, 1, 1), (2024, 113, 1)],
            ),
        ] {
            let plan = CalendarYearPlan::for_calendar(
                linguini_core::formatting::DateCalendar::parse(calendar).unwrap(),
            );
            for (input, year, era) in cases {
                assert_eq!(
                    (plan.year(input, 1, 1), plan.era(input, 1, 1)),
                    (year, era),
                    "{calendar}/{input}"
                );
            }
            for year in [i32::MIN, i32::MAX] {
                let _ = plan.year(year, 1, 1);
            }
        }
        assert!(linguini_core::formatting::DateCalendar::parse("unknown").is_none());
    }
}

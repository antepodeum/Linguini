//! Linear solar-calendar years and era boundaries, selected before target emission.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CalendarYearPlan {
    /// Added to the proleptic Gregorian extended year before era conversion.
    pub offset: i32,
    /// A single era retains signed/zero years instead of converting to a positive year of era.
    pub single_era: bool,
}

impl CalendarYearPlan {
    pub fn for_calendar(calendar: &str) -> Option<Self> {
        Some(match calendar {
            "gregory" | "gregorian" => Self {
                offset: 0,
                single_era: false,
            },
            "buddhist" => Self {
                offset: 543,
                single_era: true,
            },
            "roc" => Self {
                offset: -1911,
                single_era: false,
            },
            _ => return None,
        })
    }

    pub fn year(self, gregorian_year: i32) -> i64 {
        let relative = i64::from(gregorian_year) + i64::from(self.offset);
        if self.single_era || relative > 0 {
            relative
        } else {
            1 - relative
        }
    }

    pub fn era(self, gregorian_year: i32) -> u8 {
        u8::from(!self.single_era && i64::from(gregorian_year) + i64::from(self.offset) > 0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constant_eras_fold_into_literals_and_mixed_year_plans_do_not_merge() {
        use crate::{DateFormatPart, DateLiteralChoice, DatePatternPlan};
        let buddhist = linguini_cldr::compiled_calendar_formatting("en", "buddhist").unwrap();
        let roc = linguini_cldr::compiled_calendar_formatting("en", "roc").unwrap();
        let plan = DatePatternPlan::new("en", "'Year: 'yyyy' / 'G'!'", &buddhist).unwrap();
        assert_eq!(plan.fields, std::collections::BTreeSet::from(['y']));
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
            let plan = CalendarYearPlan::for_calendar(calendar).unwrap();
            for (input, year, era) in cases {
                assert_eq!(
                    (plan.year(input), plan.era(input)),
                    (year, era),
                    "{calendar}/{input}"
                );
            }
            for year in [i32::MIN, i32::MAX] {
                let _ = plan.year(year);
            }
        }
        assert!(CalendarYearPlan::for_calendar("japanese").is_none());
    }
}

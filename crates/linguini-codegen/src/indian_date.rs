//! Indian national calendar fields for a zone-adjusted Gregorian date.

use crate::{gregorian_day_of_year, week_year::is_leap_year};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IndianDate {
    start_year: i64,
    ordinal: u16,
    month: u8,
    day: u8,
}

impl IndianDate {
    /// Chaitra starts on March 21 in a leap year and March 22 otherwise.
    pub const NEW_YEAR_ORDINAL: u16 = 81;
    pub const ERA_START: i64 = 78;

    /// The input is a validated local date with one-based month and day.
    pub fn from_gregorian(year: i32, month: u8, day: u8) -> Self {
        let civil = gregorian_day_of_year(year, month - 1, day);
        let previous = civil < Self::NEW_YEAR_ORDINAL;
        let start_year = i64::from(year) - i64::from(previous);
        let leap = u16::from(is_leap_year(start_year));
        let ordinal = civil + if previous { 365 + leap } else { 0 } - (Self::NEW_YEAR_ORDINAL - 1);
        let chaitra = 30 + leap;
        // After Chaitra come five 31-day months and six 30-day months.
        let (month, day) = if ordinal <= chaitra {
            (1, ordinal)
        } else {
            let rest = ordinal - chaitra - 1;
            if rest < 5 * 31 {
                (2 + rest / 31, 1 + rest % 31)
            } else {
                (7 + (rest - 155) / 30, 1 + (rest - 155) % 30)
            }
        };
        Self {
            start_year,
            ordinal,
            month: month as u8,
            day: day as u8,
        }
    }

    pub fn year(self) -> i64 {
        self.start_year - Self::ERA_START
    }

    /// ICU's related year is the Gregorian year in which the Saka year ends.
    pub fn related_year(self) -> i64 {
        self.start_year + 1
    }

    pub fn ordinal(self) -> u16 {
        self.ordinal
    }

    pub fn month(self) -> u8 {
        self.month
    }

    pub fn day(self) -> u8 {
        self.day
    }

    /// Saka week-year and week number. Weekdays start at Sunday = 0.
    pub fn week(self, rules: crate::GregorianWeekYearPlan, weekday: u8) -> (i64, u8) {
        let (offset, week) = rules.week_from_ordinal(self.start_year, self.ordinal, weekday);
        (self.year() + i64::from(offset), week)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saka_dates_follow_the_march_boundary_and_month_lengths() {
        for (input, expected) in [
            ((0, 1, 1), (-79, 10, 11, 286, 0)),
            ((78, 3, 22), (0, 1, 1, 1, 79)),
            ((1900, 3, 21), (1821, 12, 30, 365, 1900)),
            ((2000, 3, 21), (1922, 1, 1, 1, 2001)),
            ((2024, 4, 20), (1946, 1, 31, 31, 2025)),
            ((2024, 4, 21), (1946, 2, 1, 32, 2025)),
            ((2024, 9, 22), (1946, 6, 31, 186, 2025)),
            ((2024, 9, 23), (1946, 7, 1, 187, 2025)),
            ((2025, 3, 21), (1946, 12, 30, 366, 2025)),
        ] {
            let date = IndianDate::from_gregorian(input.0, input.1, input.2);
            assert_eq!(
                (
                    date.year(),
                    date.month(),
                    date.day(),
                    date.ordinal(),
                    date.related_year()
                ),
                expected,
                "{input:?}"
            );
        }
    }
}

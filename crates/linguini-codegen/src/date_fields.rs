//! Semantic date fields shared by pattern compilation and target backends.

/// CLDR Julian day number for 1970-01-01. The count changes at local midnight.
pub const JULIAN_DAY_UNIX_EPOCH: i64 = 2_440_588;

macro_rules! date_fields {
    ($($(#[$doc:meta])* $variant:ident => $symbol:literal),* $(,)?) => {
        /// A supported date-field operation, independent of CLDR spelling and target syntax.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
        #[repr(u8)]
        pub enum DateFieldKind {
            $($(#[$doc])* $variant = $symbol),*
        }

        impl DateFieldKind {
            /// Every supported field, in stable declaration order.
            pub const fn all() -> &'static [Self] { &[$(Self::$variant),*] }

            /// Interpret a CLDR field letter at the pattern parsing boundary.
            pub const fn from_symbol(symbol: char) -> Option<Self> {
                if !symbol.is_ascii() { return None; }
                match symbol as u8 { $($symbol => Some(Self::$variant),)* _ => None }
            }

            /// CLDR spelling for pattern serialization and diagnostics.
            pub const fn as_symbol(self) -> char {
                match self { $(Self::$variant => $symbol as char),* }
            }
        }
    }
}

date_fields! {
    /// Year under the selected calendar/era policy.
    Year => b'y',
    /// Signed proleptic year, with year zero immediately before year one.
    ExtendedYear => b'u',
    /// Gregorian year corresponding to the selected calendar's date.
    RelatedYear => b'r',
    /// Gregorian extended week-year under selected week rules.
    WeekYear => b'Y',
    /// Contextual calendar month.
    Month => b'M',
    /// Stand-alone calendar month.
    StandaloneMonth => b'L',
    /// Contextual quarter.
    Quarter => b'Q',
    /// Stand-alone quarter.
    StandaloneQuarter => b'q',
    /// Textual weekday.
    Weekday => b'E',
    /// Numeric local weekday or contextual weekday name.
    LocalWeekday => b'e',
    /// Numeric local weekday or stand-alone weekday name.
    StandaloneWeekday => b'c',
    /// Day of month.
    Day => b'd',
    /// Ordinal day within the selected solar calendar year.
    DayOfYear => b'D',
    /// Weekday occurrence within its month.
    WeekdayInMonth => b'F',
    /// Continuous day count with the boundary at local midnight.
    JulianDay => b'g',
    /// Week of year.
    WeekOfYear => b'w',
    /// Week of month.
    WeekOfMonth => b'W',
    /// Hour numbered from zero through twenty-three.
    Hour23 => b'H',
    /// Hour numbered from one through twelve.
    Hour12 => b'h',
    /// Hour numbered from zero through eleven.
    Hour11 => b'K',
    /// Hour numbered from one through twenty-four.
    Hour24 => b'k',
    /// Minute within an hour.
    Minute => b'm',
    /// Second within a minute.
    Second => b's',
    /// Fraction of a second.
    FractionalSecond => b'S',
    /// Number of milliseconds since the selected local midnight.
    MillisecondOfDay => b'A',
    /// AM/PM label.
    DayPeriod => b'a',
    /// Fixed periods, including noon and midnight.
    FixedDayPeriod => b'b',
    /// Locale-defined flexible day periods.
    FlexibleDayPeriod => b'B',
    /// Calendar era.
    Era => b'G',
}

/// Indexing semantics of a field's selected textual names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DateSymbolGroup {
    /// Zero-based calendar month.
    Month,
    /// Zero-based quarter.
    Quarter,
    /// Weekday with Sunday at zero.
    Weekday,
    /// Era selected by the calendar policy.
    Era,
}

impl DateFieldKind {
    /// Validate the field width before constructing a compiled pattern part.
    pub const fn supports_width(self, width: usize, week_fields: bool) -> bool {
        width != 0
            && match self {
                Self::Year
                | Self::ExtendedYear
                | Self::RelatedYear
                | Self::WeekYear
                | Self::JulianDay
                | Self::FractionalSecond
                | Self::MillisecondOfDay => true,
                Self::Month
                | Self::StandaloneMonth
                | Self::Quarter
                | Self::StandaloneQuarter
                | Self::DayPeriod
                | Self::FixedDayPeriod
                | Self::FlexibleDayPeriod
                | Self::Era => width <= 5,
                Self::Weekday | Self::LocalWeekday | Self::StandaloneWeekday => width <= 6,
                Self::WeekdayInMonth => width == 1,
                Self::DayOfYear => width <= 3,
                Self::Day
                | Self::Hour23
                | Self::Hour12
                | Self::Hour11
                | Self::Hour24
                | Self::Minute
                | Self::Second => width <= 2,
                Self::WeekOfYear => week_fields && width <= 2,
                Self::WeekOfMonth => week_fields && width == 1,
            }
    }

    /// Whether this width emits digits rather than a selected textual symbol.
    pub const fn is_numeric(self, width: usize) -> bool {
        match self {
            Self::Year
            | Self::ExtendedYear
            | Self::RelatedYear
            | Self::WeekYear
            | Self::WeekOfYear
            | Self::WeekOfMonth
            | Self::Day
            | Self::DayOfYear
            | Self::WeekdayInMonth
            | Self::JulianDay
            | Self::Hour23
            | Self::Hour12
            | Self::Hour11
            | Self::Hour24
            | Self::Minute
            | Self::Second
            | Self::FractionalSecond
            | Self::MillisecondOfDay => true,
            Self::Month
            | Self::StandaloneMonth
            | Self::Quarter
            | Self::StandaloneQuarter
            | Self::LocalWeekday
            | Self::StandaloneWeekday => width <= 2,
            Self::Weekday
            | Self::Era
            | Self::DayPeriod
            | Self::FixedDayPeriod
            | Self::FlexibleDayPeriod => false,
        }
    }

    /// Named-symbol indexing, when the selected width has a names table.
    pub const fn symbol_group(self) -> Option<DateSymbolGroup> {
        match self {
            Self::Month | Self::StandaloneMonth => Some(DateSymbolGroup::Month),
            Self::Quarter | Self::StandaloneQuarter => Some(DateSymbolGroup::Quarter),
            Self::Weekday | Self::LocalWeekday | Self::StandaloneWeekday => {
                Some(DateSymbolGroup::Weekday)
            }
            Self::Era => Some(DateSymbolGroup::Era),
            Self::Year
            | Self::ExtendedYear
            | Self::RelatedYear
            | Self::WeekYear
            | Self::WeekOfYear
            | Self::WeekOfMonth
            | Self::Day
            | Self::DayOfYear
            | Self::WeekdayInMonth
            | Self::JulianDay
            | Self::Hour23
            | Self::Hour12
            | Self::Hour11
            | Self::Hour24
            | Self::Minute
            | Self::Second
            | Self::FractionalSecond
            | Self::MillisecondOfDay
            | Self::DayPeriod
            | Self::FixedDayPeriod
            | Self::FlexibleDayPeriod => None,
        }
    }
}

impl std::fmt::Display for DateFieldKind {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{}", self.as_symbol())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_supported_field_resolves_a_typed_plan_at_its_supported_widths() {
        let calendar = linguini_cldr::compiled_calendar_formatting("en", "gregory").unwrap();
        let mut count = 0;
        for &kind in DateFieldKind::all() {
            for width in [1, 2, 3, 4, 5, 6, 8] {
                if !kind.supports_width(width, true) {
                    continue;
                }
                let pattern = kind.as_symbol().to_string().repeat(width);
                let parts = crate::date_pattern::compile_week_pattern(
                    "en",
                    &pattern,
                    crate::UtcOffset::default(),
                )
                .unwrap();
                assert_eq!(parts, [crate::DatePatternPart::Field { kind, width }]);
                let plan = crate::DatePatternPlan::for_week(
                    "en",
                    &pattern,
                    &calendar,
                    crate::UtcOffset::default(),
                )
                .unwrap_or_else(|error| panic!("{pattern}: {error}"));
                let [crate::DateFormatPart::Field(field)] = plan.parts.as_slice() else {
                    panic!("{pattern}: missing field")
                };
                assert_eq!(
                    field.kind,
                    if kind == DateFieldKind::StandaloneWeekday && width <= 2 {
                        DateFieldKind::LocalWeekday
                    } else {
                        kind
                    }
                );
                assert_eq!(
                    field.kind.is_numeric(field.width),
                    field.symbols.names.is_none()
                        && !matches!(
                            kind,
                            DateFieldKind::Era
                                | DateFieldKind::DayPeriod
                                | DateFieldKind::FixedDayPeriod
                                | DateFieldKind::FlexibleDayPeriod
                        )
                );
                count += 1;
            }
            assert!(!kind.supports_width(0, true));
        }
        assert!(count > 75, "insufficient field/width coverage: {count}");
        for symbol in ['J', 'z', 'x', 'é', '\u{179}'] {
            assert_eq!(DateFieldKind::from_symbol(symbol), None);
        }
    }
}

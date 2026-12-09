/// Fields with an LDML calendar append pattern.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum DateAppendField {
    Day,
    DayOfWeek,
    Era,
    Hour,
    Minute,
    Month,
    Quarter,
    Second,
    TimeZone,
    Week,
    Year,
}

impl DateAppendField {
    /// Resolve a field name from CLDR calendar input.
    pub fn parse(name: &str) -> Option<Self> {
        Some(match name {
            "Day" => Self::Day,
            "Day-Of-Week" => Self::DayOfWeek,
            "Era" => Self::Era,
            "Hour" => Self::Hour,
            "Minute" => Self::Minute,
            "Month" => Self::Month,
            "Quarter" => Self::Quarter,
            "Second" => Self::Second,
            "Timezone" => Self::TimeZone,
            "Week" => Self::Week,
            "Year" => Self::Year,
            _ => return None,
        })
    }

    /// Key for this field's localized display name in CLDR date fields.
    pub const fn display_name_key(self) -> &'static str {
        match self {
            Self::Day => "day",
            Self::DayOfWeek => "weekday",
            Self::Era => "era",
            Self::Hour => "hour",
            Self::Minute => "minute",
            Self::Month => "month",
            Self::Quarter => "quarter",
            Self::Second => "second",
            Self::TimeZone => "zone",
            Self::Week => "week",
            Self::Year => "year",
        }
    }
}

/// Calendar pattern and label for attaching a missing field.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DateAppendItem {
    pub field: DateAppendField,
    /// LDML substitutions are the base pattern, appended field, and field label.
    pub pattern: &'static str,
    pub name: &'static str,
}

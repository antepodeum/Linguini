/// A clock's hour numbering convention.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum HourCycle {
    H11,
    H12,
    H23,
    H24,
}

impl HourCycle {
    /// LDML pattern field for this cycle.
    pub const fn field(self) -> char {
        match self {
            Self::H11 => 'K',
            Self::H12 => 'h',
            Self::H23 => 'H',
            Self::H24 => 'k',
        }
    }

    pub const fn is_twelve_hour(self) -> bool {
        matches!(self, Self::H11 | Self::H12)
    }
}

/// A day period used by a locale's allowed clock format.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum HourPeriod {
    AmPm,
    Fixed,
    Flexible,
}

impl HourPeriod {
    /// LDML pattern field for this period.
    pub const fn field(self) -> char {
        match self {
            Self::AmPm => 'a',
            Self::Fixed => 'b',
            Self::Flexible => 'B',
        }
    }
}

/// An allowed hour cycle with its accompanying period, in preference order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct HourFormat {
    pub cycle: HourCycle,
    pub period: Option<HourPeriod>,
}

/// CLDR regional clock preferences for input skeleton resolution.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HourPreferences {
    pub preferred: HourCycle,
    pub allowed: &'static [HourFormat],
}

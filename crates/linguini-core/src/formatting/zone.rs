use crate::UtcOffset;

/// A date formatter's selected output time zone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DateZone {
    /// UTC or a constant whole-minute offset.
    Fixed(UtcOffset),
    /// A named zone in the pinned IANA database.
    Named(IanaZone),
}

impl Default for DateZone {
    fn default() -> Self {
        Self::Fixed(UtcOffset::default())
    }
}

impl DateZone {
    /// Resolve a source value against the fixed-offset or IANA spelling domain.
    pub fn parse(value: &str) -> Option<Self> {
        if let Some(offset) = UtcOffset::parse(value) {
            return Some(Self::Fixed(offset));
        }
        let name = IanaZone::names()
            .iter()
            .find(|name| name.eq_ignore_ascii_case(value))?;
        Some(Self::Named(IanaZone(name)))
    }
}

/// A validated name, with the case used by the pinned IANA database.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IanaZone(&'static str);

impl IanaZone {
    /// Return the database spelling, preserving aliases.
    pub const fn name(self) -> &'static str {
        self.0
    }

    /// Primary names and aliases available to the formatter.
    pub const fn names() -> &'static [&'static str] {
        tzdb_data::TZ_NAMES
    }
}

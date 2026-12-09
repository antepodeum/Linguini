//! Closed static date-offset option shared by validation and semantic planning.

/// A whole-minute offset from UTC, bounded to the source option's ±23:59 domain.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct UtcOffset(i16);

impl UtcOffset {
    /// Construct a whole-minute offset in the same range as source offsets.
    pub fn from_minutes(minutes: i16) -> Option<Self> {
        (-1439..=1439).contains(&minutes).then_some(Self(minutes))
    }

    /// Resolve exact `UTC` or signed `HH:MM` source spellings; both zero signs mean UTC.
    pub fn parse(value: &str) -> Option<Self> {
        if value == "UTC" {
            return Some(Self::default());
        }
        let [sign @ (b'+' | b'-'), h1 @ b'0'..=b'9', h2 @ b'0'..=b'9', b':', m1 @ b'0'..=b'9', m2 @ b'0'..=b'9'] =
            value.as_bytes()
        else {
            return None;
        };
        let hours = i16::from((h1 - b'0') * 10 + h2 - b'0');
        let minutes = i16::from((m1 - b'0') * 10 + m2 - b'0');
        (hours < 24 && minutes < 60).then_some(Self(
            (hours * 60 + minutes) * if *sign == b'-' { -1 } else { 1 },
        ))
    }

    /// Signed minutes added to UTC clock fields to obtain local fields.
    pub const fn minutes(self) -> i16 {
        self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn static_offsets_have_one_exact_bounded_domain() {
        for (source, minutes) in [
            ("UTC", 0),
            ("+00:00", 0),
            ("-00:00", 0),
            ("+05:30", 330),
            ("-00:30", -30),
            ("+23:59", 1439),
            ("-23:59", -1439),
        ] {
            assert_eq!(
                UtcOffset::parse(source).map(UtcOffset::minutes),
                Some(minutes)
            );
        }
        for source in [
            "",
            "utc",
            "Z",
            "+5:30",
            "+24:00",
            "-00:60",
            "+00:00:00",
            "America/New_York",
            "+٠٥:٣٠",
            " +01:00",
            "+01:00 ",
        ] {
            assert_eq!(UtcOffset::parse(source), None, "{source}");
        }
    }
}

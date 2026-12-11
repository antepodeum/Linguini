//! Match ISO and localized GMT offsets against the pinned available formats and standard clock styles.
//! The zone and numeric width distances follow ICU DateTimePatternGenerator.
//! https://github.com/unicode-org/icu/blob/release-78.1/icu4c/source/i18n/dtptngen.cpp

use super::{fields, rewrite_fields, visit_fields, Candidates, Fields, MatchFailure};
use linguini_cldr::CalendarFormatData;

struct ZonedClock {
    clock: Fields,
    zone: char,
    width: usize,
}

impl ZonedClock {
    fn new(mut fields: Fields) -> Option<Self> {
        let (&zone, &width) = fields
            .iter()
            .find(|(symbol, _)| matches!(symbol, 'V' | 'v' | 'z' | 'X' | 'x' | 'Z' | 'O'))?;
        fields.remove(&zone);
        if fields.is_empty()
            || !fields.iter().all(|(symbol, width)| match symbol {
                'H' | 'h' | 'k' | 'K' | 'm' | 's' => *width <= 2,
                'a' | 'b' | 'B' => *width <= 5,
                _ => false,
            })
        {
            return None;
        }
        if (fields.contains_key(&'h') || fields.contains_key(&'K'))
            && !fields.keys().any(|key| matches!(key, 'a' | 'b' | 'B'))
        {
            fields.insert('a', 1);
        }
        Some(Self {
            clock: fields,
            zone,
            width,
        })
    }

    fn from_pattern(pattern: &str) -> Option<Self> {
        let mut clock = Fields::new();
        visit_fields(pattern, |_, symbol, width| {
            clock.insert(symbol, width).is_none().then_some(())
        })?;
        Self::new(clock)
    }

    fn distance(&self, candidate: &Self) -> Option<usize> {
        // ICU DateTimePatternGenerator zone subtypes. Zone families are spaced by 16,
        // with width offsets 1 (narrow), 3 (short), and 4 (long).
        const OFFSET: usize = 16;
        const GENERIC: usize = 32;
        const NARROW: usize = 1;
        const SHORT: usize = 3;
        const LONG: usize = 4;
        let requested = OFFSET
            + match (self.zone, self.width) {
                ('X' | 'x', 1) | ('Z', 1..=3) => NARROW,
                ('X' | 'x', 2 | 3) | ('Z', 5) | ('O' | 'V', 1) => SHORT,
                ('X' | 'x', 4 | 5) | ('Z' | 'O', 4) | ('V', 2) => LONG,
                ('V', 3 | 4) => LONG + self.width - 2,
                _ => return None,
            };
        let available = match (candidate.zone, candidate.width) {
            ('z', 1..=3) => SHORT,
            ('z', 4) => LONG,
            ('v', 1) => GENERIC + SHORT,
            ('v', 4) => GENERIC + LONG,
            _ => return None,
        };
        if self.clock.len() != candidate.clock.len() {
            return None;
        }
        self.clock
            .iter()
            .try_fold(requested.abs_diff(available), |cost, (symbol, width)| {
                let other = *candidate.clock.get(symbol)?;
                if matches!(symbol, 'a' | 'b' | 'B') && *width != other {
                    return None;
                }
                Some(cost + width.abs_diff(other))
            })
    }
}

pub(super) fn pattern(
    calendar: &CalendarFormatData,
    skeleton: &str,
) -> Result<String, MatchFailure> {
    if !skeleton.contains(['X', 'x', 'Z', 'O', 'V']) {
        return Err(MatchFailure::Missing);
    }
    let requested = fields(skeleton)
        .and_then(ZonedClock::new)
        .ok_or(MatchFailure::Missing)?;
    let mut candidates = Candidates::default();
    let mut consider = |candidate: ZonedClock, pattern: &str| {
        let Some(cost) = requested.distance(&candidate) else {
            return;
        };
        candidates.consider(cost, || {
            let mut replaced = false;
            let adjusted = rewrite_fields(pattern, |out, field, width| {
                if matches!(field, 'z' | 'v') {
                    out.extend(std::iter::repeat_n(requested.zone, requested.width));
                    replaced = true;
                } else {
                    out.extend(std::iter::repeat_n(field, width));
                }
                Some(())
            });
            adjusted.filter(|_| replaced)
        });
    };
    for &(key, pattern) in calendar.skeletons {
        if key.contains(['z', 'v']) {
            if let Some(clock) = fields(key).and_then(ZonedClock::new) {
                consider(clock, pattern);
            }
        }
    }
    let styles = &calendar.time_formats;
    for pattern in [styles.full, styles.long, styles.medium, styles.short] {
        if let Some(clock) = ZonedClock::from_pattern(pattern) {
            consider(clock, pattern);
        }
    }
    candidates.finish()
}

#[cfg(test)]
mod tests {
    #[test]
    fn exact_overrides_and_quoted_zone_markers_survive_clock_matching() {
        let mut calendar = linguini_cldr::compiled_calendar_formatting("en", "gregory").unwrap();
        calendar.skeletons = &[("Hmv", "'v' v 'X''s' HH:mm"), ("HmXX", "'exact' XX")];
        let pattern = |skeleton| super::super::pattern(&calendar, skeleton);
        assert_eq!(pattern("HmXX").as_deref(), Some("'exact' XX"));
        assert_eq!(pattern("HmXXX").as_deref(), Some("'v' XXX 'X''s' HH:mm"));
        assert_eq!(pattern("HmVV").as_deref(), Some("'v' VV 'X''s' HH:mm"));
        assert_eq!(pattern("HmVVV").as_deref(), Some("'v' VVV 'X''s' HH:mm"));
        assert_eq!(pattern("HmVVVV").as_deref(), Some("'v' VVVV 'X''s' HH:mm"));
        for invalid in [
            "HmXXXXXX", "HmXXXx", "HmXXXv", "HmOO", "HmOOO", "HmOOOOO", "HmOX", "HmVVVVV", "HmVZ",
            "hmXXX", "HHHmXXX", "HHmmmXX",
        ] {
            assert_eq!(pattern(invalid), None, "{invalid}");
        }
        calendar.skeletons = &[("Hmv", "HH:mm 'v'")];
        assert_eq!(super::super::pattern(&calendar, "HmXXX"), None);
    }
}

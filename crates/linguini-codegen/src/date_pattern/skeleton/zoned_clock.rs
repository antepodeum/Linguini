//! Match zone fields against the pinned available formats and standard clock styles.
//! The zone and numeric width distances follow ICU DateTimePatternGenerator.
//! https://github.com/unicode-org/icu/blob/release-78.1/icu4c/source/i18n/dtptngen.cpp

use super::{fields, rewrite_fields, visit_fields, Candidates, Fields, MatchFailure};
use linguini_cldr::{CalendarFormatData, DateAppendField};

struct ZonedClock {
    clock: Fields,
    zone: char,
    width: usize,
    subtype: usize,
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
                'S' | 'A' => fields.len() == 1,
                'a' | 'b' | 'B' => *width <= 5,
                _ => false,
            })
        {
            return None;
        }
        // The matched locale pattern supplies the actual 12- or 24-hour field.
        for (alias, canonical) in [('K', 'h'), ('k', 'H')] {
            if let Some(width) = fields.remove(&alias) {
                if fields.insert(canonical, width).is_some() {
                    return None;
                }
            }
        }
        if fields.contains_key(&'h') && !fields.keys().any(|key| matches!(key, 'a' | 'b' | 'B')) {
            fields.insert('a', 1);
        }
        Some(Self {
            clock: fields,
            zone,
            width,
            subtype: Self::zone_subtype(zone, width)?,
        })
    }

    fn from_pattern(pattern: &str) -> Option<Self> {
        let mut clock = Fields::new();
        visit_fields(pattern, |_, symbol, width| {
            clock.insert(symbol, width).is_none().then_some(())
        })?;
        Self::new(clock)
    }

    fn zone_subtype(symbol: char, width: usize) -> Option<usize> {
        // ICU DateTimePatternGenerator zone subtypes. Zone families are spaced by 16,
        // with width offsets 1 (narrow), 3 (short), and 4 (long).
        const OFFSET: usize = 16;
        const GENERIC: usize = 32;
        const NARROW: usize = 1;
        const SHORT: usize = 3;
        const LONG: usize = 4;
        Some(match (symbol, width) {
            ('z', 1..=3) => SHORT,
            ('z', 4) => LONG,
            ('v', 1) => GENERIC + SHORT,
            ('v', 4) => GENERIC + LONG,
            ('X' | 'x', 1) | ('Z', 1..=3) => OFFSET + NARROW,
            ('X' | 'x', 2 | 3) | ('Z', 5) | ('O' | 'V', 1) => OFFSET + SHORT,
            ('X' | 'x', 4 | 5) | ('Z' | 'O', 4) | ('V', 2) => OFFSET + LONG,
            ('V', 3 | 4) => OFFSET + LONG + width - 2,
            _ => return None,
        })
    }

    fn can_append_zone(&self) -> bool {
        if self.clock.len() == 1 {
            return self
                .clock
                .keys()
                .any(|c| matches!(c, 'm' | 's' | 'S' | 'A' | 'a' | 'b'));
        }
        self.clock.keys().all(|c| matches!(c, 'm' | 's'))
    }

    fn distance(&self, candidate: &Self) -> Option<usize> {
        if !matches!(candidate.zone, 'z' | 'v') || self.clock.len() != candidate.clock.len() {
            return None;
        }
        self.clock.iter().try_fold(
            self.subtype.abs_diff(candidate.subtype),
            |cost, (symbol, width)| {
                let other = *candidate.clock.get(symbol)?;
                if matches!(symbol, 'a' | 'b' | 'B') && *width != other {
                    return None;
                }
                Some(cost + width.abs_diff(other))
            },
        )
    }
}

pub(super) fn pattern(
    calendar: &CalendarFormatData,
    skeleton: &str,
) -> Result<String, MatchFailure> {
    if !skeleton.contains(['X', 'x', 'Z', 'O', 'V', 'v', 'z']) {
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
    match candidates.finish() {
        // Partial clocks have no hour style to supply a zone slot.
        Err(MatchFailure::Missing) if requested.can_append_zone() => {
            let base: String = skeleton.chars().filter(|&c| c != requested.zone).collect();
            let clock = super::direct_component_pattern(calendar, &base)?;
            let zone = requested.zone.to_string().repeat(requested.width);
            super::super::append::compose(calendar, DateAppendField::TimeZone, &clock, &zone)
                .ok_or(MatchFailure::Missing)
        }
        result => result,
    }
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
        assert_eq!(pattern("Hmzz").as_deref(), Some("'v' zz 'X''s' HH:mm"));
        assert_eq!(pattern("Hmvvvv").as_deref(), Some("'v' vvvv 'X''s' HH:mm"));
        for invalid in [
            "Hmvv", "Hmvvv", "Hmzzzzz", "Hmzzv", "msvv", "mszzzzz", "mOX", "mmmX", "sssO",
            "HmXXXXXX", "HmXXXx", "HmXXXv", "HmOO", "HmOOO", "HmOOOOO", "HmOX", "HmVVVVV", "HmVZ",
            "hmXXX", "HHHmXXX", "HHmmmXX", "kHmXXX", "Khmz",
        ] {
            assert_eq!(pattern(invalid), None, "{invalid}");
        }
        for invalid in ["AmXXX", "aabXXX", "bbbbbbXXX"] {
            assert_eq!(pattern(invalid), None, "{invalid}");
        }
        calendar.skeletons = &[("Hmv", "HH:mm 'v'")];
        assert_eq!(super::super::pattern(&calendar, "HmXXX"), None);
    }
}

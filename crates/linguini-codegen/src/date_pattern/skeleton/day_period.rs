//! Resolve explicit day periods against a locale clock pattern during compilation.

use super::{component_pattern, fields, rewrite_fields, MatchFailure};
use linguini_cldr::CalendarFormatData;

pub(super) fn pattern(
    calendar: &CalendarFormatData,
    skeleton: &str,
) -> Result<String, MatchFailure> {
    let requested = fields(skeleton).ok_or(MatchFailure::Missing)?;
    let mut periods = requested
        .iter()
        .filter(|&(&field, _)| matches!(field, 'a' | 'b' | 'B'));
    let (&period, &width) = periods.next().ok_or(MatchFailure::Missing)?;
    let mut hours = requested
        .keys()
        .copied()
        .filter(|field| matches!(field, 'h' | 'K' | 'H' | 'k'));
    let hour = hours.next().ok_or(MatchFailure::Missing)?;
    if width > 5
        || periods.next().is_some()
        || hours.next().is_some()
        || !requested.keys().all(|field| {
            matches!(
                field,
                'a' | 'b'
                    | 'B'
                    | 'h'
                    | 'K'
                    | 'H'
                    | 'k'
                    | 'm'
                    | 's'
                    | 'S'
                    | 'z'
                    | 'v'
                    | 'V'
                    | 'O'
                    | 'X'
                    | 'x'
                    | 'Z'
            )
        })
    {
        return Err(MatchFailure::Missing);
    }

    let clock: String = skeleton.chars().filter(|&field| field != period).collect();
    let base = match component_pattern(calendar, &clock) {
        Err(MatchFailure::Missing) if matches!(hour, 'K' | 'k') => {
            let alternative = if hour == 'K' { "h" } else { "H" };
            component_pattern(calendar, &clock.replace(hour, alternative))?
        }
        result => result?,
    };
    if matches!(hour, 'H' | 'k') {
        return Ok(base);
    }
    with_period(&base, period, width).ok_or(MatchFailure::Missing)
}

fn with_period(pattern: &str, period: char, width: usize) -> Option<String> {
    let mut inserted = false;
    let adjusted = rewrite_fields(pattern, |output, field, original_width| {
        if matches!(field, 'a' | 'b' | 'B') {
            if inserted {
                return None;
            }
            output.extend(std::iter::repeat_n(period, width));
            inserted = true;
        } else {
            output.extend(std::iter::repeat_n(field, original_width));
        }
        Some(())
    })?;
    inserted.then_some(adjusted)
}

#[cfg(test)]
mod tests {
    #[test]
    fn resolves_implicit_periods_without_overriding_explicit_or_quoted_fields() {
        let mut calendar = linguini_cldr::compiled_calendar_formatting("en", "gregory").unwrap();
        assert_eq!(
            super::super::pattern(&calendar, "BhmS").as_deref(),
            Some("h:mm:ss.S B")
        );
        calendar.skeletons = &[
            ("h", "'a' h a"),
            ("hm", "h:mm a"),
            ("Bhm", "B h:mm"),
            ("H", "HH 'h'"),
            ("Hm", "HH:mm"),
        ];
        let pattern = |skeleton| super::super::pattern(&calendar, skeleton);
        for (request, expected) in [
            ("ah", "'a' h a"),
            ("bh", "'a' h b"),
            ("bbbbbh", "'a' h bbbbb"),
            ("Bh", "'a' h B"),
            ("Bhm", "B h:mm"),
            ("BBBBhm", "BBBB h:mm"),
            ("bKm", "h:mm b"),
            ("aH", "HH 'h'"),
            ("BHm", "HH:mm"),
            ("bkm", "HH:mm"),
        ] {
            assert_eq!(pattern(request).as_deref(), Some(expected), "{request}");
        }
        assert_eq!(pattern("BhmS").unwrap(), pattern("BhmsS").unwrap());
        for request in ["abH", "BbH", "bbbbbbh", "BhS", "bhH"] {
            assert!(pattern(request).is_none(), "{request}");
        }
    }
}

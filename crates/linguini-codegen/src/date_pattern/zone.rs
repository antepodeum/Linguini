//! Resolve LDML offset layouts into final literals at build time.

use crate::{DateFieldKind as Field, ZoneOffsetPlan};
use linguini_core::formatting::DateZone;
use linguini_core::UtcOffset;

use super::{DatePatternError, DatePatternPart};

/// Keep the selected identifier even if its offset reduces to a constant.
pub(crate) struct ResolvedZone {
    zone: DateZone,
    pub(crate) utc_offset: UtcOffset,
    pub(crate) offsets: Option<ZoneOffsetPlan>,
}

impl ResolvedZone {
    pub(super) fn fixed(offset: UtcOffset) -> Self {
        Self {
            zone: DateZone::Fixed(offset),
            utc_offset: offset,
            offsets: None,
        }
    }

    pub(crate) fn new(zone: DateZone) -> Result<Self, DatePatternError> {
        let (utc_offset, zone_offsets) = match zone {
            DateZone::Fixed(offset) => return Ok(Self::fixed(offset)),
            DateZone::Named(id) => {
                let plan = ZoneOffsetPlan::for_zone(id)
                    .ok_or(DatePatternError::UnsupportedTimeZone { name: id.name() })?;
                let fixed = (plan.changes.is_empty()
                    && plan.recurring.is_none()
                    && plan.initial_seconds % 60 == 0)
                    .then(|| {
                        i16::try_from(plan.initial_seconds / 60)
                            .ok()
                            .and_then(UtcOffset::from_minutes)
                    })
                    .flatten();
                match fixed {
                    Some(offset) => (offset, None),
                    None => (UtcOffset::default(), Some(plan)),
                }
            }
        };
        Ok(Self {
            zone,
            utc_offset,
            offsets: zone_offsets,
        })
    }

    pub(super) fn location_label(&self, locale: &str, width: usize) -> Option<String> {
        match (width, self.zone) {
            (1, DateZone::Named(id)) => Some(
                linguini_cldr::compiled_time_zone_id(id.name())
                    .unwrap_or("unk")
                    .to_owned(),
            ),
            (1, DateZone::Fixed(offset)) => {
                Some(if offset.minutes() == 0 { "utc" } else { "unk" }.to_owned())
            }
            (2, DateZone::Named(id)) => Some(id.name().to_owned()),
            (2, DateZone::Fixed(offset)) => {
                let minutes = offset.minutes();
                if minutes == 0 {
                    return Some("UTC".to_owned());
                }
                let sign = if minutes < 0 { '-' } else { '+' };
                let absolute = minutes.unsigned_abs();
                Some(format!(
                    "GMT{sign}{:02}:{:02}",
                    absolute / 60,
                    absolute % 60
                ))
            }
            (3, zone) => {
                let name = match zone {
                    DateZone::Named(id) => id.name(),
                    DateZone::Fixed(_) => "Etc/Unknown",
                };
                linguini_cldr::compiled_time_zone_city(locale, name).map(str::to_owned)
            }
            (4, DateZone::Named(id)) => {
                linguini_cldr::compiled_time_zone_location(locale, id.name())
            }
            _ => None,
        }
    }
}

#[derive(Clone, Copy)]
enum OffsetStyle {
    OptionalMinutes,
    Basic,
    Extended,
}

/// The ISO offset is fully determined by the field width and the configured zone.
struct IsoOffset {
    style: OffsetStyle,
    utc_designator: bool,
    show_seconds: bool,
}

impl IsoOffset {
    fn parse(symbol: char, width: usize) -> Option<Self> {
        let style = match (symbol, width) {
            ('X' | 'x', 1) => OffsetStyle::OptionalMinutes,
            ('X' | 'x', 2 | 4) | ('Z', 1..=3) => OffsetStyle::Basic,
            ('X' | 'x', 3 | 5) | ('Z', 5) => OffsetStyle::Extended,
            _ => return None,
        };
        Some(Self {
            style,
            utc_designator: symbol == 'X' || (symbol == 'Z' && width == 5),
            show_seconds: matches!((symbol, width), ('X' | 'x', 4 | 5) | ('Z', 5)),
        })
    }

    fn format(&self, offset: i32) -> String {
        if offset == 0 && self.utc_designator {
            return "Z".into();
        }
        let sign = if offset < 0 { '-' } else { '+' };
        let absolute = offset.unsigned_abs();
        let (hours, minutes, seconds) = (absolute / 3600, absolute / 60 % 60, absolute % 60);
        match (self.style, self.show_seconds && seconds != 0) {
            (OffsetStyle::Basic, true) => format!("{sign}{hours:02}{minutes:02}{seconds:02}"),
            (OffsetStyle::Extended, true) => format!("{sign}{hours:02}:{minutes:02}:{seconds:02}"),
            (OffsetStyle::OptionalMinutes, _) if minutes == 0 => format!("{sign}{hours:02}"),
            (OffsetStyle::Basic | OffsetStyle::OptionalMinutes, _) => {
                format!("{sign}{hours:02}{minutes:02}")
            }
            (OffsetStyle::Extended, false) => format!("{sign}{hours:02}:{minutes:02}"),
        }
    }
}

pub(super) fn literal(
    locale: &str,
    symbol: char,
    width: usize,
    offset: i32,
    utc_names: bool,
) -> Result<Option<String>, DatePatternError> {
    if let Some(format) = IsoOffset::parse(symbol, width) {
        return Ok(Some(format.format(offset)));
    }
    if !matches!(
        (symbol, width),
        ('z', 1..=4) | ('v' | 'O', 1 | 4) | ('Z', 4)
    ) {
        return Ok(None);
    }
    let absolute = offset.unsigned_abs();
    let (hours, minutes, seconds) = (absolute / 3600, absolute / 60 % 60, absolute % 60);
    let missing = || DatePatternError::MissingTimeZoneData {
        locale: locale.to_owned(),
    };
    let data = linguini_cldr::compiled_time_zone_formatting(locale).ok_or_else(missing)?;
    if offset == 0 {
        return Ok(Some(
            match (symbol, utc_names) {
                ('z' | 'v', true) if width == 4 => {
                    data.utc_standard_long.unwrap_or(data.gmt_zero_format)
                }
                ('z' | 'v', true) => data.utc_standard_short.unwrap_or(data.gmt_zero_format),
                _ => data.gmt_zero_format,
            }
            .into(),
        ));
    }
    let (positive, negative) = data.hour_format.split_once(';').ok_or_else(missing)?;
    let parts = super::compile_date_pattern(locale, if offset < 0 { negative } else { positive })?;
    let short = width == 1 || symbol == 'z' && width < 4;
    let show_minutes = !short || minutes != 0 || seconds != 0;
    let mut hour = String::new();
    for (index, part) in parts.iter().enumerate() {
        match part {
            DatePatternPart::Field {
                kind: Field::Hour23,
                ..
            } => hour.push_str(&if short {
                hours.to_string()
            } else {
                format!("{hours:02}")
            }),
            DatePatternPart::Field {
                kind: Field::Minute,
                ..
            } if show_minutes => {
                hour.push_str(&format!("{minutes:02}"));
                if seconds != 0 {
                    let separator = match index.checked_sub(1).and_then(|i| parts.get(i)) {
                        Some(DatePatternPart::Literal(separator)) => separator,
                        _ => ":",
                    };
                    hour.push_str(separator);
                    hour.push_str(&format!("{seconds:02}"));
                }
            }
            DatePatternPart::Field {
                kind: Field::Minute,
                ..
            } => {}
            DatePatternPart::Literal(text) => {
                if !(!show_minutes
                    && index > 0
                    && matches!(
                        parts.get(index + 1),
                        Some(DatePatternPart::Field {
                            kind: Field::Minute,
                            ..
                        })
                    ))
                {
                    hour.push_str(text);
                }
            }
            _ => return Err(missing()),
        }
    }
    let digits = linguini_cldr::compiled_date_formatting(locale)
        .ok_or_else(missing)?
        .digits;
    let digits = crate::decimal_digit_symbols(digits).ok_or_else(missing)?;
    let hour = hour
        .chars()
        .map(|symbol| {
            symbol
                .to_digit(10)
                .map_or(symbol, |digit| digits[digit as usize])
        })
        .collect::<String>();
    Ok(Some(data.gmt_format.replace("{0}", &hour)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use linguini_core::UtcOffset;

    #[test]
    fn zone_fields_become_final_iso_and_localized_literals() {
        for (locale, offset, pattern, expected) in [
            ("en", "+05:30", "X XX XXX XXXX XXXXX x xx xxx Z ZZZZ O OOOO z zzzz v vvvv", "+0530 +0530 +05:30 +0530 +05:30 +0530 +0530 +05:30 +0530 GMT+05:30 GMT+5:30 GMT+05:30 GMT+5:30 GMT+05:30 GMT+5:30 GMT+05:30"),
            ("fr", "-08:00", "O OOOO z zzzz X XXX", "UTC−8 UTC−08:00 UTC−8 UTC−08:00 -08 -08:00"),
            ("ar-EG", "+05:30", "O OOOO X XXX", "غرينتش+٥:٣٠ غرينتش+٠٥:٣٠ +0530 +05:30"),
            ("en", "-00:30", "O OOOO X", "GMT-0:30 GMT-00:30 -0030"),
            ("en", "-00:00", "zzzz X x", "Coordinated Universal Time Z +00"),
        ] {
            assert_eq!(super::super::compile_offset_pattern(locale, pattern, UtcOffset::parse(offset).unwrap()).unwrap(), vec![DatePatternPart::Literal(expected.into())], "{locale}/{offset}");
        }
    }

    #[test]
    fn all_pinned_zone_layouts_resolve_without_runtime_patterns() {
        let mut locales = std::collections::BTreeSet::new();
        for locale in linguini_cldr::locale_resolution_candidates() {
            let Some(dates) = linguini_cldr::compiled_date_formatting(locale) else {
                continue;
            };
            if !locales.insert(dates.locale) {
                continue;
            }
            for offset in ["+05:30", "-08:00", "+00:45", "-00:30", "+23:59", "-23:59"] {
                let parts = super::super::compile_offset_pattern(
                    locale,
                    "z zzzz v vvvv O OOOO Z ZZZZ ZZZZZ X XX XXX XXXX XXXXX x xx xxx xxxx xxxxx",
                    UtcOffset::parse(offset).unwrap(),
                )
                .unwrap_or_else(|error| panic!("{locale}/{offset}: {error}"));
                assert!(matches!(parts.as_slice(), [DatePatternPart::Literal(_)]));
            }
        }
        assert_eq!(locales.len(), 765);
    }
}

use super::{
    canonical_locale_id, language_likely_target, normalize_placeholder_subtags, region_override,
};
use crate::data::{generated_hour_preferences, HourCycle, HourPreferences};

/// Resolves pinned clock preferences for the locale's language and region.
/// A valid `hc` keyword overrides the preferred hour cycle.
pub fn compiled_hour_preferences(locale: &str) -> Option<HourPreferences> {
    let mut locale = canonical_locale_id(locale).ok()?;
    if locale.private_only {
        return None;
    }
    normalize_placeholder_subtags(&mut locale);
    let explicit = region_override(&locale);
    let region = explicit.as_deref().or(locale.region.as_deref());
    let likely = region
        .is_none()
        .then(|| language_likely_target(&locale))
        .flatten();
    let region = region
        .or_else(|| likely.as_ref()?.region.as_deref())
        .unwrap_or("001");
    let key = format!("{}-{region}", locale.language);
    let mut preference = generated_hour_preferences(&key)
        .or_else(|| generated_hour_preferences(region))
        .or_else(|| generated_hour_preferences("001"))?;
    if let Some([cycle]) = locale.unicode_keyword("hc") {
        preference.preferred = match cycle.as_str() {
            "h11" => HourCycle::H11,
            "h12" => HourCycle::H12,
            "h23" => HourCycle::H23,
            "h24" => HourCycle::H24,
            _ => preference.preferred,
        };
    }
    Some(preference)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::HourPeriod;

    #[test]
    fn resolves_regional_overrides_and_preserves_ordered_allowed_formats() {
        for (locale, expected) in [
            ("en", HourCycle::H12),
            ("en-GB", HourCycle::H23),
            ("ja", HourCycle::H23),
            ("en-US-u-rg-gbzzzz", HourCycle::H23),
            ("en-GB-u-rg-uszzzz", HourCycle::H12),
            ("en-GB-u-hc-h24-rg-uszzzz", HourCycle::H24),
            ("ja-u-hc-h11", HourCycle::H11),
            ("hi-IN-u-hc-unknown", HourCycle::H12),
            ("zxx", HourCycle::H23),
        ] {
            assert_eq!(
                compiled_hour_preferences(locale).unwrap().preferred,
                expected,
                "{locale}"
            );
        }
        let hindi = compiled_hour_preferences("hi").unwrap();
        assert_eq!(
            hindi.allowed.first().unwrap().period,
            Some(HourPeriod::Flexible)
        );
        assert_eq!(hindi.allowed.last().unwrap().cycle, HourCycle::H23);
        assert_eq!(
            compiled_hour_preferences("hi-u-hc-h24").unwrap().allowed,
            hindi.allowed
        );
        assert!(compiled_hour_preferences("x-private").is_none());
        assert!(compiled_hour_preferences("bad_tag!").is_none());
    }
}

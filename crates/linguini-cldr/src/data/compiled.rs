mod zone_names;
use zone_names::ZoneNameTable;
pub use zone_names::{
    compiled_time_zone_names, MetazonePeriod, TimeZoneNames, ZoneNameKind, ZoneNameWidth,
};

use super::currency_units::CurrencyNameTable;
use super::{
    CalendarFormatData, CompactCount, CompactCurrencyLayout, CompactCurrencyPattern,
    CompactNumberFormats, CompactPattern, CompactTier, CurrencyFormatData, CurrencyFractionData,
    CurrencyUnitCount, CurrencyUnitForms, CurrencyUnitLayout, DateAppendField, DateAppendItem,
    DateFormatData, DateSymbolWidths, DayPeriodRule, FormatWidths, HourCycle, HourFormat,
    HourPeriod, HourPreferences, NumberAffix, NumberAffixPart, NumberFormatData, NumberPattern,
    NumberPatternPart, PluralCategoryRule, PluralRules, TimeZoneFormatData, WeekData,
};
use crate::plural::{
    CardinalCategory, Condition, Operand, OperandExpression, PluralOperands, PluralRule, Range,
    RangeList, Relation, RelationOperator,
};
use crate::{canonicalize_locale, locale_fallback_chain_for, LocaleFallbackComponent};

#[derive(Debug, Clone, Copy)]
pub struct CompiledPluralRules {
    pub locale: &'static str,
    pub categories: &'static [CompiledPluralCategory],
}

impl CompiledPluralRules {
    pub fn category_for(&self, sample: &str) -> Result<&'static str, String> {
        let operands = PluralOperands::parse(sample).map_err(|error| error.to_string())?;
        Ok(self.category_for_operands(&operands))
    }

    pub fn category_for_operands(&self, operands: &PluralOperands) -> &'static str {
        self.categories
            .iter()
            .filter(|category| category.category != "other")
            .find(|category| (category.matches)(operands))
            .map(|category| category.category)
            .unwrap_or("other")
    }
}

#[derive(Debug, Clone, Copy)]
pub struct CompiledPluralCategory {
    pub category: &'static str,
    pub matches: fn(&PluralOperands) -> bool,
}

/// Verified identity and coverage manifest for the checked-in CLDR artifact.
pub const CLDR_DATA_MANIFEST_JSON: &str = include_str!("generated/manifest.json");

fn resolve_locale_tag<T>(
    locale: &str,
    component: LocaleFallbackComponent,
    mut lookup: impl FnMut(&str) -> Option<T>,
) -> Option<T> {
    let canonical = canonicalize_locale(locale).ok()?;
    let allow_root_data = canonical
        .split('-')
        .next()
        .is_some_and(|language| language == "und");
    for tag in locale_fallback_chain_for(locale, component).ok()? {
        if tag == "und" && !allow_root_data {
            break;
        }
        if let Some(value) = lookup(&tag) {
            return Some(value);
        }
    }
    None
}

pub fn compiled_plural_rules(locale: &str) -> Option<CompiledPluralRules> {
    resolve_locale_tag(
        locale,
        LocaleFallbackComponent::Plurals,
        generated_plural_rules,
    )
}

pub fn built_in_plural_rules(locale: &str) -> Option<PluralRules> {
    resolve_locale_tag(
        locale,
        LocaleFallbackComponent::Plurals,
        generated_plural_rule_sources,
    )
}

pub fn built_in_text_direction(locale: &str) -> Option<&'static str> {
    resolve_locale_tag(
        locale,
        LocaleFallbackComponent::Main,
        generated_text_direction,
    )
}

include!("generated/cldr_tables.rs");

pub fn compiled_number_formatting(locale: &str) -> Option<NumberFormatData> {
    resolve_locale_tag(
        locale,
        LocaleFallbackComponent::Main,
        generated_number_formatting,
    )
    .copied()
}

/// Get the compiler's compact layouts after locale fallback.
pub fn compiled_compact_number_formats(locale: &str) -> Option<CompactNumberFormats> {
    resolve_locale_tag(locale, LocaleFallbackComponent::Main, |tag| {
        Some(CompactNumberFormats {
            short: generated_compact_short(tag)?,
            long: generated_compact_long(tag)?,
        })
    })
}

/// Short currency patterns with their locale-specific currency slots and alternate layouts.
pub fn compiled_compact_currency_formats(
    locale: &str,
) -> Option<&'static [CompactTier<CompactCurrencyPattern>]> {
    resolve_locale_tag(
        locale,
        LocaleFallbackComponent::Main,
        generated_compact_currency,
    )
}

pub fn compiled_currency_formatting(locale: &str) -> Option<CurrencyFormatData> {
    resolve_locale_tag(
        locale,
        LocaleFallbackComponent::Main,
        generated_currency_formatting,
    )
    .copied()
}

/// Currency codes in the pinned CLDR English symbol catalogue, including historical codes.
/// This is an editor-discovery list; well-formed codes outside it can still use DEFAULT rules.
pub fn compiled_currency_codes() -> impl Iterator<Item = &'static str> {
    generated_currency_symbols("en")
        .into_iter()
        .flatten()
        .map(|(code, _)| *code)
}

/// Resolve the pinned locale symbol for one currency. Unknown codes have no symbol.
pub fn compiled_currency_symbol(locale: &str, currency: &str) -> Option<&'static str> {
    resolve_locale_tag(
        locale,
        LocaleFallbackComponent::Main,
        generated_currency_symbols,
    )?
    .iter()
    .find(|(code, _)| code.eq_ignore_ascii_case(currency))
    .map(|(_, symbol)| *symbol)
}

/// Resolve a pinned narrow currency symbol, falling back to its standard locale symbol.
pub fn compiled_currency_narrow_symbol(locale: &str, currency: &str) -> Option<&'static str> {
    resolve_locale_tag(
        locale,
        LocaleFallbackComponent::Main,
        generated_currency_narrow_symbols,
    )
    .and_then(|symbols| {
        symbols
            .iter()
            .find(|(code, _)| code.eq_ignore_ascii_case(currency))
    })
    .map(|(_, symbol)| *symbol)
    .or_else(|| compiled_currency_symbol(locale, currency))
}

/// Resolve one currency's cardinal displays from the pinned locale fallback chain.
pub fn compiled_currency_unit_forms(locale: &str, currency: &str) -> Option<CurrencyUnitForms> {
    let chain = locale_fallback_chain_for(locale, LocaleFallbackComponent::Main).ok()?;
    let mut layouts = [None; CurrencyUnitCount::LEN];
    let mut names = [None; CurrencyUnitCount::LEN];
    let mut general = None;
    for locale in chain {
        let is_non_root = locale != "und";
        if is_non_root {
            if let Some(record) = generated_currency_unit_layouts(&locale) {
                for &(category, layout) in record {
                    layouts[category as usize].get_or_insert(layout);
                }
            }
        }
        let Some((mask, mut values)) =
            generated_currency_names(&locale).and_then(|table| table.get(currency))
        else {
            continue;
        };
        for (index, name) in names.iter_mut().enumerate() {
            if mask & (1 << index) != 0 {
                let value = values
                    .next()
                    .expect("currency name present in compiled row");
                if is_non_root {
                    name.get_or_insert(value);
                }
            }
        }
        general = general.or_else(|| values.next());
    }
    let default_layout = layouts[CurrencyUnitCount::Other as usize].or_else(|| {
        generated_currency_unit_layouts("und")?
            .iter()
            .find_map(|&(category, layout)| {
                (category == CurrencyUnitCount::Other).then_some(layout)
            })
    })?;
    let default_name = names[CurrencyUnitCount::Other as usize].or(general);
    Some(CurrencyUnitForms {
        layouts: layouts.map(|layout| layout.unwrap_or(default_layout)),
        names: names.map(|name| name.or(default_name)),
    })
}

/// Returns CLDR supplemental fraction and rounding rules for a currency code.
///
/// CLDR's `DEFAULT` rule applies to well-formed three-letter codes without a
/// currency-specific override. Malformed codes return `None`.
pub fn compiled_currency_fraction(currency: &str) -> Option<CurrencyFractionData> {
    if currency.len() != 3 || !currency.bytes().all(|byte| byte.is_ascii_alphabetic()) {
        return None;
    }
    let currency = currency.to_ascii_uppercase();
    generated_currency_fraction(&currency).or_else(|| generated_currency_fraction("DEFAULT"))
}

pub fn compiled_date_formatting(locale: &str) -> Option<DateFormatData> {
    resolve_locale_tag(
        locale,
        LocaleFallbackComponent::Main,
        generated_date_formatting,
    )
    .copied()
}

/// Resolve one supported solar calendar using the shared CLDR locale fallback policy.
pub fn compiled_calendar_formatting(locale: &str, calendar: &str) -> Option<CalendarFormatData> {
    let table = match calendar {
        "gregorian" | "iso8601" => "gregory",
        name => name,
    };
    let mut data = *resolve_locale_tag(locale, LocaleFallbackComponent::Main, |tag| {
        generated_calendar_formatting(tag, table)
    })?;
    if calendar == "iso8601" {
        data.calendar = "iso8601";
    }
    Some(data)
}

pub fn compiled_day_period_rules(locale: &str) -> Option<&'static [DayPeriodRule]> {
    resolve_locale_tag(
        locale,
        LocaleFallbackComponent::DayPeriods,
        generated_day_period_rules,
    )
}

/// Resolve CLDR week conventions with Unicode `fw`, `rg`, `sd`, and ISO calendar preferences.
pub fn compiled_week_data(locale: &str) -> Option<WeekData> {
    crate::locale::resolve_week_data(locale, generated_week_data)
}

/// Resolve week preferences with a supplied calendar replacing the locale's `ca` keyword.
/// Unicode `fw` and valid `rg` overrides retain their first-weekday precedence.
pub fn compiled_week_data_for_calendar(locale: &str, calendar: &str) -> Option<WeekData> {
    crate::locale::resolve_week_data_with_calendar(locale, Some(calendar), generated_week_data)
}

/// The Unicode BCP 47 short ID of an IANA zone or alias in its database spelling.
pub fn compiled_time_zone_id(name: &str) -> Option<&'static str> {
    generated_time_zone_id(name).map(|(id, _)| id)
}

/// Localized LDML exemplar city. Non-geographic zones use the locale’s unknown location.
pub fn compiled_time_zone_city(locale: &str, name: &str) -> Option<&'static str> {
    let (_, index) = generated_time_zone_id(name)?;
    let (offsets, names) = resolve_locale_tag(
        locale,
        LocaleFallbackComponent::Main,
        generated_time_zone_cities,
    )?;
    Some(super::indexed_name(names, offsets, index))
}

#[derive(Clone, Copy)]
struct ZoneRegions {
    prefix: &'static str,
    suffix: &'static str,
    offsets: &'static [u8],
    names: &'static str,
    short: &'static [(usize, &'static str)],
    fallback: [&'static str; 3],
    place_first: bool,
}

/// Generic LDML location label. Non-geographic zones require a localized GMT offset.
pub fn compiled_time_zone_location(locale: &str, name: &str) -> Option<String> {
    let (_, city) = generated_time_zone_id(name)?;
    if city == 0 {
        return None;
    }
    resolve_locale_tag(locale, LocaleFallbackComponent::Main, |tag| {
        let region = generated_zone_regions(tag)?;
        let place = match GENERATED_ZONE_TERRITORIES[city] {
            Some((index, true)) => region
                .short
                .iter()
                .find(|(slot, _)| *slot == index)
                .map(|&(_, name)| name)
                .unwrap_or_else(|| super::indexed_name(region.names, region.offsets, index)),
            _ => {
                let (offsets, names) = generated_time_zone_cities(tag)?;
                super::indexed_name(names, offsets, city)
            }
        };
        Some([region.prefix, place, region.suffix].concat())
    })
}

pub fn compiled_time_zone_formatting(locale: &str) -> Option<TimeZoneFormatData> {
    resolve_locale_tag(
        locale,
        LocaleFallbackComponent::Main,
        generated_time_zone_formatting,
    )
}

pub fn japanese_era_starts() -> &'static [(u16, i32, u8, u8)] {
    generated_japanese_era_starts()
}

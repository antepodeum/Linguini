//! Lower one selected numeric plan to a formatter body and its helper bindings.

use super::{number_output, DigitBindings};
use linguini_cldr::NumberPaddingPosition;
use linguini_codegen::{NumberAffixPlan, NumberFormatPlan, NumberPrecisionPlan};
use minijinja::{context, Value};

#[derive(Clone)]
pub(super) struct CompiledNumber {
    pub model: NumberFormatPlan,
    pub values: Value,
    pub rounding_helper: String,
    pub scientific_helper: Option<String>,
    pub digit_helper: Option<String>,
    pub fixed_significant: bool,
}

impl CompiledNumber {
    #[cfg(test)]
    pub fn render(&self, name: &str, exported: bool) -> String {
        self.render_using_divisor(name, exported, None)
    }

    pub fn render_using_divisor(
        &self,
        name: &str,
        exported: bool,
        shared_compact_divisor: Option<&str>,
    ) -> String {
        crate::templates::render(
            "formatters/number",
            context! { name, exported, shared_compact_divisor, plan => self.values },
        )
    }
}

pub(super) fn compile_number(
    plan: NumberFormatPlan,
    digit_bindings: &mut DigitBindings,
) -> CompiledNumber {
    let rounding = &plan.rounding;
    let grouping = plan.grouping;
    let scientific = plan.scientific.as_ref();
    let significant = match plan.precision() {
        NumberPrecisionPlan::Significant { minimum, maximum } => Some((minimum, maximum)),
        _ => None,
    };
    let scientific_helper = scientific.map(|scientific| {
        if scientific.exponent_step > 1 {
            format!("engineeringWith{}IntegerDigits", scientific.exponent_step)
        } else if scientific.integer_digits != 1 {
            format!("scientificWith{}IntegerDigits", scientific.integer_digits)
        } else {
            "scientificGeneratedDecimal".to_owned()
        }
    });
    // Significant rounding already pads nonzero mantissas. Zero alone needs a
    // literal suffix; engineering carries may shorten the remaining fraction.
    let fixed_significant_zero = scientific
        .and(significant)
        .filter(|(minimum, maximum)| {
            minimum == maximum
                && *maximum > 0
                && plan.minimum_significant_digits() == Some(*minimum)
        })
        .map(|(_, maximum)| "0".repeat(usize::from(maximum) - 1));
    let padding = number_padding_context(&plan, &plan.affixes).or_else(|| {
        plan.currency_affixes
            .as_ref()?
            .branches
            .iter()
            .find_map(|(_, affixes)| number_padding_context(&plan, affixes))
    });
    let scaled_integer = plan.rounds_scaled_integer();
    let rounding_helper = if scaled_integer {
        format!("scaleAndRoundBy{}", plan.scale)
    } else if rounding.is_unit_increment() {
        format!("roundTo{}FractionDigits", rounding.fraction_digits)
    } else {
        format!(
            "roundTo{}FractionDigitsIncrement{}",
            rounding.fraction_digits, rounding.increment
        )
    };
    let output = number_output::layout(
        &plan,
        padding.as_ref().map(|(position, _)| *position),
        fixed_significant_zero.as_deref(),
        scaled_integer.then_some(rounding_helper.as_str()),
    );
    let padding = padding.map(|(_, values)| values);
    let digit_helper = digit_bindings.binding(plan.digits);
    let currency_affixes = plan.currency_affixes.as_deref().map(|selection| {
        let form = |affix: &NumberAffixPlan| {
            let padding = number_padding_context(&plan, affix).map(|(_, values)| values);
            affix_context(affix, padding)
        };
        let source = if scientific.is_some() {
            crate::plural::OperandSource::Scientific
        } else {
            crate::plural::OperandSource::Rounded
        };
        let (guards, branches) = crate::plural::rounded_selection(selection, source, form);
        context! { guards, branches, fallback => form(&plan.affixes) }
    });
    let compact = plan
        .compact
        .as_deref()
        .map(|compact| super::compact::project(compact, &plan.affixes));
    let values = context! {
        currency_affixes, compact,
        output, prefix => &plan.affixes.prefix, suffix => &plan.affixes.suffix,
        negative_prefix => &plan.affixes.negative_prefix, negative_suffix => &plan.affixes.negative_suffix,
        min_fraction => plan.minimum_fraction_digits(),
        primary_group => grouping.map(|group| group.primary_size),
        grouping_threshold => grouping.map(|group| group.threshold), secondary_group => grouping.map(|group| group.secondary_size),
        decimal_symbol => plan.decimal_symbol, group_symbol => plan.group_symbol,
        decimal_separator_always => plan.decimal_separator_always,
        digit_helper,
        scaled_integer, scale => plan.scale,
        min_significant => plan.minimum_significant_digits(),
        max_significant => significant.map(|(_, maximum)| maximum),
        fixed_significant_zero,
        rounding_helper,
        exponent_digits => scientific.map(|scientific| scientific.exponent_digits),
        exponential_symbol => scientific.map(|scientific| scientific.separator),
        minus_sign => scientific.map(|scientific| scientific.negative_sign),
        exponent_plus => scientific.map(|scientific| scientific.positive_sign),
        carry_fraction => scientific.and_then(|scientific| scientific.carry_fraction.as_deref()), padding,
        scientific_helper,
        scientific_integer_digits => scientific.map_or(1, |scientific| scientific.integer_digits),
        scientific_exponent_step => scientific.map_or(1, |scientific| scientific.exponent_step),
        scientific_carry_width => scientific.map_or(1, |scientific| scientific.integer_digits.max(scientific.exponent_step)),
        scientific_carry_integer => scientific.map(|scientific| if scientific.integer_digits == 0 { "0".to_owned() } else { "1".to_owned() + &"0".repeat(usize::from(scientific.integer_digits) - 1) }),
        unlimited_precision => plan.precision() == NumberPrecisionPlan::Unlimited,
    };
    CompiledNumber {
        model: plan,
        values,
        rounding_helper,
        scientific_helper,
        digit_helper,
        fixed_significant: fixed_significant_zero.is_some(),
    }
}

pub(super) fn affix_context(affix: &NumberAffixPlan, padding: Option<Value>) -> Value {
    context! {
        prefix => &affix.prefix, negative_prefix => &affix.negative_prefix,
        suffix => &affix.suffix, negative_suffix => &affix.negative_suffix,
        padding,
    }
}

fn number_padding_context(
    plan: &NumberFormatPlan,
    affixes: &NumberAffixPlan,
) -> Option<(NumberPaddingPosition, Value)> {
    let padding = plan.padding.as_ref()?;
    let exponent_sign_width = plan.scientific.as_ref().and_then(|scientific| {
        let positive = scientific.positive_sign.chars().count();
        let negative = scientific.negative_sign.chars().count();
        (positive != negative).then(|| context! { positive, negative })
    });
    let scientific_width = plan.scientific.as_ref().map_or(0, |scientific| {
        scientific.separator.chars().count()
            + if exponent_sign_width.is_none() {
                scientific.positive_sign.chars().count()
            } else {
                0
            }
    });
    let available_width = |prefix: &str, suffix: &str| {
        usize::from(padding.width)
            .saturating_sub(prefix.chars().count() + suffix.chars().count() + scientific_width)
    };
    let positive_width = available_width(&affixes.prefix, &affixes.suffix);
    let negative_width = available_width(&affixes.negative_prefix, &affixes.negative_suffix);
    if positive_width == 0 && negative_width == 0 {
        return None;
    }
    // Each digit substitution replaces one scalar with one scalar. Measure the body
    // before substitution and correct only the selected separators' UTF-16 widths.
    let surrogates = |text: &str| text.encode_utf16().count() - text.chars().count();
    Some((
        padding.position,
        context! {
            character => padding.character.to_string(), positive_width, negative_width, exponent_sign_width,
            before_prefix => padding.position == NumberPaddingPosition::BeforePrefix,
            after_prefix => padding.position == NumberPaddingPosition::AfterPrefix,
            before_suffix => padding.position == NumberPaddingPosition::BeforeSuffix,
            after_suffix => padding.position == NumberPaddingPosition::AfterSuffix,
            decimal_surrogates => surrogates(plan.decimal_symbol), group_surrogates => surrogates(plan.group_symbol),
        },
    ))
}

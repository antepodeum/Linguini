//! Build-time CLDR plural-rule lowering for canonical runtime templates.

use linguini_cldr::{Operand, PluralRules, Relation};
use minijinja::context;

mod operands;
mod rounded;
pub(crate) use operands::OperandSource;
pub(crate) use rounded::rounded_selection;
pub(crate) mod predicate;

/// Target representations selected from the complete classifier's comparison requirements.
#[derive(Clone, Copy)]
struct NumericOperands {
    integer: bool,
    fraction: bool,
    significant_fraction: bool,
    fraction_tail_digits: Option<usize>,
    significant_fraction_tail_digits: Option<usize>,
}

impl NumericOperands {
    fn for_requirements(requirements: &linguini_codegen::PluralRequirements) -> Self {
        let bounded = |operand| {
            requirements
                .operand_comparison_bound(operand)
                .is_some_and(|bound| bound <= 9_007_199_254_740_991)
        };
        let fraction_tail_digits = requirements.operand_tail_digits(Operand::F);
        let significant_fraction_tail_digits = requirements.operand_tail_digits(Operand::T);
        Self {
            integer: requirements
                .integer_tail_digits()
                .is_some_and(|digits| digits <= 15)
                || bounded(Operand::I),
            fraction: fraction_tail_digits.is_some_and(|digits| digits <= 15)
                || bounded(Operand::F),
            significant_fraction: significant_fraction_tail_digits
                .is_some_and(|digits| digits <= 15)
                || bounded(Operand::T),
            fraction_tail_digits,
            significant_fraction_tail_digits,
        }
    }

    fn bigint(self, operand: Operand) -> bool {
        match operand {
            Operand::N | Operand::I => !self.integer,
            Operand::F => !self.fraction,
            Operand::T => !self.significant_fraction,
            _ => false,
        }
    }

    fn tail_digits(self, operand: Operand, integer_tail_digits: Option<usize>) -> Option<usize> {
        match operand {
            Operand::N | Operand::I => integer_tail_digits,
            Operand::F => self.fraction_tail_digits,
            Operand::T => self.significant_fraction_tail_digits,
            _ => None,
        }
    }
}

pub fn generate_plural_function(function_name: &str, rules: &PluralRules) -> String {
    let export = crate::module::ValueExport::plural(function_name);
    let mut output =
        generate_plural_function_with_visibility(&export.binding, rules, export.is_direct());
    export.append_alias(&mut output, false);
    output
}

pub(crate) fn generate_plural_function_with_visibility(
    function_name: &str,
    rules: &PluralRules,
    exported: bool,
) -> String {
    generate_plural_plan(
        function_name,
        linguini_codegen::PluralDecisionPlan::for_rules(rules),
        exported,
    )
}

pub(crate) fn generate_plural_function_for_demand(
    function_name: &str,
    rules: &PluralRules,
    demand: &linguini_codegen::PluralCategoryDemand,
) -> String {
    generate_plural_plan(
        function_name,
        linguini_codegen::PluralDecisionPlan::for_category_demand(rules, demand),
        false,
    )
}

fn generate_plural_plan(
    function_name: &str,
    mut plan: linguini_codegen::PluralDecisionPlan,
    exported: bool,
) -> String {
    let fallback = if plan.has_exhaustive_integer_categories() {
        plan.categories
            .pop()
            .expect("exhaustive categories")
            .category
    } else {
        "other".to_owned()
    };
    // Every finite ECMAScript number fits the validated decimal expansion limit.
    let constant_numeric_result = plan.guards.is_empty() && plan.categories.is_empty();
    let suffix_modulus = plan.integer_input_suffix_modulus();
    let visible_guard = plan.zero_visible_fraction_guard();
    if let Some(index) = visible_guard {
        plan.guards.remove(index);
    }
    let no_visible_fraction = visible_guard.is_some();
    let integral_guard = plan.starts_with_integral_guard();
    let remaining_guards = &plan.guards[usize::from(integral_guard)..];
    let requirements = linguini_codegen::PluralRequirements::for_relations(
        remaining_guards.iter().chain(
            plan.categories
                .iter()
                .flat_map(|category| &category.rule.conditions)
                .flat_map(|condition| &condition.relations),
        ),
    );
    let integer_tail_digits = requirements.integer_tail_digits();
    let numbers = NumericOperands::for_requirements(&requirements);
    let native_integer_modulus =
        suffix_modulus.filter(|_| integer_tail_digits.is_some_and(|digits| digits <= 15));
    // With no visible fraction, only bounded comparisons of i can safely
    // use a native number directly, even beyond the safe integer range.
    let native_integer_value = no_visible_fraction
        && plan.guards.is_empty()
        && requirements.operands() == [Operand::I]
        && requirements.moduli().is_empty()
        && numbers.integer;
    let native_fractional_other = integral_guard || no_visible_fraction;
    let mut defined_moduli = Vec::new();
    let mut bindings = operands::Bindings::new(
        integer_tail_digits,
        numbers,
        no_visible_fraction,
        OperandSource::Parsed,
    );
    let mut take_moduli = |requirements: &linguini_codegen::PluralRequirements| {
        take_moduli(
            requirements,
            integer_tail_digits,
            numbers,
            &mut defined_moduli,
        )
    };
    let guards = remaining_guards
        .iter()
        .map(|relation| {
            let requirements = linguini_codegen::PluralRequirements::for_relations([relation]);
            let operands = bindings.emit(&requirements, false);
            let moduli = take_moduli(&requirements);
            context! { test => relation_test(relation, integer_tail_digits, numbers, true).source, operands, moduli }
        })
        .collect::<Vec<_>>();
    let integer_input = if native_integer_modulus.is_some() {
        bindings.emit(
            &linguini_codegen::PluralRequirements::for_relations(
                plan.categories
                    .iter()
                    .flat_map(|category| &category.rule.conditions)
                    .flat_map(|condition| &condition.relations),
            ),
            true,
        )
    } else {
        String::new()
    };
    let categories = plan
        .categories
        .iter()
        .map(|entry| {
            let requirements = linguini_codegen::PluralRequirements::for_relations(
                entry
                    .rule
                    .conditions
                    .iter()
                    .flat_map(|condition| &condition.relations),
            );
            let operands = if native_integer_value {
                String::new()
            } else {
                bindings.emit(&requirements, false)
            };
            let moduli = take_moduli(&requirements);
            let test = predicate::rule(&entry.rule, |relation| {
                relation_test(relation, integer_tail_digits, numbers, false)
            });
            context! { name => &entry.category, test, operands, moduli }
        })
        .collect::<Vec<_>>();
    crate::templates::render(
        "plural",
        context! {
            name => function_name, exported, categories, guards, fallback,
            constant_numeric_result, integral_guard, no_visible_fraction,
            native_integer_modulus, native_integer_value, native_fractional_other, integer_input,
        },
    )
}

fn take_moduli(
    requirements: &linguini_codegen::PluralRequirements,
    integer_tail_digits: Option<usize>,
    numbers: NumericOperands,
    defined: &mut Vec<String>,
) -> Vec<minijinja::Value> {
    requirements
        .moduli()
        .iter()
        .filter_map(|expression| {
            let name = modulo_name(
                expression.operand,
                expression.modulo,
                numbers.tail_digits(expression.operand, integer_tail_digits),
            )?;
            if defined.contains(&name) {
                return None;
            }
            defined.push(name.clone());
            Some(context! {
                name,
                binding => operand_binding(expression.operand, integer_tail_digits.is_some()),
                modulo => expression.modulo,
                bigint => numbers.bigint(expression.operand),
            })
        })
        .collect()
}

fn relation_test(
    relation: &Relation,
    integer_tail_digits: Option<usize>,
    numbers: NumericOperands,
    invert: bool,
) -> predicate::Test {
    let operand = relation.expression.operand;
    let modulo = modulo_name(
        operand,
        relation.expression.modulo,
        numbers.tail_digits(operand, integer_tail_digits),
    );
    let value = modulo
        .as_deref()
        .unwrap_or_else(|| operand_binding(operand, integer_tail_digits.is_some()));
    predicate::classifier(relation, value, numbers.bigint(operand), invert)
}

fn modulo_name(
    operand: Operand,
    modulo: Option<u64>,
    tail_digits: Option<usize>,
) -> Option<String> {
    modulo
        .filter(|value| *value != 0)
        .filter(|value| {
            // The selected decimal suffix is already smaller than its largest modulus.
            !tail_digits.is_some_and(|digits| *value == 10_u64.pow(digits as u32))
        })
        .map(|value| {
            format!(
                "{}Modulo{value}",
                operand_binding(operand, tail_digits.is_some())
            )
        })
}

fn operand_binding(operand: Operand, integer_tail: bool) -> &'static str {
    match operand {
        Operand::N | Operand::I if integer_tail => "integerTail",
        Operand::N | Operand::I => "integerValue",
        Operand::V => "visibleFractionDigits",
        Operand::W => "significantFractionDigits",
        Operand::F => "fractionValue",
        Operand::T => "significantFractionValue",
        Operand::C | Operand::E => "compactExponent",
    }
}

#[cfg(test)]
mod tests;

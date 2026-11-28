//! Build-time CLDR plural-rule lowering for canonical runtime templates.

use linguini_cldr::{Operand, PluralRules, Relation, RelationOperator};
use minijinja::context;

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

    fn context(self) -> minijinja::Value {
        context! {integer => self.integer, fraction => self.fraction, significant_fraction => self.significant_fraction,
        fraction_tail_digits => self.fraction_tail_digits, significant_fraction_tail_digits => self.significant_fraction_tail_digits}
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
    let requirements = linguini_codegen::PluralRequirements::for_relations(
        plan.guards.iter().chain(
            plan.categories
                .iter()
                .flat_map(|category| &category.rule.conditions)
                .flat_map(|condition| &condition.relations),
        ),
    );
    let integer_tail_digits = requirements.integer_tail_digits();
    let numbers = NumericOperands::for_requirements(&requirements);
    let integer_tail = integer_tail_digits.is_some();
    let native_integer_modulus = plan
        .integer_input_suffix_modulus()
        .filter(|_| integer_tail_digits.is_some_and(|digits| digits <= 15));
    let native_fractional_other =
        native_integer_modulus.is_some() && plan.requires_zero_visible_fraction();
    let mut defined_moduli = Vec::new();
    let mut defined_operations = Vec::new();
    let mut take_operations = |requirements: &linguini_codegen::PluralRequirements| {
        let mut operations = requirements
            .operands()
            .iter()
            .flat_map(|operand| {
                operand_operations(
                    *operand,
                    integer_tail,
                    numbers.fraction_tail_digits.is_some(),
                )
            })
            .copied()
            .filter(|operation| {
                if defined_operations.contains(operation) {
                    false
                } else {
                    defined_operations.push(*operation);
                    true
                }
            })
            .collect::<Vec<_>>();
        // Reuse a fraction required by another operand when it is already available.
        // N alone only needs a nonzero-digit test, without zero-padding an expanded value.
        if operations.contains(&"has_fraction") {
            if defined_operations.contains(&"fraction_value")
                && numbers.fraction_tail_digits.is_none()
            {
                operations.push("fraction_value_for_predicate");
            } else if defined_operations.contains(&"trimmed_fraction") {
                operations.push("trimmed_fraction_for_predicate");
            } else if defined_operations.contains(&"fraction") {
                operations.push("fraction_for_predicate");
            }
        }
        operations
    };
    let mut take_moduli = |requirements: &linguini_codegen::PluralRequirements| {
        requirements
            .moduli()
            .iter()
            .filter_map(|expression| {
                let name = modulo_name(
                    expression.operand,
                    expression.modulo,
                    numbers.tail_digits(expression.operand, integer_tail_digits),
                )?;
                if defined_moduli.contains(&name) {
                    return None;
                }
                defined_moduli.push(name.clone());
                Some(context! {
                    name, binding => operand_binding(expression.operand, integer_tail),
                    modulo => expression.modulo,
                    bigint => numbers.bigint(expression.operand),
                })
            })
            .collect::<Vec<_>>()
    };
    let guards = plan
        .guards
        .iter()
        .map(|relation| {
            let requirements = linguini_codegen::PluralRequirements::for_relations([relation]);
            let operations = take_operations(&requirements);
            let moduli = take_moduli(&requirements);
            context! { relation => relation_context(relation, integer_tail_digits, numbers), operations, moduli }
        })
        .collect::<Vec<_>>();
    let integer_input_operations = if native_integer_modulus.is_some() {
        take_operations(&linguini_codegen::PluralRequirements::for_relations(
            plan.categories
                .iter()
                .flat_map(|category| &category.rule.conditions)
                .flat_map(|condition| &condition.relations),
        ))
    } else {
        Vec::new()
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
            let operations = take_operations(&requirements);
            let moduli = take_moduli(&requirements);
            let conditions = entry
                .rule
                .conditions
                .iter()
                .map(|condition| {
                    condition
                        .relations
                        .iter()
                        .map(|relation| relation_context(relation, integer_tail_digits, numbers))
                        .collect::<Vec<_>>()
                })
                .collect::<Vec<_>>();
            context! { name => &entry.category, conditions, operations, moduli }
        })
        .collect::<Vec<_>>();
    crate::templates::render(
        "plural",
        context! {
            name => function_name, exported, categories, guards, integer_tail_digits, numbers => numbers.context(), fallback, constant_numeric_result, native_integer_modulus, native_fractional_other, integer_input_operations,
        },
    )
}

fn relation_context(
    relation: &Relation,
    integer_tail_digits: Option<usize>,
    numbers: NumericOperands,
) -> minijinja::Value {
    predicate_context(
        relation,
        operand_name(relation.expression.operand),
        operand_binding(relation.expression.operand, integer_tail_digits.is_some()),
        modulo_name(
            relation.expression.operand,
            relation.expression.modulo,
            numbers.tail_digits(relation.expression.operand, integer_tail_digits),
        ),
        numbers.bigint(relation.expression.operand),
    )
}

pub(crate) fn integer_relation_context(
    relation: &Relation,
    binding: &str,
    modulo_name: Option<String>,
) -> minijinja::Value {
    predicate_context(relation, "i", binding, modulo_name, false)
}

fn predicate_context(
    relation: &Relation,
    operand: &str,
    binding: &str,
    modulo_name: Option<String>,
    bigint: bool,
) -> minijinja::Value {
    let ranges = relation
        .ranges
        .ranges
        .iter()
        .map(|range| {
            context! { start => range.start, end => range.end }
        })
        .collect::<Vec<_>>();
    context! {
        operand, binding, modulo_name, bigint,
        allow_fraction => matches!(relation.operator, RelationOperator::Within | RelationOperator::NotWithin),
        negated => matches!(relation.operator, RelationOperator::NotEqual | RelationOperator::NotIn | RelationOperator::NotWithin),
        ranges,
    }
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

fn operand_operations(
    operand: Operand,
    integer_tail: bool,
    fraction_tail: bool,
) -> &'static [&'static str] {
    match operand {
        Operand::N if integer_tail => &["digits", "integer_tail", "has_fraction"],
        Operand::I if integer_tail => &["digits", "integer_tail"],
        Operand::N => &["digits", "integer", "integer_value", "has_fraction"],
        Operand::I => &["digits", "integer", "integer_value"],
        Operand::V => &["visible_fraction_digits"],
        Operand::W => &[
            "digits",
            "fraction",
            "trimmed_fraction",
            "significant_fraction_digits",
        ],
        Operand::F if fraction_tail => &["digits", "fraction_value"],
        Operand::F => &["digits", "fraction", "fraction_value"],
        Operand::T => &[
            "digits",
            "fraction",
            "trimmed_fraction",
            "significant_fraction_value",
        ],
        Operand::C | Operand::E => &["compact_exponent"],
    }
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

fn operand_name(operand: Operand) -> &'static str {
    match operand {
        Operand::N => "n",
        Operand::I => "i",
        Operand::V => "v",
        Operand::W => "w",
        Operand::F => "f",
        Operand::T => "t",
        Operand::C => "c",
        Operand::E => "e",
    }
}

#[cfg(test)]
mod tests;

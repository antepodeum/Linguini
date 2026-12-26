//! Backend-independent demand analysis for compiled CLDR plural predicates.

mod decimal;
mod integral;
pub(crate) use decimal::project_decimal_plural;
pub use decimal::DecimalPluralBranches;

use linguini_cldr::{
    Operand, OperandExpression, PluralCategoryRule, PluralOperands, PluralRule, PluralRules,
    Relation,
};

/// Ordered category decisions with a shared conjunction prefix evaluated once.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PluralDecisionPlan {
    pub guards: Vec<Relation>,
    pub categories: Vec<PluralCategoryRule>,
}

impl PluralDecisionPlan {
    /// Keep only distinctions observed by every consumer of this classifier.
    /// Earlier overlapping rules retain their precedence even when their category
    /// itself is unobserved. Failure to prove disjointness keeps the rule.
    pub fn for_category_demand(rules: &PluralRules, demand: &crate::PluralCategoryDemand) -> Self {
        let mut plan = Self::for_rules(rules);
        let crate::PluralCategoryDemand::Categories(required) = demand else {
            return plan;
        };
        if required.contains("other") {
            return plan;
        }
        let Some(last) = plan
            .categories
            .iter()
            .rposition(|category| required.contains(&category.category))
        else {
            plan.guards.clear();
            plan.categories.clear();
            return plan;
        };
        plan.categories.truncate(last + 1);
        let categories = &plan.categories;
        plan.categories = categories
            .iter()
            .enumerate()
            .filter(|(index, category)| {
                required.contains(&category.category)
                    || categories[index + 1..].iter().any(|later| {
                        required.contains(&later.category)
                            && !rules_are_disjoint(&category.rule, &later.rule)
                    })
            })
            .map(|(_, category)| category.clone())
            .collect();
        plan
    }

    /// The first guard rejects nonintegral values but admits spellings like `1.00`.
    pub fn starts_with_integral_guard(&self) -> bool {
        self.guards
            .first()
            .is_some_and(integral::significant_fraction_zero)
    }

    /// Every non-default category requires a value with no visible fractional digits.
    /// Modulo and negated guards do not prove this restriction.
    pub fn requires_zero_visible_fraction(&self) -> bool {
        self.zero_visible_fraction_guard().is_some()
    }

    /// The guard a backend can replace with a direct test of the decimal spelling.
    pub fn zero_visible_fraction_guard(&self) -> Option<usize> {
        self.guards.iter().position(|relation| {
            relation.expression.operand == Operand::V && integral::requires_zero(relation)
        })
    }

    /// A native integer with zero fractional/compact operands can use this suffix directly.
    /// Backends must bound their input representation and supported modulus precision.
    pub fn integer_input_suffix_modulus(&self) -> Option<u64> {
        if self
            .guards
            .iter()
            .any(|relation| matches!(relation.expression.operand, Operand::N | Operand::I))
        {
            return None;
        }
        let zero = linguini_cldr::PluralOperands::parse("0").expect("valid zero operands");
        let guard = linguini_cldr::PluralRule {
            conditions: vec![linguini_cldr::Condition {
                relations: self.guards.clone(),
            }],
        };
        if !guard.matches(&zero) {
            return None;
        }
        let relations = self
            .categories
            .iter()
            .flat_map(|category| &category.rule.conditions)
            .flat_map(|condition| &condition.relations)
            .collect::<Vec<_>>();
        if relations
            .iter()
            .any(|relation| relation.expression.operand != Operand::I)
        {
            return None;
        }
        let digits = PluralRequirements::for_relations(relations).integer_tail_digits()?;
        10_u64.checked_pow(digits as u32)
    }

    /// Prove that the categories cover every integer residue after the guards.
    /// Only integer operands with nonzero moduli form the finite domain used here.
    /// Large periods and other operands conservatively retain the fallback test.
    pub fn has_exhaustive_integer_categories(&self) -> bool {
        all_integer_residues(
            self.categories.iter().map(|category| &category.rule),
            |operands| {
                self.categories
                    .iter()
                    .any(|category| category.rule.matches(operands))
            },
        )
    }

    pub fn for_rules(rules: &PluralRules) -> Self {
        let mut categories = rules
            .categories
            .iter()
            .filter(|category| category.category != "other")
            .cloned()
            .collect::<Vec<_>>();
        project_fraction_zero_tests(&mut categories);
        let integral_guard = integral::project(&mut categories);
        let mut terms = categories
            .iter()
            .flat_map(|category| &category.rule.conditions);
        let mut guards = terms
            .next()
            .map(|term| term.relations.clone())
            .unwrap_or_default();
        let mut term_count = 1;
        for term in terms {
            term_count += 1;
            let shared = guards
                .iter()
                .zip(&term.relations)
                .take_while(|(a, b)| a == b)
                .count();
            guards.truncate(shared);
        }
        if term_count < 2 {
            guards.clear();
        }
        for term in categories
            .iter_mut()
            .flat_map(|category| &mut category.rule.conditions)
        {
            if term_count == 1 {
                guards.extend(integral::take_visible_fraction_guard(&mut term.relations));
            } else {
                term.relations.drain(..guards.len());
            }
        }
        if let Some(integral_guard) = integral_guard {
            guards.insert(0, integral_guard);
        }
        Self { guards, categories }
    }
}

/// A fraction integer is zero exactly when it has no significant fractional digits.
/// Separate that whole-value fact only when it enables an otherwise decimal-modulo suffix.
fn project_fraction_zero_tests(categories: &mut [PluralCategoryRule]) {
    let projected = [Operand::F, Operand::T]
        .into_iter()
        .filter(|operand| {
            let mut zero = false;
            let mut modulo = false;
            let valid = categories
                .iter()
                .flat_map(|category| &category.rule.conditions)
                .flat_map(|condition| &condition.relations)
                .filter(|relation| relation.expression.operand == *operand)
                .all(|relation| {
                    if relation.expression.modulo.is_some() {
                        modulo = true;
                        decimal_modulo_digits(relation.expression.modulo).is_some()
                    } else {
                        let zero_only = !relation.ranges.ranges.is_empty()
                            && relation
                                .ranges
                                .ranges
                                .iter()
                                .all(|range| range.start == 0 && range.end == 0);
                        zero |= zero_only;
                        zero_only
                    }
                });
            valid && zero && modulo
        })
        .collect::<Vec<_>>();
    for relation in categories
        .iter_mut()
        .flat_map(|category| &mut category.rule.conditions)
        .flat_map(|condition| &mut condition.relations)
    {
        if relation.expression.modulo.is_none() && projected.contains(&relation.expression.operand)
        {
            relation.expression.operand = Operand::W;
        }
    }
}

fn rules_are_disjoint(a: &PluralRule, b: &PluralRule) -> bool {
    use linguini_cldr::RelationOperator::{Equal, In, Within};
    a.conditions.iter().all(|a| {
        b.conditions.iter().all(|b| {
            a.relations.iter().any(|a| {
                b.relations.iter().any(|b| {
                    a.expression == b.expression
                        && matches!(a.operator, Equal | In | Within)
                        && matches!(b.operator, Equal | In | Within)
                        && a.ranges.ranges.iter().all(|a| {
                            b.ranges
                                .ranges
                                .iter()
                                .all(|b| a.end < b.start || b.end < a.start)
                        })
                })
            })
        })
    }) || all_integer_residues([a, b], |operands| {
        !a.matches(operands) || !b.matches(operands)
    })
}

// A complete period also covers exclusions and comparisons with different moduli.
// If the rules depend on anything else, keep the original ordered decisions.
fn all_integer_residues<'a>(
    rules: impl IntoIterator<Item = &'a PluralRule>,
    mut predicate: impl FnMut(&PluralOperands) -> bool,
) -> bool {
    let Some(period) = integer_period(rules) else {
        return false;
    };
    let mut operands = PluralOperands::parse("0").expect("valid zero operand");
    (0..period).all(|integer| {
        operands.i = integer;
        predicate(&operands)
    })
}

fn integer_period<'a>(rules: impl IntoIterator<Item = &'a PluralRule>) -> Option<u64> {
    let mut period = 1_u64;
    for relation in rules
        .into_iter()
        .flat_map(|rule| &rule.conditions)
        .flat_map(|condition| &condition.relations)
    {
        if relation.expression.operand != Operand::I {
            return None;
        }
        let modulo = relation.expression.modulo.filter(|&modulo| modulo != 0)?;
        let (mut a, mut b) = (period, modulo);
        while b != 0 {
            (a, b) = (b, a % b);
        }
        period = (period / a).checked_mul(modulo)?;
        if period > 4096 {
            return None;
        }
    }
    Some(period)
}

/// Operands and reusable modulo operations needed by the non-fallback rules.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PluralRequirements {
    operands: Vec<Operand>,
    moduli: Vec<OperandExpression>,
    tail_digits: [Option<usize>; 3],
    // `n`/`i` share integer storage; `f` and `t` retain independent bounds.
    comparison_bounds: [Option<u64>; 3],
}

impl PluralRequirements {
    pub fn for_rules(rules: &PluralRules) -> Self {
        Self::for_relations(
            rules
                .categories
                .iter()
                .filter(|category| category.category != "other")
                .flat_map(|category| &category.rule.conditions)
                .flat_map(|condition| &condition.relations),
        )
    }

    pub fn for_relations<'a>(relations: impl IntoIterator<Item = &'a Relation>) -> Self {
        let mut requirements = Self::default();
        let mut tail_digits = [Some(0); 3];
        let mut comparison_bounds = [Some(0); 3];
        for relation in relations {
            let operand = relation.expression.operand;
            if let Some(group) = comparison_group(operand) {
                tail_digits[group] = tail_digits[group].and_then(|digits| {
                    decimal_modulo_digits(relation.expression.modulo)
                        .map(|needed| digits.max(needed))
                });
                comparison_bounds[group] = comparison_bounds[group].and_then(|bound| {
                    relation.expression.modulo.is_none().then(|| {
                        relation
                            .ranges
                            .ranges
                            .iter()
                            .fold(bound, |bound, range| bound.max(range.start).max(range.end))
                    })
                });
            }
            if !requirements.operands.contains(&operand) {
                requirements.operands.push(operand);
            }
            if relation.expression.modulo.is_some_and(|modulo| modulo != 0)
                && !requirements.moduli.contains(&relation.expression)
            {
                requirements.moduli.push(relation.expression.clone());
            }
        }
        requirements.tail_digits = tail_digits.map(|digits| digits.filter(|digits| *digits > 0));
        for operand in &requirements.operands {
            if let Some(group) = comparison_group(*operand) {
                requirements.comparison_bounds[group] = comparison_bounds[group];
            }
        }
        requirements
    }

    pub fn operands(&self) -> &[Operand] {
        &self.operands
    }
    pub fn moduli(&self) -> &[OperandExpression] {
        &self.moduli
    }
    pub fn needs(&self, operand: Operand) -> bool {
        self.operands.contains(&operand)
    }

    /// A bounded decimal integer suffix is sufficient only when every `n`/`i` relation
    /// uses a power-of-ten modulus. Fraction conditions on `n` remain independently required.
    pub fn integer_tail_digits(&self) -> Option<usize> {
        self.operand_tail_digits(Operand::I)
    }

    /// Decimal suffix width when every relation on this storage group uses a power-of-ten
    /// modulus. `n`/`i` share a group; `f` and `t` are independent. Whole-fraction nonzero and
    /// visible/significant digit-count tests cannot use the projected suffix.
    pub fn operand_tail_digits(&self, operand: Operand) -> Option<usize> {
        comparison_group(operand).and_then(|group| self.tail_digits[group])
    }

    /// Largest integer comparison endpoint when no `n`/`i` relation uses a modulus.
    /// A backend can avoid an arbitrary-precision integer if its representation is exact
    /// through this bound and larger non-negative inputs always remain above the bound.
    /// Fractional operands and `n`'s nonzero-fraction checks remain independently required.
    pub fn integer_comparison_bound(&self) -> Option<u64> {
        self.operand_comparison_bound(Operand::I)
    }

    /// Fixed comparison bound for an integer-valued storage operand without a modulus.
    /// `n` and `i` share their integer part; `f` and `t` have independent requirements.
    /// Unneeded storage groups, modulo requirements, and other operand kinds return `None`.
    pub fn operand_comparison_bound(&self, operand: Operand) -> Option<u64> {
        comparison_group(operand).and_then(|group| self.comparison_bounds[group])
    }
}

fn comparison_group(operand: Operand) -> Option<usize> {
    match operand {
        Operand::N | Operand::I => Some(0),
        Operand::F => Some(1),
        Operand::T => Some(2),
        _ => None,
    }
}

fn decimal_modulo_digits(modulo: Option<u64>) -> Option<usize> {
    let mut modulo = modulo?;
    let mut digits = 0;
    while modulo > 1 && modulo % 10 == 0 {
        modulo /= 10;
        digits += 1;
    }
    (modulo == 1 && digits > 0).then_some(digits)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn category_demand_preserves_ordered_outcomes_including_overlapping_rules() {
        use crate::PluralCategoryDemand;
        let mut families = [
            "en", "ru", "fr", "ar", "cy", "br", "ga", "gd", "kw", "lt", "lv", "mt", "ro", "sl",
            "dsb", "pl", "cs", "sk", "is", "mk", "he", "pt", "es", "ja",
        ]
        .into_iter()
        .map(|locale| linguini_cldr::built_in_plural_rules(locale).unwrap())
        .collect::<Vec<_>>();
        for (early, late) in [
            ("n within 0..5", "n within 1..3"),
            ("n = 0", "n = 1"),
            ("n != 2", "n within 1..3"),
            ("n = 0 or n = 3", "n within 1..3"),
            ("n = 0 or n % 3 within 1,2", "n in 3..6 and n % 3 != 1"),
            ("n % 3 within 1..2 and n != 1", "n not within 2..3"),
            ("f = 0 and n = 1", "v % 2 = 0 and n within 1..3"),
            ("n != 2 and n = 1", "n within 1,3..5 or n not in 1..3"),
        ] {
            families.push(PluralRules {
                locale: early.into(),
                categories: [("zero", early), ("one", late)]
                    .into_iter()
                    .map(|(category, source)| PluralCategoryRule {
                        category: category.into(),
                        source: source.into(),
                        rule: linguini_cldr::parse_plural_rule(source).unwrap(),
                    })
                    .collect(),
            });
        }
        let samples = (0..=200)
            .map(|value| value.to_string())
            .chain(
                [
                    "0.0", "1.0", "1.2", "1.20", "2.5", "11.00", "1c6", "1.2c6", "1000000",
                ]
                .into_iter()
                .map(String::from),
            )
            .map(|value| linguini_cldr::PluralOperands::parse(&value).unwrap())
            .collect::<Vec<_>>();
        let keys = ["zero", "one", "two", "few", "many"];
        for rules in families {
            for mask in 0..32 {
                let required = keys
                    .iter()
                    .enumerate()
                    .filter(|(index, _)| mask & (1 << index) != 0)
                    .map(|(_, key)| (*key).to_owned())
                    .collect::<std::collections::BTreeSet<_>>();
                let plan = PluralDecisionPlan::for_category_demand(
                    &rules,
                    &PluralCategoryDemand::Categories(required.clone()),
                );
                for operands in &samples {
                    let full = rules
                        .categories
                        .iter()
                        .find(|category| category.rule.matches(operands))
                        .map_or("other", |category| category.category.as_str());
                    let guards = linguini_cldr::PluralRule {
                        conditions: vec![linguini_cldr::Condition {
                            relations: plan.guards.clone(),
                        }],
                    };
                    let reduced = if guards.matches(operands) {
                        plan.categories
                            .iter()
                            .find(|category| category.rule.matches(operands))
                            .map_or("other", |category| category.category.as_str())
                    } else {
                        "other"
                    };
                    assert_eq!(
                        required.contains(full).then_some(full),
                        required.contains(reduced).then_some(reduced),
                        "{}/{mask}/{operands:?}",
                        rules.locale
                    );
                }
            }
        }
        let rules = linguini_cldr::built_in_plural_rules("ru").unwrap();
        let demand = PluralCategoryDemand::Categories(["one".into()].into());
        let plan = PluralDecisionPlan::for_category_demand(&rules, &demand);
        assert_eq!(
            plan.categories
                .iter()
                .map(|category| category.category.as_str())
                .collect::<Vec<_>>(),
            ["one"]
        );
        assert_eq!(plan.integer_input_suffix_modulus(), Some(100));
    }

    #[test]
    fn disjoint_integer_rules_respect_exclusions_and_the_full_joint_period() {
        let rule = |source| linguini_cldr::parse_plural_rule(source).unwrap();
        let few = rule("i % 10 = 2..4 and i % 100 != 12..14");
        assert!(rules_are_disjoint(&few, &rule("i % 100 = 12..14")));
        assert!(!rules_are_disjoint(&few, &rule("i % 100 = 92..94")));
        assert!(!rules_are_disjoint(&rule("i % 4 = 3"), &rule("i % 5 = 4")));
        assert!(!rules_are_disjoint(&few, &rule("v = 1")));
        assert!(!rules_are_disjoint(&few, &rule("i % 10000 = 11")));
    }

    #[test]
    fn zero_visible_fraction_proof_rejects_permissive_or_negated_guards() {
        for (source, expected) in [
            ("v = 0", true),
            ("v in 0", true),
            ("v within 0..0", true),
            ("e = 0 and v = 0", true),
            ("v within 0..1", false),
            ("v != 0", false),
            ("v not in 0", false),
            ("v % 2 = 0", false),
            ("f = 0", false),
            ("", false),
        ] {
            let plan = PluralDecisionPlan {
                guards: linguini_cldr::parse_plural_rule(source)
                    .unwrap()
                    .conditions
                    .into_iter()
                    .flat_map(|condition| condition.relations)
                    .collect(),
                categories: vec![],
            };
            assert_eq!(plan.requires_zero_visible_fraction(), expected, "{source}");
        }
    }

    #[test]
    fn proves_native_integer_suffixes_only_when_zero_fractional_guards_hold() {
        use linguini_cldr::parse_plural_rule;
        for locale in ["ru", "uk"] {
            let plan = PluralDecisionPlan::for_rules(
                &linguini_cldr::built_in_plural_rules(locale).unwrap(),
            );
            assert_eq!(plan.integer_input_suffix_modulus(), Some(100), "{locale}");
        }
        for (guards, source, expected) in [
            ("", "i % 100 = 1", Some(100)),
            (
                "v = 0 and w = 0 and f = 0 and t = 0 and c = 0 and e = 0",
                "i % 10 = 1 or i % 100 = 2",
                Some(100),
            ),
            ("v within 0..1 and e != 1", "i % 10 = 1", Some(10)),
            ("v = 1", "i % 10 = 1", None),
            ("c != 0", "i % 10 = 1", None),
            ("i = 0", "i % 10 = 1", None),
            ("n % 10 = 0", "i % 10 = 1", None),
            ("", "n % 10 = 1", None),
            ("", "i % 10 = 1 and v = 0", None),
            ("", "i % 10 = 1 or f = 0", None),
            ("", "i = 1", None),
            ("", "i % 20 = 1", None),
            ("", "i % 0 = 1", None),
            ("", "i % 1 = 0", None),
            ("", "", None),
            ("", "i % 10000000000000000000 = 1", Some(10_u64.pow(19))),
        ] {
            let plan = PluralDecisionPlan {
                guards: parse_plural_rule(guards)
                    .unwrap()
                    .conditions
                    .into_iter()
                    .flat_map(|condition| condition.relations)
                    .collect(),
                categories: vec![PluralCategoryRule {
                    category: "one".to_owned(),
                    source: source.to_owned(),
                    rule: parse_plural_rule(source).unwrap(),
                }],
            };
            assert_eq!(
                plan.integer_input_suffix_modulus(),
                expected,
                "{guards}; {source}"
            );
        }
    }

    #[test]
    fn proves_full_integer_periods_without_inferring_other_operand_domains() {
        use linguini_cldr::parse_plural_rule;
        let plan = |sources: &[&str]| {
            PluralDecisionPlan::for_rules(&PluralRules {
                locale: "test".to_owned(),
                categories: sources
                    .iter()
                    .enumerate()
                    .map(|(index, source)| PluralCategoryRule {
                        category: index.to_string(),
                        source: (*source).to_owned(),
                        rule: parse_plural_rule(source).unwrap(),
                    })
                    .collect(),
            })
        };
        for locale in ["ru", "uk"] {
            assert!(PluralDecisionPlan::for_rules(
                &linguini_cldr::built_in_plural_rules(locale).unwrap()
            )
            .has_exhaustive_integer_categories());
        }
        for sources in [
            vec!["i % 1 = 0"],
            vec!["v = 0 and i % 2 = 0", "v = 0 and i % 2 != 0"],
            vec![
                "i % 6 = 0",
                "i % 10 = 0",
                "i % 30 not in 0,6,10,12,18,20,24",
            ],
        ] {
            assert!(plan(&sources).has_exhaustive_integer_categories());
        }
        for sources in [
            vec![],
            vec![""],
            vec!["i % 2 = 0"],
            vec!["n % 2 = 0", "n % 2 != 0"],
            vec!["i = 1", "i != 1"],
            vec!["i % 0 = 0", "i % 0 != 0"],
            vec!["v = 0", "v != 0"],
            vec!["i % 4097 = 0", "i % 4097 != 0"],
            vec!["i % 4096 = 0", "i % 4095 != 0"],
            vec!["i % 18446744073709551615 = 0"],
        ] {
            assert!(!plan(&sources).has_exhaustive_integer_categories());
        }
    }

    #[test]
    fn discovers_only_used_operands_and_deduplicates_moduli() {
        let rules = linguini_cldr::built_in_plural_rules("ru").unwrap();
        let plan = PluralDecisionPlan::for_rules(&rules);
        assert_eq!(plan.guards.len(), 1);
        assert_eq!(plan.guards[0].expression.operand, Operand::V);
        assert!(plan
            .categories
            .iter()
            .flat_map(|category| &category.rule.conditions)
            .flat_map(|condition| &condition.relations)
            .all(|relation| relation.expression.operand == Operand::I));
        let arabic =
            PluralDecisionPlan::for_rules(&linguini_cldr::built_in_plural_rules("ar").unwrap());
        assert_eq!(
            arabic.guards,
            linguini_cldr::parse_plural_rule("w = 0")
                .unwrap()
                .conditions[0]
                .relations
        );
        assert!(arabic
            .categories
            .iter()
            .flat_map(|category| &category.rule.conditions)
            .flat_map(|term| &term.relations)
            .all(|relation| relation.expression.operand == Operand::I));
        let english =
            PluralDecisionPlan::for_rules(&linguini_cldr::built_in_plural_rules("en").unwrap());
        assert_eq!(
            english.guards,
            linguini_cldr::parse_plural_rule("v = 0")
                .unwrap()
                .conditions[0]
                .relations
        );
        assert_eq!(
            english.categories[0].rule,
            linguini_cldr::parse_plural_rule("i = 1").unwrap()
        );
        assert!(PluralDecisionPlan::for_rules(
            &linguini_cldr::built_in_plural_rules("ja").unwrap()
        )
        .guards
        .is_empty());
        let requirements = PluralRequirements::for_rules(&rules);
        assert_eq!(requirements.integer_tail_digits(), Some(2));
        assert_eq!(requirements.operands(), [Operand::V, Operand::I]);
        assert_eq!(
            requirements.moduli(),
            [
                OperandExpression {
                    operand: Operand::I,
                    modulo: Some(10)
                },
                OperandExpression {
                    operand: Operand::I,
                    modulo: Some(100)
                },
            ]
        );
        assert_eq!(requirements, PluralRequirements::for_rules(&rules));
        assert_eq!(
            PluralRequirements::for_rules(&linguini_cldr::built_in_plural_rules("ja").unwrap()),
            PluralRequirements::default()
        );
    }

    #[test]
    fn integer_suffix_requires_only_decimal_moduli_across_all_integer_relations() {
        use linguini_cldr::parse_plural_rule;
        for (source, digits) in [
            ("i % 10 = 1", Some(1)),
            ("n % 100 within 1..2 and i % 10 = 1", Some(2)),
            ("i % 10000000000000000000 = 1", Some(19)),
            ("i % 100 = 1 and v = 0", Some(2)),
            ("i % 100 = 1 or n = 1", None),
            ("i = 1 or n % 100 = 1", None),
            ("i % 10 = 1 and n % 3 = 1", None),
            ("i % 0 = 1", None),
            ("i % 1 = 0", None),
            ("n % 20 = 1", None),
            ("f % 100 = 1 or v = 2", None),
            ("", None),
        ] {
            let rule = parse_plural_rule(source).unwrap();
            let requirements = PluralRequirements::for_relations(
                rule.conditions
                    .iter()
                    .flat_map(|condition| &condition.relations),
            );
            assert_eq!(requirements.integer_tail_digits(), digits, "{source}");
        }
    }

    #[test]
    fn fraction_suffix_proofs_cover_all_relations_without_cross_operand_narrowing() {
        for (source, expected) in [
            ("f % 10 = 1", [None, Some(1), None]),
            ("t % 100 = 1", [None, None, Some(2)]),
            ("f % 10 = 1 or f % 100 = 2", [None, Some(2), None]),
            ("f % 10 = 1 or f = 2", [None, None, None]),
            ("t % 100 = 1 or t % 3 = 2", [None, None, None]),
            ("f % 20 = 1", [None, None, None]),
            ("f % 0 = 1", [None, None, None]),
            ("t % 1 = 0", [None, None, None]),
            ("f % 10000000000000000000 = 1", [None, Some(19), None]),
            (
                "n = 1 and f % 100 = 0 and t % 10 = 1",
                [None, Some(2), Some(1)],
            ),
            (
                "i % 10 = 1 and f = 2 and t % 100 = 1",
                [Some(1), None, Some(2)],
            ),
        ] {
            let rule = linguini_cldr::parse_plural_rule(source).unwrap();
            let requirements = PluralRequirements::for_relations(
                rule.conditions
                    .iter()
                    .flat_map(|condition| &condition.relations),
            );
            assert_eq!(
                [Operand::I, Operand::F, Operand::T]
                    .map(|operand| requirements.operand_tail_digits(operand)),
                expected,
                "{source}"
            );
            assert_eq!(requirements.operand_tail_digits(Operand::V), None);
        }
    }

    #[test]
    fn mixed_fraction_zero_tests_keep_whole_value_meaning_while_projecting_moduli() {
        for operand in ["f", "t"] {
            for operator in ["=", "!=", "in", "not in", "within", "not within"] {
                let source = format!("{operand} {operator} 0 or {operand} % 100 = 21");
                let rules = PluralRules {
                    locale: source.clone(),
                    categories: vec![PluralCategoryRule {
                        category: "one".into(),
                        source: source.clone(),
                        rule: linguini_cldr::parse_plural_rule(&source).unwrap(),
                    }],
                };
                let plan = PluralDecisionPlan::for_rules(&rules);
                let requirements = PluralRequirements::for_relations(
                    plan.categories
                        .iter()
                        .flat_map(|category| &category.rule.conditions)
                        .flat_map(|condition| &condition.relations),
                );
                assert!(requirements.needs(Operand::W), "{source}");
                assert_eq!(
                    requirements.operand_tail_digits(if operand == "f" {
                        Operand::F
                    } else {
                        Operand::T
                    }),
                    Some(2),
                    "{source}"
                );
                for value in [
                    "0", "1", "0.0", "1.00", "1.100", "0.01", "0.21", "0.02100", "0.21000",
                    "1.2005c3",
                ] {
                    let operands = linguini_cldr::PluralOperands::parse(value).unwrap();
                    assert_eq!(
                        plan.categories[0].rule.matches(&operands),
                        rules.categories[0].rule.matches(&operands),
                        "{source}/{value}"
                    );
                }
            }
        }
        for source in [
            "t = 0",
            "t = 0 or t % 3 = 1",
            "t = 0 or t % 100 = 21 or t = 1",
            "f = 0 or t % 100 = 21",
        ] {
            let rule = linguini_cldr::parse_plural_rule(source).unwrap();
            let rules = PluralRules {
                locale: source.into(),
                categories: vec![PluralCategoryRule {
                    category: "one".into(),
                    source: source.into(),
                    rule: rule.clone(),
                }],
            };
            assert_eq!(
                PluralDecisionPlan::for_rules(&rules).categories[0].rule,
                rule,
                "{source}"
            );
        }
    }

    #[test]
    fn integer_comparison_bounds_require_unmodded_integer_relations() {
        for (source, expected) in [
            ("i = 1 and v = 0", Some(1)),
            ("n within 1..3 or i != 7", Some(7)),
            ("i = 1 and f % 3 = 2", Some(1)),
            ("n not in 0..9007199254740991", Some(9_007_199_254_740_991)),
            ("i = 9007199254740992", Some(9_007_199_254_740_992)),
            ("i = 18446744073709551615", Some(u64::MAX)),
            ("i % 0 = 1", None),
            ("i % 1 = 0", None),
            ("i = 1 or n % 3 = 2", None),
            ("n % 10 = 1 and i = 1", None),
            ("v = 0 or f = 2", None),
            ("", None),
        ] {
            let rule = linguini_cldr::parse_plural_rule(source).unwrap();
            let requirements = PluralRequirements::for_relations(
                rule.conditions
                    .iter()
                    .flat_map(|condition| &condition.relations),
            );
            assert_eq!(
                requirements.integer_comparison_bound(),
                expected,
                "{source}"
            );
        }
    }

    #[test]
    fn fraction_comparison_bounds_are_independent_of_integer_and_other_fraction_operands() {
        for (source, expected) in [
            ("n = 1 and f % 3 = 2 and t = 7", [Some(1), None, Some(7)]),
            ("i % 3 = 1 and f = 2", [None, Some(2), None]),
            ("f = 1 or f % 10 = 1", [None, None, None]),
            (
                "f = 9007199254740991 and t = 9007199254740992",
                [
                    None,
                    Some(9_007_199_254_740_991),
                    Some(9_007_199_254_740_992),
                ],
            ),
            ("t within 1..3 and f != 0", [None, Some(0), Some(3)]),
            ("w = 1 and v = 2", [None, None, None]),
        ] {
            let rule = linguini_cldr::parse_plural_rule(source).unwrap();
            let requirements = PluralRequirements::for_relations(
                rule.conditions
                    .iter()
                    .flat_map(|condition| &condition.relations),
            );
            assert_eq!(
                [Operand::I, Operand::F, Operand::T]
                    .map(|operand| requirements.operand_comparison_bound(operand)),
                expected,
                "{source}"
            );
            assert_eq!(requirements.integer_comparison_bound(), expected[0]);
        }
    }
}

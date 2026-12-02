//! Lower CLDR relations to direct comparisons shared by classifiers and week wording.

use linguini_cldr::{PluralRule, Relation, RelationOperator};
use minijinja::context;

use crate::templates::PluralPredicateFragment as Fragment;

#[derive(Clone, Copy, PartialEq)]
enum Junction {
    Or,
    And,
}

pub(crate) struct Test {
    pub(super) source: String,
    junction: Option<Junction>,
}

impl Junction {
    fn join(self, mut tests: Vec<Test>) -> Test {
        if tests.len() == 1 {
            return tests.pop().expect("single test");
        }
        let terms = tests
            .into_iter()
            .map(|test| {
                if self == Self::And && test.junction == Some(Self::Or) {
                    Fragment::Group.render(context! { test => test.source })
                } else {
                    test.source
                }
            })
            .collect::<Vec<_>>();
        let fragment = match self {
            Self::And => Fragment::All,
            Self::Or => Fragment::Any,
        };
        Test {
            source: fragment.render(context! { terms => &terms }),
            junction: (!terms.is_empty()).then_some(self),
        }
    }
}

fn fraction(present: bool) -> Test {
    Test {
        source: Fragment::Fraction.render(context! { present }),
        junction: None,
    }
}

pub(crate) fn rule(rule: &PluralRule, mut render: impl FnMut(&Relation) -> Test) -> String {
    let conditions = rule
        .conditions
        .iter()
        .map(|condition| Junction::And.join(condition.relations.iter().map(&mut render).collect()))
        .collect();
    Junction::Or.join(conditions).source
}

pub(crate) fn integer(relation: &Relation, value: &str) -> Test {
    comparison(relation, value, false, false, false)
}

pub(super) fn classifier(relation: &Relation, value: &str, bigint: bool, invert: bool) -> Test {
    comparison(
        relation,
        value,
        bigint,
        relation.expression.operand == linguini_cldr::Operand::N,
        invert,
    )
}

fn comparison(relation: &Relation, value: &str, bigint: bool, decimal: bool, invert: bool) -> Test {
    use Junction::{And, Or};
    use RelationOperator::*;
    let (within, negated) = match relation.operator {
        In | Equal => (false, invert),
        NotIn | NotEqual => (false, !invert),
        Within => (true, invert),
        NotWithin => (true, !invert),
    };
    let ranges = &relation.ranges.ranges;
    // Equality with an integer and membership in an integer range both exclude nonintegers.
    // Inclusive 'within' ranges accept fractions below the upper endpoint.
    let fractional_intervals = decimal && within && ranges.iter().any(|r| r.start != r.end);
    let separate_fraction = decimal && !fractional_intervals;
    let direct_negation = negated && ranges.len() == 1 && !fractional_intervals;
    let mut alternatives = Vec::new();
    for range in ranges {
        let singleton = range.start == range.end;
        let (fragment, junction) = if singleton {
            (Fragment::Equal, None)
        } else if fractional_intervals {
            (Fragment::FractionalInterval, Some(And))
        } else if direct_negation {
            (Fragment::Interval, Some(Or))
        } else {
            (Fragment::Interval, Some(And))
        };
        let source = fragment.render(context! { value, bigint, negated => direct_negation, start => range.start, end => range.end });
        let mut test = Test { source, junction };
        if singleton && fractional_intervals {
            test = And.join(vec![fraction(false), test]);
        }
        alternatives.push(test);
    }
    let mut membership = Or.join(alternatives);
    if negated && !direct_negation {
        membership = Test {
            source: Fragment::Negate.render(context! { test => membership.source }),
            junction: None,
        };
    }
    if separate_fraction {
        let junction = if negated { Or } else { And };
        junction.join(vec![fraction(negated), membership])
    } else {
        membership
    }
}

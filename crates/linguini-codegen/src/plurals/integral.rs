//! Propagate the fact that CLDR's absolute number n has no fractional part.

use linguini_cldr::{
    Operand, OperandExpression, PluralCategoryRule, Range, RangeList, Relation, RelationOperator,
};

fn positive(relation: &Relation) -> bool {
    matches!(
        relation.operator,
        RelationOperator::Equal | RelationOperator::In | RelationOperator::Within
    )
}

pub(super) fn requires_zero(relation: &Relation) -> bool {
    relation.expression.modulo.is_none()
        && positive(relation)
        && !relation.ranges.ranges.is_empty()
        && relation
            .ranges
            .ranges
            .iter()
            .all(|range| range.start == 0 && range.end == 0)
}

/// Even a single conjunction can reject visible fractions before constructing i.
pub(super) fn take_visible_fraction_guard(relations: &mut Vec<Relation>) -> Option<Relation> {
    if !relations.iter().any(|r| r.expression.operand == Operand::I) {
        return None;
    }
    let index = relations
        .iter()
        .position(|r| r.expression.operand == Operand::V && requires_zero(r))?;
    Some(relations.remove(index))
}

/// Zero significant fraction digits (or a zero fraction value) also admits 1.00.
pub(super) fn significant_fraction_zero(relation: &Relation) -> bool {
    matches!(
        relation.expression.operand,
        Operand::W | Operand::F | Operand::T
    ) && requires_zero(relation)
}

fn requires_integer_number(relation: &Relation) -> bool {
    relation.expression.operand == Operand::N
        && match relation.operator {
            RelationOperator::Equal | RelationOperator::In => true,
            RelationOperator::Within => relation
                .ranges
                .ranges
                .iter()
                .all(|range| range.start == range.end),
            RelationOperator::NotEqual | RelationOperator::NotIn | RelationOperator::NotWithin => {
                false
            }
        }
}

fn share_integer_guard(categories: &[PluralCategoryRule]) -> bool {
    let mut terms = categories
        .iter()
        .flat_map(|category| &category.rule.conditions);
    let Some(first) = terms.next().and_then(|term| term.relations.first()) else {
        return false;
    };
    if !requires_integer_number(first) {
        return false;
    }
    // Identical leading relations already share their complete comparison in the plan.
    let mut distinct = false;
    for term in terms {
        let Some(next) = term
            .relations
            .first()
            .filter(|r| requires_integer_number(r))
        else {
            return false;
        };
        distinct |= next != first;
    }
    distinct
}

pub(super) fn project(categories: &mut [PluralCategoryRule]) -> Option<Relation> {
    let share = share_integer_guard(categories);
    for term in categories
        .iter_mut()
        .flat_map(|category| &mut category.rule.conditions)
    {
        let mut integral = share;
        for relation in &mut term.relations {
            if integral {
                if relation.expression.operand == Operand::N {
                    relation.expression.operand = Operand::I;
                }
            } else {
                integral = requires_integer_number(relation)
                    || (matches!(
                        relation.expression.operand,
                        Operand::V | Operand::W | Operand::F | Operand::T
                    ) && requires_zero(relation));
            }
        }
    }
    share.then(|| Relation {
        expression: OperandExpression {
            operand: Operand::W,
            modulo: None,
        },
        operator: RelationOperator::Equal,
        ranges: RangeList {
            ranges: vec![Range { start: 0, end: 0 }],
        },
    })
}

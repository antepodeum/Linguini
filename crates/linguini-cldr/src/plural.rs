use std::fmt::{self, Display};

mod eval;

pub use eval::{evaluate_plural_rule, PluralOperands};

/// The six named cardinal categories in CLDR.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u8)]
pub enum CardinalCategory {
    Zero,
    One,
    Two,
    Few,
    Many,
    Other,
}

impl CardinalCategory {
    pub(crate) const LEN: usize = Self::Other as usize + 1;

    /// Interpret a count spelling at the CLDR data boundary.
    pub fn parse(count: &str) -> Option<Self> {
        Some(match count {
            "zero" => Self::Zero,
            "one" => Self::One,
            "two" => Self::Two,
            "few" => Self::Few,
            "many" => Self::Many,
            "other" => Self::Other,
            _ => return None,
        })
    }

    /// The pinned CLDR spelling for this category.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Zero => "zero",
            Self::One => "one",
            Self::Two => "two",
            Self::Few => "few",
            Self::Many => "many",
            Self::Other => "other",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PluralRule {
    pub conditions: Vec<Condition>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Condition {
    pub relations: Vec<Relation>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Relation {
    pub expression: OperandExpression,
    pub operator: RelationOperator,
    pub ranges: RangeList,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RelationOperator {
    Equal,
    NotEqual,
    In,
    NotIn,
    Within,
    NotWithin,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OperandExpression {
    pub operand: Operand,
    pub modulo: Option<u64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Operand {
    N,
    I,
    V,
    W,
    F,
    T,
    C,
    E,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RangeList {
    pub ranges: Vec<Range>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Range {
    pub start: u64,
    pub end: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PluralParseError {
    pub kind: PluralParseErrorKind,
    /// Byte offset in the original input, including leading whitespace.
    pub offset: usize,
    pub message: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum PluralParseErrorKind {
    EmptyInput,
    InvalidNumber,
    NumericOverflow,
    InvalidRule,
}

impl Display for PluralParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for PluralParseError {}

pub fn parse_plural_rule(source: &str) -> Result<PluralRule, PluralParseError> {
    let rule = source.split_once('@').map_or(source, |(rule, _)| rule);
    let mut cursor = Cursor::new(rule);
    let mut conditions = Vec::new();
    if cursor.peek().is_some() {
        loop {
            let mut relations = vec![parse_relation(&mut cursor)?];
            while cursor.consume("and") {
                relations.push(parse_relation(&mut cursor)?);
            }
            conditions.push(Condition { relations });
            if !cursor.consume("or") {
                break;
            }
        }
    }
    if let Some(token) = cursor.peek() {
        return Err(cursor.error(format!("unexpected token `{token}`")));
    }
    Ok(PluralRule { conditions })
}

fn parse_relation(cursor: &mut Cursor<'_>) -> Result<Relation, PluralParseError> {
    Ok(Relation {
        expression: parse_operand_expression(cursor)?,
        operator: parse_operator(cursor)?,
        ranges: parse_range_list(cursor)?,
    })
}

fn parse_operand_expression(
    cursor: &mut Cursor<'_>,
) -> Result<OperandExpression, PluralParseError> {
    let operand = match cursor.peek() {
        Some("n") => Operand::N,
        Some("i") => Operand::I,
        Some("v") => Operand::V,
        Some("w") => Operand::W,
        Some("f") => Operand::F,
        Some("t") => Operand::T,
        Some("c") => Operand::C,
        Some("e") => Operand::E,
        Some(token) => return Err(cursor.error(format!("expected plural operand, got `{token}`"))),
        None => return Err(cursor.error("expected plural operand")),
    };

    cursor.advance();
    let modulo = if cursor.consume("%") || cursor.consume("mod") {
        Some(cursor.number()?)
    } else {
        None
    };

    Ok(OperandExpression { operand, modulo })
}

fn parse_operator(cursor: &mut Cursor<'_>) -> Result<RelationOperator, PluralParseError> {
    if cursor.consume("is") {
        return Ok(if cursor.consume("not") {
            RelationOperator::NotEqual
        } else {
            RelationOperator::Equal
        });
    }
    if cursor.consume("=") {
        return Ok(RelationOperator::Equal);
    }

    if cursor.consume("!=") {
        return Ok(RelationOperator::NotEqual);
    }

    if cursor.consume("not") {
        if cursor.consume("=") || cursor.consume("is") {
            return Ok(RelationOperator::NotEqual);
        }
        if cursor.consume("in") {
            return Ok(RelationOperator::NotIn);
        }
        if cursor.consume("within") {
            return Ok(RelationOperator::NotWithin);
        }
        return Err(cursor.error("expected relation operator after `not`"));
    }

    if cursor.consume("in") {
        return Ok(RelationOperator::In);
    }

    if cursor.consume("within") {
        return Ok(RelationOperator::Within);
    }

    Err(cursor.error("expected relation operator"))
}

fn parse_range_list(cursor: &mut Cursor<'_>) -> Result<RangeList, PluralParseError> {
    let mut ranges = Vec::new();
    loop {
        let start = cursor.number()?;
        let end = if cursor.consume("..") {
            let offset = cursor.offset();
            let end = cursor.number()?;
            if end < start {
                return Err(error_at(
                    PluralParseErrorKind::InvalidRule,
                    offset,
                    "range end precedes start",
                ));
            }
            end
        } else {
            start
        };
        ranges.push(Range { start, end });

        if !cursor.consume(",") {
            break;
        }
    }

    Ok(RangeList { ranges })
}

pub(crate) fn error_at(
    kind: PluralParseErrorKind,
    offset: usize,
    message: impl Into<String>,
) -> PluralParseError {
    PluralParseError {
        kind,
        offset,
        message: message.into(),
    }
}

struct Cursor<'a> {
    len: usize,
    rest: &'a str,
    token: Option<&'a str>,
}

impl<'a> Cursor<'a> {
    fn new(rule: &'a str) -> Self {
        let rest = rule.trim_start();
        Self {
            len: rule.len(),
            rest,
            token: Self::first_token(rest),
        }
    }

    fn offset(&self) -> usize {
        self.len - self.rest.len()
    }

    fn error(&self, message: impl Into<String>) -> PluralParseError {
        error_at(PluralParseErrorKind::InvalidRule, self.offset(), message)
    }

    fn peek(&self) -> Option<&'a str> {
        self.token
    }

    fn first_token(rest: &'a str) -> Option<&'a str> {
        let len = match rest.as_bytes() {
            [] => return None,
            [b'!', b'=', ..] | [b'.', b'.', ..] => 2,
            [b',' | b'%' | b'=' | b'!' | b'.', ..] => 1,
            _ => rest
                .find(|c: char| c.is_whitespace() || matches!(c, ',' | '%' | '=' | '!' | '.'))
                .unwrap_or(rest.len()),
        };
        Some(&rest[..len])
    }

    fn advance(&mut self) {
        if let Some(token) = self.peek() {
            self.rest = self.rest[token.len()..].trim_start();
            self.token = Self::first_token(self.rest);
        }
    }

    fn consume(&mut self, expected: &str) -> bool {
        if self.peek() != Some(expected) {
            return false;
        }
        self.advance();
        true
    }

    fn number(&mut self) -> Result<u64, PluralParseError> {
        let token = self.peek().ok_or_else(|| self.error("expected number"))?;
        if !token.bytes().all(|byte| byte.is_ascii_digit()) {
            return Err(self.error(format!("expected number, got `{token}`")));
        }
        let value = token.parse().map_err(|_| {
            error_at(
                PluralParseErrorKind::NumericOverflow,
                self.offset(),
                "plural rule number exceeds u64",
            )
        })?;
        self.advance();
        Ok(value)
    }
}

#[cfg(test)]
mod tests {
    use super::{
        evaluate_plural_rule, parse_plural_rule, Operand, PluralOperands, PluralParseErrorKind,
        RelationOperator,
    };

    #[test]
    fn parses_english_plural_rule() {
        let rule = parse_plural_rule("i = 1 and v = 0 @integer 1").expect("parse");

        assert_eq!(rule.conditions.len(), 1);
        assert_eq!(rule.conditions[0].relations.len(), 2);
        assert_eq!(
            rule.conditions[0].relations[0].expression.operand,
            Operand::I
        );
    }

    #[test]
    fn parses_russian_plural_rule_with_modulo_and_ranges() {
        let rule =
            parse_plural_rule("v = 0 and i % 10 = 2..4 and i % 100 != 12..14").expect("parse");

        let relation = &rule.conditions[0].relations[1];
        assert_eq!(relation.expression.operand, Operand::I);
        assert_eq!(relation.expression.modulo, Some(10));
        assert_eq!(relation.ranges.ranges[0].start, 2);
        assert_eq!(relation.ranges.ranges[0].end, 4);
    }

    #[test]
    fn parses_arabic_plural_rule_with_or_and_comma_list() {
        let rule = parse_plural_rule("n % 100 = 3..10 or n = 103, 104").expect("parse");

        assert_eq!(rule.conditions.len(), 2);
        assert_eq!(rule.conditions[1].relations[0].ranges.ranges.len(), 2);
    }

    #[test]
    fn parses_in_within_and_negated_operators() {
        let rule = parse_plural_rule("n in 2..4 and v not within 1, 3").expect("parse");

        assert_eq!(
            rule.conditions[0].relations[0].operator,
            RelationOperator::In
        );
        assert_eq!(
            rule.conditions[0].relations[1].operator,
            RelationOperator::NotWithin
        );
    }

    #[test]
    fn reports_rule_byte_offsets_and_rejects_empty_clauses() {
        for marked in [
            "  |or i=1",
            "i=1 and |",
            "i=1 or |@integer 1",
            "i=1 or |or v=0",
            "i=1 and |and v=0",
            "i=1 or n % |x = 2",
            "  n |! 2",
            "n not |other 3",
            "v = 1, |",
            "n within 3..|",
            "n in 3..|2",
            "n = |+1",
            "n = 1 |extra",
            "n = 1 or\u{2003}|я = 2",
        ] {
            let (before, after) = marked.split_once('|').unwrap();
            let err = parse_plural_rule(&format!("{before}{after}")).unwrap_err();
            assert_eq!(err.kind, PluralParseErrorKind::InvalidRule, "{marked}");
            assert_eq!(err.offset, before.len(), "{marked}");
        }
        for prefix in ["n % ", "i = 1 or v = 2.."] {
            let err = parse_plural_rule(&format!("{prefix}18446744073709551616")).unwrap_err();
            assert_eq!(err.kind, PluralParseErrorKind::NumericOverflow);
            assert_eq!(err.offset, prefix.len());
        }
    }

    #[test]
    fn keeps_conjunction_precedence_and_ignores_samples() {
        let rule = parse_plural_rule(" n is not 1 and v=0 or i%10=3 @integer 3, 13").unwrap();
        assert_eq!(
            rule,
            parse_plural_rule("n!=1 and v = 0 or i mod 10 = 3").unwrap()
        );
        for (input, expected) in [("1", false), ("2", true), ("2.1", false), ("3.1", true)] {
            assert_eq!(evaluate_plural_rule(&rule, input).unwrap(), expected);
        }
    }

    #[test]
    fn extracts_visible_fraction_operands() {
        let operands = PluralOperands::parse("1.2300").expect("operands");

        assert_eq!(operands.i, 1);
        assert_eq!(operands.v, 4);
        assert_eq!(operands.w, 2);
        assert_eq!(operands.f, 2300);
        assert_eq!(operands.t, 23);
    }

    #[test]
    fn rejects_repeated_and_mixed_signs_with_offsets() {
        for source in ["--1", "+-1", "-+1", "++1"] {
            let error = PluralOperands::parse(source).expect_err("malformed sign");

            assert_eq!(error.kind, PluralParseErrorKind::InvalidNumber);
            assert_eq!(error.offset, 1);
        }

        let error = PluralOperands::parse("  +-1 ").expect_err("offset includes whitespace");
        assert_eq!(error.kind, PluralParseErrorKind::InvalidNumber);
        assert_eq!(error.offset, 3);
    }

    #[test]
    fn reports_structured_numeric_overflow() {
        for source in ["18446744073709551616", "0.18446744073709551616", "1c20"] {
            let error = PluralOperands::parse(source).expect_err("u64 overflow");

            assert_eq!(error.kind, PluralParseErrorKind::NumericOverflow);
            assert!(error.offset < source.len());
        }
    }

    #[test]
    fn parses_compact_decimal_operands() {
        let compact = PluralOperands::parse("1.2c6").expect("compact operands");
        assert_eq!(compact.n, "1200000");
        assert_eq!(compact.i, 1_200_000);
        assert_eq!(compact.v, 0);
        assert_eq!(compact.w, 0);
        assert_eq!(compact.f, 0);
        assert_eq!(compact.t, 0);
        assert_eq!(compact.c, 6);
        assert_eq!(compact.e, 6);

        let fractional = PluralOperands::parse("1.20050c3").expect("fractional compact operands");
        assert_eq!(fractional.n, "1200.50");
        assert_eq!(fractional.i, 1_200);
        assert_eq!(fractional.v, 2);
        assert_eq!(fractional.w, 1);
        assert_eq!(fractional.f, 50);
        assert_eq!(fractional.t, 5);
        assert_eq!(fractional.c, 3);
        assert_eq!(fractional.e, 3);

        let e_operand = parse_plural_rule("e = 6").expect("CLDR e operand");
        assert!(evaluate_plural_rule(&e_operand, "1.2c6").expect("compact e operand"));
    }

    #[test]
    fn rejects_malformed_compact_decimal_exponents() {
        for (source, offset) in [
            ("1c", 2),
            ("1c-3", 2),
            ("1c+3", 2),
            ("1c2e3", 3),
            ("1C3", 1),
            ("1e3", 1),
            ("1E3", 1),
        ] {
            let error = PluralOperands::parse(source).expect_err("malformed compact exponent");

            assert_eq!(error.kind, PluralParseErrorKind::InvalidNumber);
            assert_eq!(error.offset, offset);
        }
    }

    #[test]
    fn evaluates_large_and_long_decimal_operands_without_f64() {
        let last_digit = parse_plural_rule("n % 10 = 5").expect("last digit");
        let decimal_remainder = parse_plural_rule("n % 10 within 5..6").expect("decimal remainder");
        let zero = parse_plural_rule("n = 0").expect("zero");

        assert!(evaluate_plural_rule(&last_digit, "18446744073709551615").expect("maximum u64"));
        assert!(!evaluate_plural_rule(&last_digit, "18446744073709551615.1")
            .expect("fraction is not an integer"));
        assert!(
            evaluate_plural_rule(&decimal_remainder, "18446744073709551615.1")
                .expect("exact decimal remainder")
        );

        let tiny = PluralOperands::parse("0.0000000000000000000000000000001")
            .expect("long fraction with representable digits");
        assert_eq!(tiny.i, 0);
        assert_eq!(tiny.v, 31);
        assert_eq!(tiny.f, 1);
        assert!(!zero.matches(&tiny));
    }

    #[test]
    fn empty_rule_does_not_shadow_explicit_categories() {
        let empty = parse_plural_rule("@integer 1").expect("empty fallback rule");

        assert!(!evaluate_plural_rule(&empty, "1").expect("valid operands"));
    }

    #[test]
    fn evaluates_english_plural_examples() {
        let one = parse_plural_rule("i = 1 and v = 0").expect("one");

        assert!(evaluate_plural_rule(&one, "1").expect("matches"));
        assert!(!evaluate_plural_rule(&one, "1.0").expect("does not match"));
        assert!(!evaluate_plural_rule(&one, "2").expect("does not match"));
    }

    #[test]
    fn evaluates_russian_plural_examples() {
        let one = parse_plural_rule("v = 0 and i % 10 = 1 and i % 100 != 11").expect("one");
        let few = parse_plural_rule("v = 0 and i % 10 = 2..4 and i % 100 != 12..14").expect("few");
        let many = parse_plural_rule(
            "v = 0 and i % 10 = 0 or v = 0 and i % 10 = 5..9 or v = 0 and i % 100 = 11..14",
        )
        .expect("many");

        assert!(evaluate_plural_rule(&one, "1").expect("one"));
        assert!(evaluate_plural_rule(&few, "2").expect("few"));
        assert!(evaluate_plural_rule(&many, "5").expect("many"));
        assert!(evaluate_plural_rule(&many, "11").expect("many"));
        assert!(!evaluate_plural_rule(&one, "1.5").expect("fraction"));
    }

    #[test]
    fn evaluates_arabic_plural_examples() {
        let zero = parse_plural_rule("n = 0").expect("zero");
        let one = parse_plural_rule("n = 1").expect("one");
        let two = parse_plural_rule("n = 2").expect("two");
        let few = parse_plural_rule("n % 100 = 3..10").expect("few");
        let many = parse_plural_rule("n % 100 = 11..99").expect("many");

        assert!(evaluate_plural_rule(&zero, "0").expect("zero"));
        assert!(evaluate_plural_rule(&one, "1").expect("one"));
        assert!(evaluate_plural_rule(&two, "2").expect("two"));
        assert!(evaluate_plural_rule(&few, "103").expect("few"));
        assert!(evaluate_plural_rule(&many, "111").expect("many"));
    }
}

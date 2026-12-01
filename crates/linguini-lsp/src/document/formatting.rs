//! Formatter completion from lexer context and the compiler's shared option domains.

use super::{completion, tokens, CompletionCandidate, CompletionKind, LinguiniDocument};
use linguini_core::{formatting::FormatterOption, FormatterKind};
use linguini_syntax::TokenKind;

pub(super) fn completions(
    document: &LinguiniDocument,
    offset: usize,
) -> Option<Vec<CompletionCandidate>> {
    let tokens = tokens(document)
        .into_iter()
        .filter(|token| {
            token.span.start < offset
                && !matches!(
                    token.kind,
                    TokenKind::Whitespace
                        | TokenKind::Newline
                        | TokenKind::Comment(_)
                        | TokenKind::DocComment(_)
                )
        })
        .collect::<Vec<_>>();
    let start = tokens
        .iter()
        .rposition(|token| token.kind == TokenKind::At)?;
    let tail = &tokens[start + 1..];
    if tail.len() <= 1 {
        if tail
            .first()
            .is_none_or(|token| matches!(token.kind, TokenKind::Ident(_)))
        {
            return Some(
                FormatterKind::all()
                    .iter()
                    .map(|kind| completion(kind.as_str(), CompletionKind::Function, "formatter"))
                    .collect(),
            );
        }
        return None;
    }
    let TokenKind::Ident(name) = &tail[0].kind else {
        return None;
    };
    if tail[1].kind != TokenKind::LParen {
        return None;
    }
    let arguments = &tail[2..];
    // Annotation values are bare identifiers or strings; another delimiter ends this context.
    if arguments.iter().any(|token| {
        matches!(
            token.kind,
            TokenKind::RParen
                | TokenKind::LParen
                | TokenKind::At
                | TokenKind::LBrace
                | TokenKind::RBrace
        )
    }) {
        return None;
    }
    let kind = FormatterKind::from_name(name);
    let segment = arguments
        .iter()
        .rposition(|token| token.kind == TokenKind::Comma)
        .map_or(arguments, |index| &arguments[index + 1..]);
    if let Some(equal) = segment
        .iter()
        .position(|token| token.kind == TokenKind::Equals)
    {
        let [option] = &segment[..equal] else {
            return Some(Vec::new());
        };
        let TokenKind::Ident(name) = &option.kind else {
            return Some(Vec::new());
        };
        let Some(option) = FormatterOption::parse(&kind, name) else {
            return Some(Vec::new());
        };
        let values = if option == FormatterOption::CurrencyCode {
            linguini_cldr::compiled_currency_codes().collect::<Vec<_>>()
        } else {
            option.values().to_vec()
        };
        return Some(
            values
                .into_iter()
                .map(|value| completion(value, CompletionKind::EnumMember, option.expected()))
                .collect(),
        );
    }
    let used = arguments
        .windows(2)
        .filter_map(|pair| match (&pair[0].kind, &pair[1].kind) {
            (TokenKind::Ident(name), TokenKind::Equals) => FormatterOption::parse(&kind, name),
            _ => None,
        })
        .collect::<Vec<_>>();
    Some(
        FormatterOption::for_kind(&kind)
            .iter()
            .filter(|option| !used.contains(option))
            .filter(|option| match option {
                FormatterOption::Skeleton => {
                    !used.contains(&FormatterOption::DateStyle)
                        && !used.contains(&FormatterOption::TimeStyle)
                }
                FormatterOption::DateStyle | FormatterOption::TimeStyle => {
                    !used.contains(&FormatterOption::Skeleton)
                }
                _ => true,
            })
            .map(|option| completion(option.name(), CompletionKind::Property, option.expected()))
            .collect(),
    )
}

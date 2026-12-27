//! Completion scope for expressions inside locale text.

use std::borrow::Cow;

use super::{locale_message_path_containing, occurrences, parsed_locale, tokens, LinguiniDocument};
use linguini_format::SourceKind;
use linguini_schema::{locale_occurrences, SemanticKey, SemanticOccurrence};
use linguini_syntax::{parse_locale_with_recovery_in, LocaleFile, Token, TokenKind};

pub(super) struct Scope<'a> {
    pub message: Option<String>,
    symbols: Cow<'a, [SemanticOccurrence]>,
    parameters: Vec<std::ops::Range<usize>>,
}

impl Scope<'_> {
    pub fn keys(&self, has_signature: bool) -> impl Iterator<Item = &SemanticKey> {
        self.symbols.iter().filter_map(move |item| {
            if let SemanticKey::Parameter { owner, .. } = &item.key {
                // Named function inputs and inline bindings become visible in their body.
                if item.declaration {
                    if !self
                        .parameters
                        .iter()
                        .any(|span| span.contains(&item.span.start))
                    {
                        return None;
                    }
                } else if has_signature || self.message.as_ref() != Some(owner) {
                    // A partial reference is only a guess when there is no schema.
                    return None;
                }
            }
            Some(&item.key)
        })
    }
}

pub(super) fn at(document: &LinguiniDocument, offset: usize) -> Option<Scope<'_>> {
    if document.kind != SourceKind::Locale {
        return None;
    }
    let tokens = tokens(document);
    let cursor = tokens.partition_point(|token| token.span.start < offset);
    let before = &tokens[..cursor];
    if before.last().is_some_and(|token| {
        matches!(token.kind, TokenKind::Comment(_) | TokenKind::DocComment(_))
            || matches!(&token.kind, TokenKind::Error(text) if text.starts_with('"'))
            || (matches!(token.kind, TokenKind::String(_)) && offset < token.span.end)
    }) {
        return None;
    }

    // Escaped braces and braces inside literals are already opaque to the lexer.
    // A group or dispatch block opens after a name or parameter list.
    let mut opens: Vec<usize> = Vec::new();
    for (index, token) in before.iter().enumerate() {
        match token.kind {
            TokenKind::LBrace => opens.push(index),
            TokenKind::RBrace => {
                opens.pop();
            }
            TokenKind::TripleQuote | TokenKind::RawTripleQuote => {
                if opens
                    .last()
                    .is_some_and(|&open| before[open].kind == token.kind)
                {
                    opens.pop();
                } else {
                    opens.push(index);
                }
            }
            _ => {}
        }
    }
    let is_placeholder = |&index: &usize| {
        index > 0
            && before[index].kind == TokenKind::LBrace
            && matches!(
                before[index - 1].kind,
                TokenKind::Equals
                    | TokenKind::Arrow
                    | TokenKind::RawText(_)
                    | TokenKind::String(_)
                    | TokenKind::TripleQuote
                    | TokenKind::RawTripleQuote
                    | TokenKind::RBrace
            )
    };
    if !is_placeholder(opens.last()?) {
        return None;
    }
    let &first = opens.iter().find(|index| is_placeholder(index))?;
    let parsed = parsed_locale(document)?;
    let repaired;
    let (locale, symbols) = if let Some(locale) = &parsed.ast {
        (locale, Cow::Borrowed(occurrences(document)))
    } else {
        repaired = repair(document, before, &opens)?;
        // Ignore the synthetic reference used to complete the placeholder.
        let mut symbols = locale_occurrences(&repaired);
        symbols.retain(|item| item.declaration);
        (&repaired, Cow::Owned(symbols))
    };
    let message = locale_message_path_containing(locale, before[first].span.start);
    let parameters = opens
        .iter()
        .filter_map(|&open| parameter_range(&before[..open]))
        .collect();
    Some(Scope {
        message,
        symbols,
        parameters,
    })
}

fn parameter_range(prefix: &[Token]) -> Option<std::ops::Range<usize>> {
    let mut tokens = prefix.iter().rev().filter(|token| {
        !matches!(
            token.kind,
            TokenKind::Whitespace
                | TokenKind::Newline
                | TokenKind::Comment(_)
                | TokenKind::DocComment(_)
        )
    });
    let close = tokens.next()?;
    if close.kind != TokenKind::RParen {
        return None;
    }
    let mut depth = 1;
    for token in tokens {
        match token.kind {
            TokenKind::RParen => depth += 1,
            TokenKind::LParen => {
                depth -= 1;
                if depth == 0 {
                    return Some(token.span.end..close.span.start);
                }
            }
            _ => {}
        }
    }
    None
}

// Complete an unfinished placeholder only for lookup. Keep all earlier spans
// so the parser can identify the enclosing message and lexical bindings.
fn repair(document: &LinguiniDocument, tokens: &[Token], opens: &[usize]) -> Option<LocaleFile> {
    let (&inner, outer) = opens.split_last()?;
    let mut source = document.text[..tokens[inner].span.end].to_owned();
    source.push_str("x}");
    for &open in outer.iter().rev() {
        source.push_str(match tokens[open].kind {
            TokenKind::LBrace => "\n}",
            TokenKind::TripleQuote | TokenKind::RawTripleQuote => "\n\"\"\"",
            _ => return None,
        });
    }
    parse_locale_with_recovery_in(&source, document.source_id).ast
}

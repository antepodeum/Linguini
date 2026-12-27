//! Member completion for literal values in locale impl blocks.

use super::{
    matching_locale_fallbacks, parsed_locale, parsed_schema, tokens, CompletionCandidate,
    CompletionKind, LinguiniDocument, TextEdit,
};
use linguini_analyzer::{inherited_locale_globals, locale_types};
use linguini_format::SourceKind;
use linguini_syntax::{
    parse_locale_with_recovery_in, FormEntry, LocaleDeclaration, LocaleFile, LocaleValue, Span,
    TokenKind,
};

pub(super) fn completions(
    document: &LinguiniDocument,
    offset: usize,
    schemas: &[LinguiniDocument],
    workspace: &[LinguiniDocument],
) -> Option<Vec<CompletionCandidate>> {
    if document.kind != SourceKind::Locale || !document.text.is_char_boundary(offset) {
        return None;
    }
    let Assignment {
        equals,
        span,
        close_quote,
    } = assignment(document, offset)?;
    let parsed = parsed_locale(document)?;
    let repaired;
    let lookup = |file| field_at(file, equals).map(|name| (file, name));
    let (locale, field) = match parsed.ast.as_ref().and_then(lookup) {
        Some(found) => found,
        None if !parsed.errors.is_empty() => {
            repaired = recover_assignment(document, span, close_quote);
            lookup(repaired.as_ref()?)?
        }
        None => return None,
    };
    let sources = schemas
        .iter()
        .filter_map(|schema| parsed_schema(schema)?.ast.as_ref());
    let inherited =
        inherited_locale_globals(locale, &matching_locale_fallbacks(document, workspace));
    let (_, mut domains) = locale_types(
        sources,
        locale,
        inherited.iter().map(|item| item.declaration),
    );
    Some(
        domains
            .remove(field)?
            .into_iter()
            .map(|variant| CompletionCandidate {
                edit: Some(TextEdit {
                    span,
                    new_text: if close_quote {
                        format!("{}\"", variant.name)
                    } else {
                        variant.name.clone()
                    },
                }),
                label: variant.name,
                kind: CompletionKind::EnumMember,
                detail: Some(format!("{field} member")),
            })
            .collect(),
    )
}

// At "Field =|" the parser has no value yet. Complete the expression
// and open blocks only for lookup. Edits always use original byte spans.
fn recover_assignment(
    document: &LinguiniDocument,
    span: Span,
    close_quote: bool,
) -> Option<LocaleFile> {
    let mut source = document.text.clone();
    if close_quote {
        source.insert(span.end, '"');
    } else if span.start == span.end {
        source.insert(span.start, 'x');
    }
    let mut depth = 0usize;
    for token in tokens(document) {
        match token.kind {
            TokenKind::LBrace => depth += 1,
            TokenKind::RBrace => depth = depth.saturating_sub(1),
            _ => {}
        }
    }
    source.push_str(&"\n}".repeat(depth));
    parse_locale_with_recovery_in(&source, document.source_id).ast
}

struct Assignment {
    equals: usize,
    span: Span,
    close_quote: bool,
}

fn literal(token: &linguini_syntax::Token) -> bool {
    matches!(&token.kind, TokenKind::RawText(_) | TokenKind::String(_))
        || matches!(&token.kind, TokenKind::Error(text) if text.starts_with('"'))
}

fn assignment(document: &LinguiniDocument, offset: usize) -> Option<Assignment> {
    let tokens = tokens(document);
    let cursor = tokens.partition_point(|token| token.span.start < offset);
    let index = tokens[..cursor].iter().rposition(|token| !literal(token))?;
    let equals = &tokens[index];
    if equals.kind != TokenKind::Equals {
        return None;
    }
    let start = equals.span.end;
    let mut end = document.text.len();
    for token in &tokens[index + 1..] {
        match token.kind {
            _ if literal(token) => {}
            TokenKind::Newline | TokenKind::RBrace => {
                end = token.span.start;
                break;
            }
            // Don't replace a fragment of a placeholder or multiline value.
            _ => return None,
        }
    }
    let raw = document.text.get(start..end)?;
    let value = raw.trim();
    let quoted = value.starts_with('"');
    let closed = quoted && value.len() > 1 && value.ends_with('"');
    let span = if value.is_empty() {
        Span::in_source(document.source_id, offset, offset)
    } else {
        let start = start + raw.len() - raw.trim_start().len();
        Span::in_source(
            document.source_id,
            start + usize::from(quoted),
            start + value.len() - usize::from(closed),
        )
    };
    (span.start <= offset && offset <= span.end).then_some(Assignment {
        equals: equals.span.start,
        span,
        close_quote: quoted && !closed,
    })
}

fn field_at(locale: &LocaleFile, equals: usize) -> Option<&str> {
    for mut declaration in locale.declarations() {
        while let LocaleDeclaration::Override(inner) = declaration {
            declaration = inner;
        }
        if let LocaleDeclaration::Form(form) = declaration {
            for variant in &form.variants {
                if let Some(name) = entry_at(&variant.entries, equals) {
                    return Some(name);
                }
            }
        }
    }
    None
}

fn entry_at(entries: &[FormEntry], equals: usize) -> Option<&str> {
    entries.iter().find_map(|entry| {
        let FormEntry::Attribute(field) = entry else {
            return None;
        };
        if !(field.name.span.end..field.span.end).contains(&equals) {
            return None;
        }
        match &field.value {
            LocaleValue::Text(text) if equals < text.span.start => Some(field.name.value.as_str()),
            LocaleValue::Object(children) => entry_at(children, equals),
            _ => None,
        }
    })
}

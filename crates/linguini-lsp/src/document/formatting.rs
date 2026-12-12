//! Formatter completion from lexer context and the compiler's shared option domains.

use super::{completion, tokens, CompletionCandidate, CompletionKind, LinguiniDocument, TextEdit};
use linguini_core::{
    formatting::{DateCalendar, DateSkeleton, FormatterOption},
    FormatterKind,
};
use linguini_syntax::{Span, Token, TokenKind};

pub(super) fn completions(
    document: &LinguiniDocument,
    offset: usize,
) -> Option<Vec<CompletionCandidate>> {
    let tokens = tokens(document);
    let cursor = tokens.partition_point(|token| token.span.start < offset);
    let start = tokens[..cursor]
        .iter()
        .rposition(|token| token.kind == TokenKind::At)?;
    let tail: Vec<_> = tokens[start + 1..cursor]
        .iter()
        .filter(|token| significant(token))
        .collect();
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
    if arguments.iter().any(|token| ends_arguments(token)) {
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
        let values = match option {
            FormatterOption::CurrencyCode => linguini_cldr::compiled_currency_codes().collect(),
            FormatterOption::Skeleton => {
                let open = tail[1].span.end;
                let start = tokens.partition_point(|token| token.span.start < open);
                let rest = &tokens[start..];
                let end = rest.iter().position(ends_arguments).unwrap_or(rest.len());
                skeletons(document, &rest[..end])
            }
            _ => option.values().to_vec(),
        };
        return Some(
            values
                .into_iter()
                .map(|value| {
                    let mut item = completion(value, CompletionKind::EnumMember, option.expected());
                    if option == FormatterOption::TimeZone {
                        item.edit = Some(time_zone_edit(
                            value,
                            segment.get(equal + 1).copied(),
                            offset,
                        ));
                    }
                    item
                })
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

fn time_zone_edit(value: &str, token: Option<&Token>, offset: usize) -> TextEdit {
    let token = token.filter(|token| (token.span.start..=token.span.end).contains(&offset));
    if let Some(token) = token.filter(|token| matches!(token.kind, TokenKind::String(_))) {
        let span = Span::new(token.span.start + 1, token.span.end - 1);
        if (span.start..=span.end).contains(&offset) {
            return TextEdit {
                span,
                new_text: value.to_owned(),
            };
        }
    }
    let span = token.map_or_else(|| Span::new(offset, offset), |token| token.span);
    let new_text = if value
        .bytes()
        .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
    {
        value.to_owned()
    } else {
        format!("\"{value}\"")
    };
    TextEdit { span, new_text }
}

fn significant(token: &Token) -> bool {
    !matches!(
        token.kind,
        TokenKind::Whitespace
            | TokenKind::Newline
            | TokenKind::Comment(_)
            | TokenKind::DocComment(_)
    )
}

fn ends_arguments(token: &Token) -> bool {
    matches!(
        token.kind,
        TokenKind::RParen
            | TokenKind::LParen
            | TokenKind::At
            | TokenKind::LBrace
            | TokenKind::RBrace
    )
}

fn skeletons(document: &LinguiniDocument, arguments: &[Token]) -> Vec<&'static str> {
    let mut calendar = DateCalendar::default();
    for argument in arguments.split(|token| token.kind == TokenKind::Comma) {
        let mut tokens = argument
            .iter()
            .filter(|token| significant(token))
            .map(|token| &token.kind);
        if matches!(tokens.next(), Some(TokenKind::Ident(key)) if key == FormatterOption::Calendar.name())
        {
            let (
                Some(TokenKind::Equals),
                Some(TokenKind::Ident(value) | TokenKind::String(value)),
                None,
            ) = (tokens.next(), tokens.next(), tokens.next())
            else {
                return Vec::new();
            };
            let Some(selected) = DateCalendar::parse(value) else {
                return Vec::new();
            };
            calendar = selected;
        }
    }
    // A standalone schema has no locale. Its suggestions use the pinned CLDR root patterns.
    let locale = document.source_locale().unwrap_or("und");
    let Some(data) = linguini_cldr::compiled_calendar_formatting(locale, calendar.as_str()) else {
        return Vec::new();
    };
    data.skeletons
        .iter()
        .map(|(key, _)| key.strip_suffix("-count-other").unwrap_or(key))
        .filter(|key| key.bytes().all(|byte| byte.is_ascii_alphabetic()))
        .chain(DateSkeleton::STANDALONE.iter().copied())
        .chain(DateSkeleton::LOCALE_CLOCKS.iter().copied())
        .chain(DateSkeleton::WEEKDAYS.iter().copied())
        .chain(DateSkeleton::WEEK_YEARS.iter().copied())
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .collect()
}

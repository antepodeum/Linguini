use crate::{
    ir::{FormatIr, FormatItem},
    semantics::FormatSemantics,
    FormatError, FormatOptions,
};
use linguini_syntax::{SourceId, Span, Token, TokenKind};
use std::borrow::Cow;

pub(crate) fn render_tokens(
    source: &str,
    tokens: &[Token],
    semantics: &FormatSemantics,
    options: &FormatOptions,
    newline: &str,
) -> Result<String, FormatError> {
    lower_tokens(source, tokens, semantics)?.render(options, newline)
}

fn lower_tokens(
    source: &str,
    tokens: &[Token],
    semantics: &FormatSemantics,
) -> Result<FormatIr, FormatError> {
    let mut ir = FormatIr::default();
    let mut previous: Option<&Token> = None;
    let mut pending_space = false;
    let mut paren_depth = 0usize;
    let mut brace_stack = Vec::new();
    let mut lookahead = 0;

    for (index, token) in tokens.iter().enumerate() {
        match &token.kind {
            TokenKind::Whitespace => {
                pending_space = true;
            }
            TokenKind::Newline => {
                // Every newline in a run of trivia has the same next token.
                lookahead = lookahead.max(index + 1);
                while matches!(
                    tokens.get(lookahead).map(|token| &token.kind),
                    Some(TokenKind::Whitespace | TokenKind::Newline)
                ) {
                    lookahead += 1;
                }
                let next = tokens.get(lookahead);
                if should_collapse_newline(previous, next, paren_depth, semantics) {
                    pending_space = true;
                } else {
                    ir.push(FormatItem::HardLine);
                    pending_space = false;
                }
            }
            TokenKind::Comment(text) => {
                if pending_space {
                    ir.push(FormatItem::Space);
                }
                ir.verbatim(format!("//{}", text.trim_end()));
                pending_space = false;
            }
            TokenKind::DocComment(text) => {
                ir.verbatim(format!("///{}", text.trim_end()));
                pending_space = false;
            }
            TokenKind::RBrace => {
                let placeholder_brace = brace_stack.pop().unwrap_or(false);
                if !placeholder_brace {
                    ir.push(FormatItem::Dedent);
                }
                lower_token_text(
                    source,
                    token,
                    semantics,
                    &mut ir,
                    previous,
                    pending_space,
                    placeholder_brace,
                )?;
                pending_space = false;
            }
            TokenKind::LBrace => {
                let placeholder_brace = semantics.is_placeholder_open(token.span);
                lower_token_text(
                    source,
                    token,
                    semantics,
                    &mut ir,
                    previous,
                    pending_space,
                    placeholder_brace,
                )?;
                brace_stack.push(placeholder_brace);
                if !placeholder_brace {
                    ir.push(FormatItem::Indent);
                }
                pending_space = false;
            }
            TokenKind::LParen => {
                lower_token_text(
                    source,
                    token,
                    semantics,
                    &mut ir,
                    previous,
                    pending_space,
                    *brace_stack.last().unwrap_or(&false),
                )?;
                paren_depth += 1;
                pending_space = false;
            }
            TokenKind::RParen => {
                paren_depth = paren_depth.saturating_sub(1);
                lower_token_text(
                    source,
                    token,
                    semantics,
                    &mut ir,
                    previous,
                    pending_space,
                    *brace_stack.last().unwrap_or(&false),
                )?;
                pending_space = false;
            }
            _ => {
                lower_token_text(
                    source,
                    token,
                    semantics,
                    &mut ir,
                    previous,
                    pending_space,
                    *brace_stack.last().unwrap_or(&false),
                )?;
                pending_space = false;
            }
        }

        if !matches!(token.kind, TokenKind::Whitespace | TokenKind::Newline) {
            previous = Some(token);
        }
    }

    Ok(ir)
}

fn should_collapse_newline(
    previous: Option<&Token>,
    next: Option<&Token>,
    paren_depth: usize,
    semantics: &FormatSemantics,
) -> bool {
    let (Some(previous), Some(next)) = (previous, next) else {
        return false;
    };
    let previous_kind = &previous.kind;
    let next_kind = &next.kind;

    if is_hard_layout_boundary(previous_kind) || is_hard_layout_boundary(next_kind) {
        return false;
    }

    if paren_depth > 0 {
        return true;
    }

    semantics.is_declaration_keyword(previous.span) && is_name_like(next_kind)
        || is_name_like(previous_kind)
            && matches!(
                next_kind,
                TokenKind::LParen | TokenKind::LBrace | TokenKind::Equals
            )
        || is_annotation_target(previous_kind) && matches!(next_kind, TokenKind::At)
        || matches!(previous_kind, TokenKind::RParen)
            && matches!(next_kind, TokenKind::LBrace | TokenKind::At)
        || matches!(
            previous_kind,
            TokenKind::Equals
                | TokenKind::Colon
                | TokenKind::Comma
                | TokenKind::Dot
                | TokenKind::At
        ) && is_name_like(next_kind)
}

fn is_hard_layout_boundary(kind: &TokenKind) -> bool {
    matches!(
        kind,
        TokenKind::Comment(_)
            | TokenKind::DocComment(_)
            | TokenKind::RawText(_)
            | TokenKind::TripleQuote
            | TokenKind::RawTripleQuote
    )
}

fn is_name_like(kind: &TokenKind) -> bool {
    matches!(
        kind,
        TokenKind::Ident(_) | TokenKind::LocaleTag(_) | TokenKind::String(_)
    )
}

fn is_annotation_target(kind: &TokenKind) -> bool {
    is_name_like(kind) || matches!(kind, TokenKind::RParen)
}

fn lower_token_text(
    source: &str,
    token: &Token,
    semantics: &FormatSemantics,
    ir: &mut FormatIr,
    previous: Option<&Token>,
    pending_space: bool,
    placeholder_brace: bool,
) -> Result<(), FormatError> {
    let source_text = token_source(source, token)?;
    let text = rendered_token_text(source_text, &token.kind);
    if text.is_empty() {
        return Ok(());
    }

    if should_preserve_line_start(&token.kind) && !semantics.is_opening_text_delimiter(token) {
        ir.push(FormatItem::RawLineStart);
    }

    if should_space_before(
        previous.map(|token| &token.kind),
        &token.kind,
        text.as_ref(),
        pending_space,
        placeholder_brace,
    ) {
        ir.push(FormatItem::Space);
    }

    if matches!(token.kind, TokenKind::Arrow) {
        ir.push(FormatItem::ArmMarkerStart);
        ir.text(text);
        ir.push(FormatItem::ArmMarkerEnd);
    } else if semantics.is_verbatim_text(token) {
        ir.verbatim(text);
    } else {
        ir.text(text);
    }
    Ok(())
}

fn rendered_token_text<'a>(source_text: &'a str, kind: &TokenKind) -> Cow<'a, str> {
    if should_preserve_token_source(kind) {
        Cow::Borrowed(source_text)
    } else {
        Cow::Borrowed(source_text.trim())
    }
}

fn should_preserve_token_source(kind: &TokenKind) -> bool {
    matches!(kind, TokenKind::RawText(_) | TokenKind::String(_))
}

fn should_preserve_line_start(kind: &TokenKind) -> bool {
    matches!(
        kind,
        TokenKind::RawText(_) | TokenKind::TripleQuote | TokenKind::RawTripleQuote
    )
}

fn token_source<'a>(source: &'a str, token: &Token) -> Result<&'a str, FormatError> {
    if token.span.source != SourceId::default() {
        return Err(FormatError::InvalidTokenSpan(token.span));
    }
    source
        .get(span_range(token.span))
        .ok_or(FormatError::InvalidTokenSpan(token.span))
}

fn span_range(span: Span) -> std::ops::Range<usize> {
    span.start..span.end
}

fn should_space_before(
    previous: Option<&TokenKind>,
    current: &TokenKind,
    current_text: &str,
    pending: bool,
    placeholder_brace: bool,
) -> bool {
    let Some(previous) = previous else {
        return false;
    };

    if matches!(
        current,
        TokenKind::Comma
            | TokenKind::Colon
            | TokenKind::LParen
            | TokenKind::RParen
            | TokenKind::Dot
    ) || matches!(previous, TokenKind::LParen | TokenKind::Dot | TokenKind::At)
    {
        return false;
    }

    if current_text.chars().next().is_some_and(char::is_whitespace) {
        return false;
    }

    if placeholder_brace
        && (matches!(previous, TokenKind::LBrace) || matches!(current, TokenKind::RBrace))
    {
        return false;
    }

    if placeholder_brace
        && matches!(previous, TokenKind::RBrace)
        && matches!(current, TokenKind::LBrace)
    {
        return pending;
    }

    if placeholder_brace
        && matches!(previous, TokenKind::String(_))
        && matches!(current, TokenKind::LBrace)
    {
        return pending;
    }

    if matches!(previous, TokenKind::RBrace) && matches!(current, TokenKind::RawText(_)) {
        return pending;
    }

    if matches!(previous, TokenKind::LBrace) || matches!(current, TokenKind::RBrace) {
        return true;
    }

    if matches!(
        previous,
        TokenKind::Comma | TokenKind::Colon | TokenKind::Equals | TokenKind::Arrow
    ) {
        return true;
    }

    pending
        || matches!(
            current,
            TokenKind::LBrace | TokenKind::Arrow | TokenKind::Equals
        )
        || matches!(
            previous,
            TokenKind::Ident(_) | TokenKind::LocaleTag(_) | TokenKind::String(_)
        ) && matches!(
            current,
            TokenKind::Ident(_)
                | TokenKind::LocaleTag(_)
                | TokenKind::String(_)
                | TokenKind::RawText(_)
        )
}

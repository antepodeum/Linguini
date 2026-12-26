use crate::FormatError;
use linguini_syntax::{
    EnumDeclaration, Expression, ExpressionKind, FormEntry, FunctionBranch, FunctionBranchValue,
    InlineFunctionInput, LocaleDeclaration, LocaleFile, LocaleValue, MapBranch, SchemaDeclaration,
    SchemaFile, SourceId, Span, TextBlockMode, TextPart, TextPattern, Token, TokenKind,
};
use std::collections::BTreeSet;

/// Move only variant tokens. Keep commas and whitespace in their original slots.
pub(crate) fn sort_enum_variants(
    item: &EnumDeclaration,
    tokens: &mut [Token],
) -> Result<(), FormatError> {
    if item
        .variants
        .windows(2)
        .all(|pair| pair[0].value <= pair[1].value)
    {
        return Ok(());
    }
    let start = tokens.partition_point(|token| token.span.end <= item.name.span.end);
    let end = tokens.partition_point(|token| token.span.start < item.span.end);
    let body = &mut tokens[start..end];
    if body
        .iter()
        .any(|token| matches!(token.kind, TokenKind::Comment(_) | TokenKind::DocComment(_)))
    {
        return Ok(());
    }
    let slots = body
        .iter_mut()
        .filter(|token| matches!(token.kind, TokenKind::Ident(_)))
        .collect::<Vec<_>>();
    if !slots
        .iter()
        .map(|token| token.span)
        .eq(item.variants.iter().map(|variant| variant.span))
    {
        return Err(FormatError::SyntaxMismatch(
            "enum variants disagree with their source tokens".into(),
        ));
    }
    let mut sorted = item.variants.iter().collect::<Vec<_>>();
    sorted.sort_unstable_by_key(|variant| &variant.value);
    for (slot, variant) in slots.into_iter().zip(sorted) {
        slot.span = variant.span;
        slot.kind = TokenKind::Ident(variant.value.clone());
    }
    Ok(())
}

#[derive(Debug, Clone, Copy)]
struct PatternSpan {
    span: Span,
    mode: TextBlockMode,
}

/// Semantic facts which are ambiguous in a trivia-preserving token stream.
///
/// The parser remains the authority for placeholder braces and text-block modes. The formatter
/// only uses tokens for source spelling and comments, which are intentionally absent from the AST.
#[derive(Debug, Default)]
pub(crate) struct FormatSemantics {
    patterns: Vec<PatternSpan>,
    placeholder_starts: BTreeSet<(SourceId, usize)>,
    keyword_headers: Vec<Span>,
}

impl FormatSemantics {
    pub(crate) fn schema(file: &SchemaFile, source: &str) -> Result<Self, FormatError> {
        let mut semantics = Self::default();
        for declaration in file.declarations() {
            semantics.schema_declaration(declaration, source)?;
        }
        semantics.finish();
        Ok(semantics)
    }

    pub(crate) fn locale(file: &LocaleFile, source: &str) -> Result<Self, FormatError> {
        let mut semantics = Self::default();
        for declaration in file.declarations() {
            semantics.declaration(declaration, source)?;
        }
        semantics.finish();
        Ok(semantics)
    }

    fn finish(&mut self) {
        self.patterns
            .sort_by_key(|pattern| (pattern.span.source, pattern.span.start, pattern.span.end));
        self.keyword_headers
            .sort_by_key(|span| (span.source, span.start, span.end));
    }

    pub(crate) fn validate_tokens(
        &self,
        source: &str,
        tokens: &[Token],
    ) -> Result<(), FormatError> {
        let mut placeholder_starts = self.placeholder_starts.clone();

        for token in tokens {
            if token.span.source != SourceId::default()
                || source.get(token.span.start..token.span.end).is_none()
            {
                return Err(FormatError::InvalidTokenSpan(token.span));
            }
            match token.kind {
                TokenKind::RawText(_) => {
                    if self.pattern_mode(token.span).is_none() {
                        return Err(FormatError::SyntaxMismatch(format!(
                            "text token at {}..{} is absent from the parsed text pattern",
                            token.span.start, token.span.end
                        )));
                    }
                }
                TokenKind::TripleQuote => {
                    if self.pattern_mode(token.span) != Some(TextBlockMode::Dedented) {
                        return Err(FormatError::SyntaxMismatch(format!(
                            "dedented text delimiter at {}..{} disagrees with the syntax tree",
                            token.span.start, token.span.end
                        )));
                    }
                }
                TokenKind::RawTripleQuote => {
                    if self.pattern_mode(token.span) != Some(TextBlockMode::Raw) {
                        return Err(FormatError::SyntaxMismatch(format!(
                            "raw text delimiter at {}..{} disagrees with the syntax tree",
                            token.span.start, token.span.end
                        )));
                    }
                }
                TokenKind::LBrace => {
                    placeholder_starts.remove(&(token.span.source, token.span.start));
                }
                _ => {}
            }
        }

        if let Some((_, start)) = placeholder_starts.into_iter().next() {
            return Err(FormatError::SyntaxMismatch(format!(
                "placeholder at byte {start} has no opening-brace token"
            )));
        }

        Ok(())
    }

    pub(crate) fn is_placeholder_open(&self, span: Span) -> bool {
        self.placeholder_starts.contains(&(span.source, span.start))
    }

    pub(crate) fn is_declaration_keyword(&self, span: Span) -> bool {
        self.keyword_headers
            .iter()
            .any(|header| contains(*header, span))
    }

    pub(crate) fn is_verbatim_text(&self, token: &Token) -> bool {
        matches!(token.kind, TokenKind::RawText(_)) && self.pattern_mode(token.span).is_some()
    }

    pub(crate) fn is_opening_text_delimiter(&self, token: &Token) -> bool {
        matches!(
            token.kind,
            TokenKind::TripleQuote | TokenKind::RawTripleQuote
        ) && self
            .lookup_pattern(token.span)
            .is_some_and(|pattern| pattern.span.start == token.span.start)
    }

    fn schema_declaration(
        &mut self,
        declaration: &SchemaDeclaration,
        source: &str,
    ) -> Result<(), FormatError> {
        match declaration {
            SchemaDeclaration::Enum(declaration) => self.enum_declaration(declaration, source)?,
            SchemaDeclaration::TypeAlias(declaration) => {
                self.keyword_header(declaration.span, declaration.name.span, source)?;
            }
            SchemaDeclaration::Message(declaration) => {
                validate_span(source, declaration.span)?;
            }
            SchemaDeclaration::Group(group) => {
                validate_span(source, group.span)?;
                for message in &group.messages {
                    validate_span(source, message.span)?;
                }
                for nested in &group.groups {
                    self.schema_group(nested, source)?;
                }
            }
        }
        Ok(())
    }

    fn schema_group(
        &mut self,
        group: &linguini_syntax::MessageGroup,
        source: &str,
    ) -> Result<(), FormatError> {
        validate_span(source, group.span)?;
        for message in &group.messages {
            validate_span(source, message.span)?;
        }
        for nested in &group.groups {
            self.schema_group(nested, source)?;
        }
        Ok(())
    }

    fn enum_declaration(
        &mut self,
        declaration: &EnumDeclaration,
        source: &str,
    ) -> Result<(), FormatError> {
        self.keyword_header(declaration.span, declaration.name.span, source)
    }

    fn keyword_header(
        &mut self,
        declaration: Span,
        name: Span,
        source: &str,
    ) -> Result<(), FormatError> {
        validate_span(source, declaration)?;
        validate_span(source, name)?;
        if !contains(declaration, name) || declaration.start >= name.start {
            return Err(FormatError::InvalidSyntaxSpan(name));
        }
        self.keyword_headers.push(Span::in_source(
            declaration.source,
            declaration.start,
            name.start,
        ));
        Ok(())
    }

    fn declaration(
        &mut self,
        declaration: &LocaleDeclaration,
        source: &str,
    ) -> Result<(), FormatError> {
        match declaration {
            LocaleDeclaration::Enum(declaration) => self.enum_declaration(declaration, source)?,
            LocaleDeclaration::Variable(variable) => {
                self.keyword_header(variable.span, variable.name.span, source)?;
                self.pattern(&variable.value, source)?;
            }
            LocaleDeclaration::Form(form) => {
                self.keyword_header(form.span, form.name.span, source)?;
                for variant in &form.variants {
                    self.entries(&variant.entries, source)?;
                }
            }
            LocaleDeclaration::Function(function) => {
                self.keyword_header(function.span, function.name.span, source)?;
                self.function_branches(&function.branches, source)?;
            }
            LocaleDeclaration::Message(message) => {
                validate_span(source, message.span)?;
                self.pattern(&message.value, source)?;
            }
            LocaleDeclaration::Group(group) => self.group(group, source)?,
            LocaleDeclaration::Override(inner) => {
                self.keyword_header(inner.span(), locale_declaration_name_span(inner), source)?;
                self.declaration(inner, source)?;
            }
        }
        Ok(())
    }

    fn group(
        &mut self,
        group: &linguini_syntax::MessageImplementationGroup,
        source: &str,
    ) -> Result<(), FormatError> {
        validate_span(source, group.span)?;
        for message in &group.messages {
            validate_span(source, message.span)?;
            self.pattern(&message.value, source)?;
        }
        for nested in &group.groups {
            self.group(nested, source)?;
        }
        Ok(())
    }

    fn entries(&mut self, entries: &[FormEntry], source: &str) -> Result<(), FormatError> {
        for entry in entries {
            match entry {
                FormEntry::Attribute(attribute) => {
                    validate_span(source, attribute.span)?;
                    if !attribute.parameters.is_empty()
                        && attribute.span.start < attribute.name.span.start
                    {
                        self.keyword_header(attribute.span, attribute.name.span, source)?;
                    }
                    self.value(&attribute.value, source)?;
                }
                FormEntry::Branch(branch) => self.map_branch(branch, source)?,
            }
        }
        Ok(())
    }

    fn value(&mut self, value: &LocaleValue, source: &str) -> Result<(), FormatError> {
        match value {
            LocaleValue::Text(pattern) => self.pattern(pattern, source)?,
            LocaleValue::Map(branches) => {
                for branch in branches {
                    self.map_branch(branch, source)?;
                }
            }
            LocaleValue::Object(entries) => self.entries(entries, source)?,
        }
        Ok(())
    }

    fn map_branch(&mut self, branch: &MapBranch, source: &str) -> Result<(), FormatError> {
        self.pattern(&branch.value, source)
    }

    fn function_branches(
        &mut self,
        branches: &[FunctionBranch],
        source: &str,
    ) -> Result<(), FormatError> {
        for branch in branches {
            match &branch.value {
                FunctionBranchValue::Text(pattern) => self.pattern(pattern, source)?,
                FunctionBranchValue::Dispatch(nested) => {
                    self.function_branches(nested, source)?;
                }
            }
        }
        Ok(())
    }

    fn pattern(&mut self, pattern: &TextPattern, source: &str) -> Result<(), FormatError> {
        validate_span(source, pattern.span)?;
        self.patterns.push(PatternSpan {
            span: pattern.span,
            mode: pattern.mode,
        });

        for part in &pattern.parts {
            let span = match part {
                TextPart::Text(text) => text.span,
                TextPart::Placeholder(placeholder) => {
                    self.placeholder_starts
                        .insert((placeholder.span.source, placeholder.span.start));
                    self.expression(&placeholder.expression, source)?;
                    placeholder.span
                }
            };
            validate_span(source, span)?;
            if !contains(pattern.span, span) {
                return Err(FormatError::InvalidSyntaxSpan(span));
            }
        }
        Ok(())
    }

    fn expression(&mut self, expression: &Expression, source: &str) -> Result<(), FormatError> {
        for argument in &expression.arguments {
            self.expression(argument, source)?;
        }
        if let ExpressionKind::InlineFunction { inputs, branches } = &expression.kind {
            for input in inputs {
                let value = match input {
                    InlineFunctionInput::Binding { value, .. }
                    | InlineFunctionInput::Selector { value, .. } => value,
                };
                self.expression(value, source)?;
            }
            self.function_branches(branches, source)?;
        }
        Ok(())
    }

    fn pattern_mode(&self, span: Span) -> Option<TextBlockMode> {
        self.lookup_pattern(span).map(|pattern| pattern.mode)
    }

    fn lookup_pattern(&self, span: Span) -> Option<&PatternSpan> {
        let index = self
            .patterns
            .partition_point(|pattern| pattern.span.start <= span.start);
        self.patterns[..index]
            .iter()
            .rev()
            .find(|pattern| contains(pattern.span, span))
    }
}

fn validate_span(source: &str, span: Span) -> Result<(), FormatError> {
    if span.source != SourceId::default() || source.get(span.start..span.end).is_none() {
        return Err(FormatError::InvalidSyntaxSpan(span));
    }
    Ok(())
}

fn contains(outer: Span, inner: Span) -> bool {
    outer.source == inner.source && outer.start <= inner.start && inner.end <= outer.end
}

fn locale_declaration_name_span(declaration: &LocaleDeclaration) -> Span {
    match declaration {
        LocaleDeclaration::Enum(declaration) => declaration.name.span,
        LocaleDeclaration::Variable(declaration) => declaration.name.span,
        LocaleDeclaration::Form(declaration) => declaration.name.span,
        LocaleDeclaration::Function(declaration) => declaration.name.span,
        LocaleDeclaration::Message(declaration) => declaration.name.span,
        LocaleDeclaration::Group(declaration) => declaration.name.span,
        LocaleDeclaration::Override(inner) => locale_declaration_name_span(inner),
    }
}

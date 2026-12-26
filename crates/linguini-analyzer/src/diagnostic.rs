use ariadne::{sources, CharSet, Color, Config, Fmt, IndexType, Label, Report, ReportKind};
use linguini_syntax::{SourceId, Span};
use std::collections::BTreeMap;
use std::fmt;
use std::io;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiagnosticSeverity {
    Error,
    Warning,
    Advice,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiagnosticCategory {
    Syntax,
    Semantic,
    Lint,
    Project,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RelatedSpan {
    pub span: Span,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuickFix {
    pub title: String,
    pub action: QuickFixAction,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum QuickFixAction {
    Hint,
    Command {
        id: String,
    },
    Replace {
        id: Option<String>,
        replacement: Replacement,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Replacement {
    pub span: Span,
    pub text: String,
}

impl Replacement {
    /// Render a sibling insertion using the previous sibling's indentation and line endings.
    pub fn text_for_source(&self, source: &str) -> String {
        if self.span.start != self.span.end || !self.text.starts_with('\n') {
            return self.text.clone();
        }
        let Some(before) = source.get(..self.span.start) else {
            return self.text.clone();
        };
        let newline = if source.contains("\r\n") {
            "\r\n"
        } else if source.contains('\r') && !source.contains('\n') {
            "\r"
        } else {
            "\n"
        };
        let line = before.rsplit(['\n', '\r']).next().unwrap_or_default();
        let indent = &line[..line.len() - line.trim_start_matches([' ', '\t']).len()];
        if self.text.ends_with('\n') {
            if !source[self.span.start..].starts_with('}') {
                let body = if before.is_empty() || before.ends_with(['\r', '\n']) {
                    &self.text[1..]
                } else {
                    &self.text
                };
                return body.replace('\n', newline);
            }
            // Existing whitespace before the closing brace already indents the first line.
            let body = if line == indent {
                &self.text[1..]
            } else {
                &self.text
            };
            return body.replace('\n', &format!("{newline}{indent}"));
        }
        let mut result = String::new();
        for line in self.text[1..].split('\n') {
            result.push_str(newline);
            if !line.is_empty() {
                result.push_str(indent);
                result.push_str(line);
            }
        }
        result
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    /// Stable machine-readable identifier. Human-readable message text is not an API.
    pub code: &'static str,
    pub category: DiagnosticCategory,
    pub lint_name: Option<&'static str>,
    pub severity: DiagnosticSeverity,
    pub message: String,
    /// `None` represents a genuinely source-less project diagnostic.
    pub source_span: Option<Span>,
    pub note: Option<String>,
    pub related: Vec<RelatedSpan>,
    pub quick_fixes: Vec<QuickFix>,
}

#[derive(Debug)]
pub struct RenderError {
    source: io::Error,
}

#[derive(Debug, Clone, Copy)]
pub struct DiagnosticSource<'a> {
    pub source_id: SourceId,
    pub path: &'a str,
    pub source: &'a str,
}

impl fmt::Display for RenderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "failed to render diagnostic: {}", self.source)
    }
}

impl std::error::Error for RenderError {}

impl Diagnostic {
    pub fn error(message: impl Into<String>, span: Span) -> Self {
        Self {
            code: "linguini.semantic",
            category: DiagnosticCategory::Semantic,
            lint_name: None,
            severity: DiagnosticSeverity::Error,
            message: message.into(),
            source_span: Some(span),
            note: None,
            related: Vec::new(),
            quick_fixes: Vec::new(),
        }
    }

    pub fn warning(message: impl Into<String>, span: Span) -> Self {
        Self {
            code: "linguini.semantic",
            category: DiagnosticCategory::Semantic,
            lint_name: None,
            severity: DiagnosticSeverity::Warning,
            message: message.into(),
            source_span: Some(span),
            note: None,
            related: Vec::new(),
            quick_fixes: Vec::new(),
        }
    }

    pub fn advice(message: impl Into<String>, span: Span) -> Self {
        Self {
            code: "linguini.semantic",
            category: DiagnosticCategory::Semantic,
            lint_name: None,
            severity: DiagnosticSeverity::Advice,
            message: message.into(),
            source_span: Some(span),
            note: None,
            related: Vec::new(),
            quick_fixes: Vec::new(),
        }
    }

    pub fn with_note(mut self, note: impl Into<String>) -> Self {
        self.note = Some(note.into());
        self
    }

    pub fn with_code(mut self, code: &'static str) -> Self {
        self.code = code;
        self
    }

    pub fn with_category(mut self, category: DiagnosticCategory) -> Self {
        self.category = category;
        self
    }

    pub fn as_lint(mut self, name: &'static str) -> Self {
        self.category = DiagnosticCategory::Lint;
        self.lint_name = Some(name);
        self.code = name;
        self
    }

    pub fn with_related(mut self, span: Span, message: impl Into<String>) -> Self {
        self.related.push(RelatedSpan {
            span,
            message: message.into(),
        });
        self
    }

    pub fn with_quick_fix(mut self, quick_fix: QuickFix) -> Self {
        self.quick_fixes.push(quick_fix);
        self
    }

    pub fn without_source(mut self) -> Self {
        self.source_span = None;
        self
    }
}

impl QuickFix {
    pub fn hint(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            action: QuickFixAction::Hint,
        }
    }

    pub fn command(id: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            action: QuickFixAction::Command { id: id.into() },
        }
    }

    pub fn replacement(title: impl Into<String>, replacement: Replacement) -> Self {
        Self {
            title: title.into(),
            action: QuickFixAction::Replace {
                id: None,
                replacement,
            },
        }
    }

    pub fn replacement_with_id(
        id: impl Into<String>,
        title: impl Into<String>,
        replacement: Replacement,
    ) -> Self {
        let id = id.into();
        Self {
            title: title.into(),
            action: QuickFixAction::Replace {
                id: Some(id),
                replacement,
            },
        }
    }

    pub fn with_id(mut self, id: impl Into<String>) -> Self {
        let id = id.into();
        self.action = match self.action {
            QuickFixAction::Replace { replacement, .. } => QuickFixAction::Replace {
                id: Some(id),
                replacement,
            },
            QuickFixAction::Hint | QuickFixAction::Command { .. } => QuickFixAction::Command { id },
        };
        self
    }
}

impl QuickFixAction {
    pub fn id(&self) -> Option<&str> {
        match self {
            Self::Hint => None,
            Self::Command { id } => Some(id),
            Self::Replace { id, .. } => id.as_deref(),
        }
    }

    pub fn replacement(&self) -> Option<&Replacement> {
        match self {
            Self::Replace { replacement, .. } => Some(replacement),
            Self::Hint | Self::Command { .. } => None,
        }
    }
}

pub fn render_diagnostics(
    path: &str,
    source: &str,
    diagnostics: &[Diagnostic],
) -> Result<String, RenderError> {
    render_diagnostics_with_color(path, source, diagnostics, false)
}

pub fn render_diagnostics_with_color(
    path: &str,
    source: &str,
    diagnostics: &[Diagnostic],
    color: bool,
) -> Result<String, RenderError> {
    render_diagnostics_with_sources_and_color(path, source, &[], diagnostics, color)
}

pub fn render_diagnostics_with_sources_and_color(
    fallback_path: &str,
    fallback_source: &str,
    diagnostic_sources: &[DiagnosticSource<'_>],
    diagnostics: &[Diagnostic],
    color: bool,
) -> Result<String, RenderError> {
    let mut source_cache = BTreeMap::from([(fallback_path.to_owned(), fallback_source.to_owned())]);
    for diagnostic_source in diagnostic_sources {
        source_cache.insert(
            diagnostic_source.path.to_owned(),
            diagnostic_source.source.to_owned(),
        );
    }
    let mut source_cache = sources(source_cache);
    let config = Config::default()
        .with_color(color)
        .with_char_set(CharSet::Unicode)
        .with_index_type(IndexType::Byte);
    let mut output = Vec::new();

    for diagnostic in diagnostics {
        let Some(primary_span) = diagnostic.source_span else {
            render_summary_diagnostic(fallback_path, &mut output, diagnostic, color);
            continue;
        };
        let (primary_path, primary_source) =
            diagnostic_source_for_span(primary_span, diagnostic_sources)
                .unwrap_or((fallback_path, fallback_source));

        let mut builder = Report::build(
            report_kind(diagnostic.severity),
            (
                primary_path.to_owned(),
                primary_span.display_range(primary_source),
            ),
        )
        .with_config(config)
        .with_message(&diagnostic.message)
        .with_label(
            Label::new((
                primary_path.to_owned(),
                primary_span.display_range(primary_source),
            ))
            .with_color(label_color(diagnostic.severity))
            .with_message(&diagnostic.message),
        );

        for related in &diagnostic.related {
            let related_source = diagnostic_source_for_span(related.span, diagnostic_sources);
            if related_source.is_none() && related.span.source != primary_span.source {
                builder = builder.with_note(format!(
                    "{} (related source #{})",
                    related.message, related.span.source.0
                ));
                continue;
            }
            let (related_path, related_source) =
                related_source.unwrap_or((primary_path, primary_source));
            builder = builder.with_label(
                Label::new((
                    related_path.to_owned(),
                    related.span.display_range(related_source),
                ))
                .with_color(Color::Cyan)
                .with_message(&related.message),
            );
        }

        if let Some(note) = &diagnostic.note {
            builder = builder.with_note(note);
        }

        for quick_fix in &diagnostic.quick_fixes {
            builder = builder.with_help(quick_fix_description(quick_fix));
        }

        builder
            .finish()
            .write(&mut source_cache, &mut output)
            .map_err(|source| RenderError { source })?;
    }

    let rendered = String::from_utf8(output).map_err(|source| RenderError {
        source: io::Error::new(io::ErrorKind::InvalidData, source),
    })?;
    Ok(trim_trailing_layout_padding(&rendered))
}

fn diagnostic_source_for_span<'a>(
    span: Span,
    diagnostic_sources: &'a [DiagnosticSource<'a>],
) -> Option<(&'a str, &'a str)> {
    diagnostic_sources
        .iter()
        .find(|source| source.source_id == span.source)
        .map(|source| (source.path, source.source))
}

fn trim_trailing_layout_padding(rendered: &str) -> String {
    let mut output = rendered
        .lines()
        .map(str::trim_end)
        .collect::<Vec<_>>()
        .join("\n");
    if rendered.ends_with('\n') {
        output.push('\n');
    }
    output
}

fn render_summary_diagnostic(
    path: &str,
    output: &mut Vec<u8>,
    diagnostic: &Diagnostic,
    color: bool,
) {
    let label = severity_label(diagnostic.severity);
    let rendered_label = if color {
        format!("{}", label.fg(label_color(diagnostic.severity)))
    } else {
        label.to_owned()
    };

    push_line(output, &format!("{rendered_label}: {}", diagnostic.message));
    push_line(output, &format!("  in {path}"));

    for quick_fix in &diagnostic.quick_fixes {
        push_line(
            output,
            &format!("  Fix: {}", quick_fix_description(quick_fix)),
        );
    }

    if let Some(note) = &diagnostic.note {
        push_line(output, &format!("  Note: {note}"));
    }

    output.push(b'\n');
}

fn push_line(output: &mut Vec<u8>, line: &str) {
    output.extend_from_slice(line.as_bytes());
    output.push(b'\n');
}

fn quick_fix_description(quick_fix: &QuickFix) -> String {
    match quick_fix.action.id() {
        Some(id) => format!(
            "{} (run `linguini fix {}` or `linguini fix --all`)",
            quick_fix.title, id
        ),
        None => format!("quick fix: {}", quick_fix.title),
    }
}

fn severity_label(severity: DiagnosticSeverity) -> &'static str {
    match severity {
        DiagnosticSeverity::Error => "Error",
        DiagnosticSeverity::Warning => "Warning",
        DiagnosticSeverity::Advice => "Advice",
    }
}

fn report_kind(severity: DiagnosticSeverity) -> ReportKind<'static> {
    match severity {
        DiagnosticSeverity::Error => ReportKind::Error,
        DiagnosticSeverity::Warning => ReportKind::Warning,
        DiagnosticSeverity::Advice => ReportKind::Advice,
    }
}

fn label_color(severity: DiagnosticSeverity) -> Color {
    match severity {
        DiagnosticSeverity::Error => Color::Red,
        DiagnosticSeverity::Warning => Color::Yellow,
        DiagnosticSeverity::Advice => Color::Blue,
    }
}

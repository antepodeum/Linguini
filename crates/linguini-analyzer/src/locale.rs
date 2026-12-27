use crate::{analyze_function_patterns, Diagnostic, DiagnosticSeverity, QuickFix};
use linguini_syntax::{
    DocComment, LocaleDeclaration, LocaleFile, MessageGroup, MessageImplementationGroup,
    SchemaDeclaration, SchemaFile, Span,
};

mod branches;
pub(crate) mod context;
mod messages;
mod stubs;

pub use stubs::locale_message_stub_edits;

pub use context::{inherited_locale_globals, locale_types, InheritedLocaleGlobal};

use self::branches::analyze_locale_branch_coverage;
use self::messages::{format_name_list, locale_message_map, pluralize, schema_message_map};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RequiredLocaleMessage {
    pub name: String,
    pub span: Span,
    pub docs: Vec<String>,
}

impl RequiredLocaleMessage {
    pub fn new(name: impl Into<String>, span: Span) -> Self {
        Self {
            name: name.into(),
            span,
            docs: Vec::new(),
        }
    }

    pub fn with_docs(mut self, docs: &[DocComment]) -> Self {
        self.docs = docs.iter().map(|doc| doc.text.trim().to_owned()).collect();
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImplementedLocaleMessage {
    pub name: String,
    pub span: Span,
    pub docs: Vec<String>,
}

impl ImplementedLocaleMessage {
    pub fn new(name: impl Into<String>, span: Span) -> Self {
        Self {
            name: name.into(),
            span,
            docs: Vec::new(),
        }
    }

    pub fn with_docs(mut self, docs: &[DocComment]) -> Self {
        self.docs = docs.iter().map(|doc| doc.text.trim().to_owned()).collect();
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocaleCoverageOptions {
    pub missing_message_severity: DiagnosticSeverity,
    pub subject: String,
    pub quick_fix_id: Option<String>,
}

impl Default for LocaleCoverageOptions {
    fn default() -> Self {
        Self {
            missing_message_severity: DiagnosticSeverity::Error,
            subject: "locale".to_owned(),
            quick_fix_id: None,
        }
    }
}

pub fn analyze_locale_file(locale: &LocaleFile) -> Vec<Diagnostic> {
    let mut diagnostics = analyze_locale_branch_coverage(None, locale);
    context::check_local_declarations(locale, &mut diagnostics);
    diagnostics.extend(analyze_function_patterns(locale));
    diagnostics.extend(crate::reference::global_reference_errors(&[], locale, &[]));
    diagnostics
}

pub fn analyze_locale_coverage(schema: &SchemaFile, locale: &LocaleFile) -> Vec<Diagnostic> {
    analyze_locale_coverage_with_options(schema, locale, LocaleCoverageOptions::default())
}

pub fn analyze_locale_coverage_with_options(
    schema: &SchemaFile,
    locale: &LocaleFile,
    options: LocaleCoverageOptions,
) -> Vec<Diagnostic> {
    analyze_locale_project_coverage_with_options(std::slice::from_ref(schema), locale, options)
}

pub fn analyze_locale_project_coverage(
    schemas: &[SchemaFile],
    locale: &LocaleFile,
) -> Vec<Diagnostic> {
    analyze_locale_project_coverage_with_options(schemas, locale, LocaleCoverageOptions::default())
}

pub fn analyze_locale_project_coverage_with_options(
    schemas: &[SchemaFile],
    locale: &LocaleFile,
    options: LocaleCoverageOptions,
) -> Vec<Diagnostic> {
    analyze_locale_project_with_fallbacks(schemas, locale, &[], options)
}

/// Analyzes this locale with inherited globals in highest-to-lowest fallback priority.
///
/// Fallback sources provide whole declarations and their original spans. Only the current
/// locale's bodies, declarations, and translation coverage receive diagnostics; callers must
/// analyze each fallback source independently too. Parsed source roots remain unchanged.
pub fn analyze_locale_project_with_fallbacks(
    schemas: &[SchemaFile],
    locale: &LocaleFile,
    fallbacks: &[&LocaleFile],
    options: LocaleCoverageOptions,
) -> Vec<Diagnostic> {
    let inherited = inherited_locale_globals(locale, fallbacks)
        .into_iter()
        .map(|global| global.declaration)
        .collect::<Vec<_>>();
    let mut diagnostics = message_coverage(
        &schema_public_messages_from_files(schemas),
        &locale_public_messages(locale),
        locale.span(),
        Some(locale),
        options,
    );
    context::check_local_declarations(locale, &mut diagnostics);
    diagnostics.extend(branches::analyze_locale_branch_coverage_with_globals(
        schemas, locale, &inherited,
    ));
    diagnostics.extend(analyze_function_patterns(locale));
    diagnostics.extend(crate::expression::analyze_project_expressions_with_globals(
        schemas, locale, &inherited,
    ));
    diagnostics.extend(crate::reference::global_reference_errors(
        schemas, locale, &inherited,
    ));
    diagnostics
}

pub fn analyze_locale_message_coverage(
    schema_messages: &[RequiredLocaleMessage],
    locale_messages: &[ImplementedLocaleMessage],
    locale_span: Span,
) -> Vec<Diagnostic> {
    analyze_locale_message_coverage_with_options(
        schema_messages,
        locale_messages,
        locale_span,
        LocaleCoverageOptions::default(),
    )
}

pub fn analyze_locale_message_coverage_with_options(
    schema_messages: &[RequiredLocaleMessage],
    locale_messages: &[ImplementedLocaleMessage],
    locale_span: Span,
    options: LocaleCoverageOptions,
) -> Vec<Diagnostic> {
    message_coverage(schema_messages, locale_messages, locale_span, None, options)
}

fn message_coverage(
    schema_messages: &[RequiredLocaleMessage],
    locale_messages: &[ImplementedLocaleMessage],
    locale_span: Span,
    file: Option<&LocaleFile>,
    options: LocaleCoverageOptions,
) -> Vec<Diagnostic> {
    let schema = schema_message_map(schema_messages);
    let locale = locale_message_map(locale_messages);
    let missing = schema_messages
        .iter()
        .filter(|schema_message| !locale.contains_key(schema_message.name.as_str()))
        .collect::<Vec<_>>();
    let mut diagnostics = duplicate_required_messages(schema_messages);
    diagnostics.extend(duplicate_implemented_messages(locale_messages));

    if !missing.is_empty() {
        let mut diagnostic = missing_messages_diagnostic(
            &missing,
            locale_span,
            file,
            options.missing_message_severity,
            &options.subject,
            options.quick_fix_id.as_deref(),
        );
        // A flat symbol list has no closing-brace offsets for existing groups.
        if file.is_none() && !locale.is_empty() {
            let existing = locale
                .keys()
                .filter_map(|name| name.split('.').next())
                .collect::<std::collections::BTreeSet<_>>();
            if missing.iter().any(|message| {
                message
                    .name
                    .split('.')
                    .next()
                    .is_some_and(|root| existing.contains(root))
            }) {
                diagnostic.quick_fixes.clear();
            }
        }
        diagnostics.push(diagnostic);
    }

    let unknown = locale_messages
        .iter()
        .filter(|locale_message| !schema.contains_key(locale_message.name.as_str()))
        .collect::<Vec<_>>();

    if !unknown.is_empty() {
        diagnostics.push(unknown_messages_diagnostic(&unknown));
    }

    diagnostics
}

pub fn schema_public_messages(schema: &SchemaFile) -> Vec<RequiredLocaleMessage> {
    schema_public_messages_from_files(std::slice::from_ref(schema))
}

pub fn schema_public_messages_from_files(schemas: &[SchemaFile]) -> Vec<RequiredLocaleMessage> {
    let mut messages = Vec::new();
    for schema in schemas {
        for declaration in schema.declarations() {
            collect_schema_messages(declaration, None, &mut messages);
        }
    }
    messages
}

pub fn locale_public_messages(locale: &LocaleFile) -> Vec<ImplementedLocaleMessage> {
    let mut messages = Vec::new();
    for declaration in locale.declarations() {
        collect_locale_messages(declaration, None, &mut messages);
    }
    messages
}

fn missing_messages_diagnostic(
    missing: &[&RequiredLocaleMessage],
    locale_span: Span,
    file: Option<&LocaleFile>,
    severity: DiagnosticSeverity,
    subject: &str,
    quick_fix_id: Option<&str>,
) -> Diagnostic {
    let names = missing
        .iter()
        .map(|message| message.name.as_str())
        .collect::<Vec<_>>();
    let message = format!(
        "{subject} is missing {} schema {}: {}",
        names.len(),
        pluralize(names.len(), "message", "messages"),
        format_name_list(&names),
    );
    let diagnostic = match severity {
        DiagnosticSeverity::Error => Diagnostic::error(message, Span::new(0, 0)),
        DiagnosticSeverity::Warning => Diagnostic::warning(message, Span::new(0, 0)),
        DiagnosticSeverity::Advice => Diagnostic::advice(message, Span::new(0, 0)),
    }
    .without_source()
    .with_note("add implementations for the missing schema messages");

    let mut diagnostic = diagnostic;
    let Ok(groups) = stubs::plan(file, locale_span, &names) else {
        return diagnostic;
    };
    let title = "add missing locale message stubs";
    let multiple = groups.len() > 1;
    for group in &groups {
        let label = if multiple {
            format!("{title} in `{}`", group.scope())
        } else {
            title.to_owned()
        };
        let mut fix = QuickFix::replacement(label, group.replacement());
        if let Some(id) = quick_fix_id {
            fix = fix.with_id(id);
        }
        diagnostic = diagnostic.with_quick_fix(fix);
    }
    for group in groups {
        for (name, replacement) in group.individual() {
            diagnostic = diagnostic.with_quick_fix(QuickFix::replacement(
                format!("add locale message stub `{name}`"),
                replacement,
            ));
        }
    }

    diagnostic
}

fn unknown_messages_diagnostic(unknown: &[&ImplementedLocaleMessage]) -> Diagnostic {
    let names = unknown
        .iter()
        .map(|message| message.name.as_str())
        .collect::<Vec<_>>();
    let mut diagnostic = Diagnostic::error(
        format!(
            "locale implements {} unknown public {}: {}",
            names.len(),
            pluralize(names.len(), "message", "messages"),
            format_name_list(&names),
        ),
        unknown[0].span,
    )
    .with_note("remove these messages or add matching declarations to the schema");

    for message in unknown.iter().skip(1) {
        diagnostic = diagnostic.with_related(
            message.span,
            format!("unknown implementation `{}`", message.name),
        );
    }

    diagnostic
}

fn collect_schema_messages(
    declaration: &SchemaDeclaration,
    group: Option<&str>,
    messages: &mut Vec<RequiredLocaleMessage>,
) {
    match declaration {
        SchemaDeclaration::Message(message) => messages.push(
            RequiredLocaleMessage::new(
                qualified_name(group, &message.name.value),
                message.name.span,
            )
            .with_docs(&message.docs),
        ),
        SchemaDeclaration::Group(group_declaration) => {
            collect_schema_group_messages(group_declaration, group, messages);
        }
        SchemaDeclaration::Enum(_) | SchemaDeclaration::TypeAlias(_) => {}
    }
}

fn collect_schema_group_messages(
    group: &MessageGroup,
    parent: Option<&str>,
    messages: &mut Vec<RequiredLocaleMessage>,
) {
    let group_name = qualified_name(parent, &group.name.value);
    for message in &group.messages {
        messages.push(
            RequiredLocaleMessage::new(
                qualified_name(Some(&group_name), &message.name.value),
                message.name.span,
            )
            .with_docs(&message.docs),
        );
    }
    for child in &group.groups {
        collect_schema_group_messages(child, Some(&group_name), messages);
    }
}

fn collect_locale_messages(
    declaration: &LocaleDeclaration,
    group: Option<&str>,
    messages: &mut Vec<ImplementedLocaleMessage>,
) {
    match declaration {
        LocaleDeclaration::Message(message) => messages.push(
            ImplementedLocaleMessage::new(
                qualified_name(group, &message.name.value),
                message.name.span,
            )
            .with_docs(&message.docs),
        ),
        LocaleDeclaration::Group(group_declaration) => {
            collect_locale_group_messages(group_declaration, group, messages);
        }
        LocaleDeclaration::Override(inner) => collect_locale_messages(inner, group, messages),
        LocaleDeclaration::Enum(_)
        | LocaleDeclaration::Variable(_)
        | LocaleDeclaration::Form(_)
        | LocaleDeclaration::Function(_) => {}
    }
}

fn collect_locale_group_messages(
    group: &MessageImplementationGroup,
    parent: Option<&str>,
    messages: &mut Vec<ImplementedLocaleMessage>,
) {
    let group_name = qualified_name(parent, &group.name.value);
    for message in &group.messages {
        messages.push(
            ImplementedLocaleMessage::new(
                qualified_name(Some(&group_name), &message.name.value),
                message.name.span,
            )
            .with_docs(&message.docs),
        );
    }
    for child in &group.groups {
        collect_locale_group_messages(child, Some(&group_name), messages);
    }
}

fn qualified_name(group: Option<&str>, name: &str) -> String {
    match group {
        Some(group) => format!("{group}.{name}"),
        None => name.to_owned(),
    }
}

fn duplicate_required_messages(messages: &[RequiredLocaleMessage]) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    let mut seen = std::collections::BTreeMap::<&str, Span>::new();
    for message in messages {
        if let Some(first) = seen.insert(message.name.as_str(), message.span) {
            diagnostics.push(
                Diagnostic::error(
                    format!("duplicate schema message `{}`", message.name),
                    message.span,
                )
                .with_code("linguini.duplicate_message")
                .with_related(first, "first schema message is here"),
            );
        }
    }
    diagnostics
}

fn duplicate_implemented_messages(messages: &[ImplementedLocaleMessage]) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    let mut seen = std::collections::BTreeMap::<&str, Span>::new();
    for message in messages {
        if let Some(first) = seen.insert(message.name.as_str(), message.span) {
            diagnostics.push(
                Diagnostic::error(
                    format!("duplicate locale message `{}`", message.name),
                    message.span,
                )
                .with_code("linguini.duplicate_message")
                .with_related(first, "first locale message is here"),
            );
        }
    }
    diagnostics
}

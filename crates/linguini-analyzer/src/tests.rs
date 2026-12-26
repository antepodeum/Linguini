use super::{
    analyze_branch_coverage, analyze_expressions, analyze_function_patterns,
    analyze_locale_coverage, analyze_locale_coverage_with_options, analyze_locale_file,
    analyze_locale_project_coverage, analyze_message_coverage, analyze_project_expressions,
    analyze_project_expressions_from_files, detect_reference_cycles, render_diagnostics,
    render_diagnostics_with_sources_and_color, require_other_branch, BranchCoverage, Diagnostic,
    DiagnosticCategory, DiagnosticSeverity, DiagnosticSource, ExpressionAnalysis, FormProperty,
    FormSignature, FunctionSignature, LocaleCoverageOptions, MessageToAnalyze, NamedSpan,
    PublicMessage, QuickFix, QuickFixAction, ReferenceNode, Variable,
};
use linguini_syntax::{parse_locale, parse_schema, SourceId, Span};

#[test]
fn local_name_conflicts_are_reported_once_at_the_second_declaration() {
    let schema = parse_schema("greet\n").unwrap();
    for pair in [
        "let a = First\nlet a = Second\n",
        "fn Echo() { _ => First }\nfn Echo() { _ => Second }\n",
        "enum Echo { first }\nfn Echo() { _ => Second }\n",
        "let greet = First\n",
    ] {
        let locale = parse_locale(&format!("{pair}greet = Hello\n")).unwrap();
        let errors = analyze_locale_coverage(&schema, &locale)
            .into_iter()
            .filter(|item| item.severity == DiagnosticSeverity::Error)
            .collect::<Vec<_>>();
        let [error] = errors.as_slice() else {
            panic!("{pair}\n{errors:?}");
        };
        assert_eq!(error.code, "linguini.duplicate_declaration");
        assert_eq!(error.source_span, Some(locale.declarations()[1].span()));
        assert_eq!(error.related[0].span, locale.declarations()[0].span());
    }

    let schema = parse_schema("greet(label: String)\n").unwrap();
    let locale = parse_locale("let label = First\ngreet = {label}\n").unwrap();
    let errors = analyze_locale_coverage(&schema, &locale);
    assert_eq!(errors.len(), 1);
    assert_eq!(errors[0].code, "linguini.shadowed_name");
    assert_eq!(errors[0].related.len(), 1);
}

#[test]
fn overrides_can_replace_inherited_but_not_local_declarations() {
    let original = "fn Label() { _ => First }\n";
    let replacement = "override fn Label() { _ => Second }\n";
    for first in [original, "enum Label { first }\n"] {
        let local = parse_locale(&format!("{first}{replacement}")).unwrap();
        let diagnostics = analyze_locale_file(&local);
        let conflict = diagnostics
            .iter()
            .find(|d| d.code == "linguini.local_override")
            .unwrap();
        assert_eq!(conflict.source_span, Some(local.declarations()[1].span()));
        assert_eq!(conflict.related[0].span, local.declarations()[0].span());
    }

    let parent = parse_locale(original).unwrap();
    let child = parse_locale(replacement).unwrap();
    let diagnostics = crate::analyze_locale_project_with_fallbacks(
        &[],
        &child,
        &[&parent],
        LocaleCoverageOptions::default(),
    );
    assert!(
        !diagnostics
            .iter()
            .any(|d| d.severity == DiagnosticSeverity::Error),
        "{diagnostics:?}"
    );
}

#[test]
fn terminal_labels_use_display_width_and_tolerate_invalid_byte_ranges() {
    let marker_column = |prefix: &str| {
        let source = format!("{prefix}X\n");
        let diagnostic = Diagnostic::error("problem", Span::new(prefix.len(), prefix.len() + 1));
        let rendered = render_diagnostics("text.lgl", &source, &[diagnostic]).unwrap();
        rendered
            .lines()
            .find(|line| line.contains("╰") && line.contains("problem"))
            .unwrap_or_else(|| panic!("{rendered}"))
            .find('╰')
            .unwrap()
    };
    assert_eq!(marker_column("界"), marker_column("ab"));
    assert_eq!(marker_column("e\u{301}"), marker_column("e"));
    let diagnostic = Diagnostic::error("bad range", Span::new(1, usize::MAX))
        .with_related(Span::new(4, 2), "backwards");
    let rendered = render_diagnostics("text.lgl", "🍎x\n", &[diagnostic]).unwrap();
    assert!(
        rendered.contains("bad range") && rendered.contains("backwards"),
        "{rendered}"
    );
}

#[test]
fn renders_primary_span_related_span_note_and_quick_fix() {
    let diagnostic = Diagnostic::error("unknown type `Color`", Span::new(13, 18))
        .with_related(Span::new(0, 5), "while checking this message")
        .with_note("schema types must be declared before use")
        .with_quick_fix(QuickFix::hint("declare enum Color"));

    let rendered = render_diagnostics("shop.lgs", "paint(color: Color)\n", &[diagnostic])
        .expect("render diagnostics");

    assert_eq!(
        rendered,
        include_str!("../../../tests/fixtures/golden/snapshots/diagnostic-schema-syntax.txt")
    );
}

#[test]
fn renders_related_spans_from_their_own_sources() {
    let primary_source = "delivery = Delivered\n";
    let related_source = "delivery = Duplicate\n";
    let diagnostic = Diagnostic::error(
        "duplicate message `delivery`",
        Span::in_source(SourceId(2), 0, 8),
    )
    .with_related(Span::in_source(SourceId(1), 0, 8), "first declared here");
    let sources = [
        DiagnosticSource {
            source_id: SourceId(1),
            path: "locales/shop/en.lgl",
            source: primary_source,
        },
        DiagnosticSource {
            source_id: SourceId(2),
            path: "locales/shop/en-extra.lgl",
            source: related_source,
        },
    ];

    let rendered = render_diagnostics_with_sources_and_color(
        "fallback.lgl",
        "",
        &sources,
        &[diagnostic],
        false,
    )
    .expect("render diagnostics");

    assert!(rendered.contains("locales/shop/en-extra.lgl"));
    assert!(rendered.contains("locales/shop/en.lgl"));
    assert!(rendered.contains("first declared here"));
    assert!(!rendered.contains("related source #"));
}

#[test]
fn quick_fix_action_owns_command_id_and_replacement() {
    let fix = QuickFix::replacement(
        "replace value",
        super::Replacement {
            span: Span::new(2, 7),
            text: "fixed".to_owned(),
        },
    )
    .with_id("replace-value");

    assert_eq!(fix.action.id(), Some("replace-value"));
    let QuickFixAction::Replace { id, replacement } = &fix.action else {
        panic!("expected replacement action");
    };
    assert_eq!(id.as_deref(), Some("replace-value"));
    assert_eq!(replacement.span, Span::new(2, 7));
    assert_eq!(replacement.text, "fixed");
}

#[test]
fn locale_analysis_does_not_warn_about_empty_files_without_schema_context() {
    let locale = parse_locale("").expect("empty locale is syntactically valid");
    let diagnostics = analyze_locale_file(&locale);

    assert!(diagnostics.is_empty());
}

#[test]
fn locale_analysis_reports_incomplete_nested_enum_branch_coverage() {
    let locale = parse_locale(
        "enum Gender { male, female, neuter, other }\n\
             form SizeAdj(Plural, Gender) {\n\
               one {\n\
                 male => большой\n\
                 female => большая\n\
               }\n\
               _ => большие\n\
             }\n",
    )
    .expect("locale parses");

    let diagnostics = analyze_locale_file(&locale);

    assert_eq!(
        diagnostics
            .iter()
            .filter(|diagnostic| diagnostic.severity == DiagnosticSeverity::Error)
            .map(|diagnostic| diagnostic.message.as_str())
            .collect::<Vec<_>>(),
        [
            "function `SizeAdj` for enum `Gender` is missing branch `neuter`",
            "function `SizeAdj` for enum `Gender` is missing branch `other`"
        ]
    );
}

#[test]
fn locale_analysis_accepts_wildcard_for_enum_branch_coverage() {
    let locale = parse_locale(
        "enum Gender { male, female, neuter, other }\n\
             form SizeAdj(Plural, Gender) {\n\
               one {\n\
                 male => большой\n\
                 female => большая\n\
                 _ => большое\n\
               }\n\
               _ => большие\n\
             }\n",
    )
    .expect("locale parses");

    let diagnostics = analyze_locale_file(&locale);

    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.severity != DiagnosticSeverity::Error),
        "{diagnostics:?}"
    );
}

#[test]
fn project_expression_analysis_validates_inline_selectors_bindings_and_branches() {
    let schema = parse_schema(
        "enum Gender { masculine, feminine, other }\ngreeting(name: String, gender: Gender)\n",
    )
    .expect("schema");
    let locale = parse_locale(
        "greeting = Hello {fn(gender, label: name) {\n  masculine => dear {label}\n  feminine => kind {name}\n  _ => friend {label}\n}}\n",
    )
    .expect("locale");

    let diagnostics = analyze_locale_coverage(&schema, &locale);

    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.severity != DiagnosticSeverity::Error),
        "{diagnostics:#?}"
    );
}

#[test]
fn project_expression_analysis_checks_inline_branch_structure() {
    let schema = parse_schema("greeting(name: String)\n").expect("schema");
    let locale = parse_locale(
        "greeting = {fn(label: missing) { _ => {label} }} {fn() {\n  _ => first\n  later => unreachable\n}}\n",
    )
    .expect("locale");

    let diagnostics = analyze_locale_coverage(&schema, &locale);

    assert!(diagnostics
        .iter()
        .any(|diagnostic| diagnostic.message == "unknown variable `missing`"));
    assert!(diagnostics
        .iter()
        .any(|diagnostic| diagnostic.message == "branch `later` is unreachable after `_`"));
}

#[test]
fn project_expression_analysis_checks_inline_enum_coverage_and_variants() {
    let schema = parse_schema(
        "enum Gender { masculine, feminine, other }\n\
missing(gender: Gender)\nunknown(gender: Gender)\n",
    )
    .expect("schema");
    let locale = parse_locale(
        "missing = {fn(gender) {\n  masculine => Dear\n  feminine => Kind\n}}\n\
unknown = {fn(gender) {\n  masculine => Dear\n  typo => Wrong\n  _ => Friend\n}}\n",
    )
    .expect("locale");

    let diagnostics = analyze_locale_coverage(&schema, &locale);

    assert!(diagnostics.iter().any(|diagnostic| {
        diagnostic.code == "linguini.incomplete_match"
            && diagnostic.message.contains("missing branch `other`")
    }));
    assert!(diagnostics.iter().any(|diagnostic| {
        diagnostic.code == "linguini.unknown_enum_variant"
            && diagnostic.message.contains("unknown variant `typo`")
    }));
}

#[test]
fn project_expression_analysis_accepts_inline_plural_and_enum_alias_selectors() {
    let schema = parse_schema(
        "enum Gender { masculine, feminine, other }\n\
type Voice = Gender\n\
greeting(voice: Voice, count: Number)\n",
    )
    .expect("schema");
    let locale = parse_locale(
        "greeting = {fn(voice, Plural(count)) {\n\
  masculine {\n    one => One\n    other => Many\n  }\n\
  feminine {\n    one => One\n    other => Many\n  }\n\
  other {\n    one => One\n    other => Many\n  }\n\
}}\n",
    )
    .expect("locale");

    let diagnostics = analyze_locale_coverage(&schema, &locale);

    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.severity != DiagnosticSeverity::Error),
        "{diagnostics:#?}"
    );
}

#[test]
fn project_expression_analysis_resolves_types_across_schema_files() {
    let types = parse_schema("enum Gender { masculine, feminine }\n").expect("types schema");
    let messages =
        parse_schema("type Voice = Gender\ngreeting(voice: Voice)\n").expect("messages schema");
    let locale =
        parse_locale("greeting = {fn(voice) {\n  masculine => Dear\n  feminine => Kind\n}}\n")
            .expect("locale");

    let diagnostics = analyze_project_expressions_from_files(&[types, messages], &locale);

    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.severity != DiagnosticSeverity::Error),
        "{diagnostics:#?}"
    );
}

#[test]
fn project_locale_coverage_combines_schema_files_before_comparison() {
    let first = parse_schema("first\n").expect("first schema");
    let second = parse_schema("second\n").expect("second schema");
    let locale = parse_locale("first = First\n").expect("locale");

    let diagnostics = analyze_locale_project_coverage(&[first, second], &locale);

    assert_eq!(diagnostics.len(), 1, "{diagnostics:#?}");
    assert_eq!(
        diagnostics[0].message,
        "locale is missing 1 schema message: `second`"
    );
}

#[test]
fn project_expression_analysis_walks_inline_bindings_in_every_text_context() {
    let schema = parse_schema("enum Fruit { apple }\n").expect("schema");
    let locale = parse_locale(
        "let broken = {fn(value: missing_variable) { _ => {value} }}\n\
         fn choose(value: String) { _ => {fn(result: missing_function()) { _ => {value} }} }\n\
         impl Fruit {\n\
           apple { label = {fn(value: missing_form) { _ => {value} }} }\n\
         }\n",
    )
    .expect("locale");

    let diagnostics = analyze_project_expressions(&schema, &locale);

    for message in [
        "unknown variable `missing_variable`",
        "unknown function `missing_function`",
        "unknown variable `missing_form`",
    ] {
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.message == message),
            "missing diagnostic {message:?}: {diagnostics:#?}"
        );
    }
}

#[test]
fn inline_function_keeps_typed_bindings_out_of_dispatch() {
    let schema = parse_schema(
        "enum Tone { formal, casual }\n\
         greeting(name: String, tone: Tone, count: Number, amount: Decimal)\n",
    )
    .expect("schema");
    let locale = parse_locale(
        "greeting = {fn(tone, Plural(count), label: name, formatted: amount) {\n\
           formal {\n\
             one => {label}: {formatted @number}\n\
             other => {label}: {formatted @number}\n\
           }\n\
           casual {\n\
             _ => {name}: {formatted @number}\n\
           }\n\
         }}\n",
    )
    .expect("locale");

    let diagnostics = analyze_project_expressions(&schema, &locale);

    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.severity != DiagnosticSeverity::Error),
        "{diagnostics:#?}"
    );
}

#[test]
fn inline_function_rejects_non_dispatch_selector_types_and_unknown_binding_values() {
    let schema = parse_schema("summary(count: String)\n").expect("schema");
    let locale =
        parse_locale("summary = {fn(count, label: missing) { _ => {label} }}\n").expect("locale");

    let diagnostics = analyze_project_expressions(&schema, &locale);

    assert!(diagnostics.iter().any(|diagnostic| {
        diagnostic.code == "linguini.invalid_dispatch_type"
            && diagnostic.message.contains("got `String`")
    }));
    assert!(diagnostics
        .iter()
        .any(|diagnostic| diagnostic.message == "unknown variable `missing`"));
}

#[test]
fn inline_function_suggests_plural_for_raw_numeric_selectors() {
    let schema = parse_schema("summary(count: Number)\n").expect("schema");
    let locale = parse_locale("summary = {fn(count) { _ => fallback }}\n").expect("locale");

    let diagnostics = analyze_project_expressions(&schema, &locale);

    assert!(diagnostics.iter().any(|diagnostic| {
        diagnostic.code == "linguini.invalid_dispatch_type"
            && diagnostic
                .message
                .contains("wrap numeric values in `Plural(...)`")
    }));
}

#[test]
fn inline_function_branch_scope_inherits_enclosing_parameters_and_globals() {
    let schema = parse_schema("enum Tone { formal, casual }\ngreeting(name: String, tone: Tone)\n")
        .expect("schema");
    let locale = parse_locale(
        "let brand = Linguini\ngreeting = {fn(tone) {\n  formal => {brand}: Hello {name}\n  casual => {brand}: Hi {name}\n}}\n",
    )
    .expect("locale");

    let diagnostics = analyze_project_expressions(&schema, &locale);

    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.severity != DiagnosticSeverity::Error),
        "{diagnostics:#?}"
    );
}

#[test]
fn inline_function_binding_only_uses_the_structural_wildcard() {
    let schema = parse_schema("title(value: String)\n").expect("schema");
    let locale =
        parse_locale("title = {fn(label: value) { _ => {label}: {value} }}\n").expect("locale");

    let diagnostics = analyze_project_expressions(&schema, &locale);

    assert!(diagnostics.is_empty(), "{diagnostics:#?}");
}

#[test]
fn inline_binding_rhs_values_use_the_outer_scope_simultaneously() {
    let schema = parse_schema("title(name: String)\n").expect("schema");
    let locale =
        parse_locale("title = {fn(first: name, second: first) { _ => {first} {second} }}\n")
            .expect("locale");

    let diagnostics = analyze_project_expressions(&schema, &locale);

    assert_eq!(
        diagnostics
            .iter()
            .filter(|diagnostic| diagnostic.message == "unknown variable `first`")
            .count(),
        1,
        "{diagnostics:#?}"
    );
}

#[test]
fn nested_inline_functions_inherit_lexical_bindings_and_parameters() {
    let schema = parse_schema("enum Tone { formal, casual }\nsummary(tone: Tone, count: Number)\n")
        .expect("schema");
    let locale = parse_locale(
        "summary = {fn(tone, label: count) {\n  formal => {fn(Plural(count), copy: label) {\n    one => {tone}: {copy}\n    other => {tone}: {copy}\n  }}\n  casual => {label}\n}}\n",
    )
    .expect("locale");

    let diagnostics = analyze_project_expressions(&schema, &locale);

    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.severity != DiagnosticSeverity::Error),
        "{diagnostics:#?}"
    );
}

#[test]
fn inline_binding_can_call_a_named_function() {
    let schema = parse_schema("enum Tone { formal, casual }\ngreeting(name: String, tone: Tone)\n")
        .expect("schema");
    let locale = parse_locale(
        "fn Greeting(Tone, value: String) {\n  formal => Dear {value}\n  casual => Hi {value}\n}\ngreeting = {fn(tone, greet: Greeting(tone, name)) {\n  formal => {greet}\n  casual => {greet}\n}}\n",
    )
    .expect("locale");

    let diagnostics = analyze_locale_coverage(&schema, &locale);

    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.severity != DiagnosticSeverity::Error),
        "{diagnostics:#?}"
    );
}

#[test]
fn locale_analysis_reports_missing_impl_form_fallback() {
    let source = "enum Fruit { apple }\nimpl Fruit {\n  apple {\n    form nom(Plural) {\n      one => apple\n    }\n  }\n}\n";
    let locale = parse_locale(source).expect("locale parses");

    let diagnostics = analyze_locale_file(&locale);

    assert_eq!(diagnostics.len(), 1);
    assert!(diagnostics[0]
        .message
        .contains("impl `Fruit` variant `apple` form `nom` is missing required `other` branch"));
    let replacement = diagnostics[0].quick_fixes[0]
        .action
        .replacement()
        .expect("replacement");
    assert_eq!(replacement.text, "\n_ => TODO");
    assert_eq!(&source[replacement.span.start..replacement.span.end], "");
    assert!(source[replacement.span.start..].starts_with("\n    }\n"));
}

#[test]
fn locale_coverage_accepts_missing_locale_doc_comment() {
    let schema = parse_schema("/// Translator context\ndelivery\n").expect("schema parses");
    let locale = parse_locale("delivery = Delivered\n").expect("locale parses");

    let diagnostics = analyze_locale_coverage(&schema, &locale);

    assert!(diagnostics.is_empty(), "{diagnostics:?}");
}

#[test]
fn locale_coverage_groups_missing_schema_messages() {
    let schema = parse_schema("delivery\ncounted\n").expect("schema parses");
    let locale = parse_locale("delivery = Delivered\n").expect("locale parses");
    let diagnostics = analyze_locale_coverage(&schema, &locale);

    assert_eq!(diagnostics.len(), 1);
    assert_eq!(
        diagnostics[0].message,
        "locale is missing 1 schema message: `counted`"
    );
    assert_eq!(diagnostics[0].quick_fixes.len(), 2);
    assert_eq!(
        diagnostics[0]
            .quick_fixes
            .iter()
            .map(|fix| fix.title.as_str())
            .collect::<Vec<_>>(),
        [
            "add missing locale message stubs",
            "add locale message stub `counted`"
        ]
    );
}

#[test]
fn locale_coverage_groups_missing_grouped_schema_messages() {
    let schema =
        parse_schema("email_input {\n  label\n  placeholder\n  error\n}\n").expect("schema parses");
    let locale = parse_locale("email_input {\n  label = Email\n}\n").expect("locale parses");
    let diagnostics = analyze_locale_coverage(&schema, &locale);

    assert_eq!(diagnostics.len(), 1);
    assert_eq!(
        diagnostics[0].message,
        "locale is missing 2 schema messages: `email_input.placeholder`, `email_input.error`"
    );
    let replacement = diagnostics[0].quick_fixes[0]
        .action
        .replacement()
        .expect("quick fix replacement");
    let mut fixed = "email_input {\n  label = Email\n}\n".to_owned();
    fixed.insert_str(replacement.span.start, &replacement.text_for_source(&fixed));
    assert_eq!(
        fixed,
        "email_input {\n  label = Email\n  error = TODO\n  placeholder = TODO\n}\n"
    );
    assert!(analyze_locale_coverage(&schema, &parse_locale(&fixed).unwrap()).is_empty());
    assert!(replacement.text.contains("  placeholder = TODO"));
    assert!(replacement.text.contains("  error = TODO"));
}

#[test]
fn locale_message_coverage_uses_requested_warning_severity_for_missing_messages() {
    let diagnostics = analyze_locale_coverage_with_options(
        &parse_schema("delivery\n").expect("schema parses"),
        &parse_locale("").expect("empty locale parses"),
        LocaleCoverageOptions {
            missing_message_severity: DiagnosticSeverity::Warning,
            subject: "locale `ru`".to_owned(),
            quick_fix_id: None,
        },
    );

    assert_eq!(diagnostics[0].severity, DiagnosticSeverity::Warning);
    assert_eq!(diagnostics[0].source_span, None);
    assert_eq!(
        diagnostics[0].message,
        "locale `ru` is missing 1 schema message: `delivery`"
    );
}

#[test]
fn message_coverage_accepts_matching_public_messages() {
    let diagnostics = analyze_message_coverage(
        &[PublicMessage::new("delivery", Span::new(0, 8))],
        &[PublicMessage::new("delivery", Span::new(10, 18))],
    );

    assert!(diagnostics.is_empty());
}

#[test]
fn message_coverage_reports_missing_public_message() {
    let diagnostics =
        analyze_message_coverage(&[PublicMessage::new("delivery", Span::new(0, 8))], &[]);

    assert_eq!(diagnostics.len(), 1);
    assert_eq!(
        diagnostics[0].message,
        "missing locale implementation for public message `delivery`"
    );
}

#[test]
fn message_coverage_reports_unknown_public_message() {
    let diagnostics =
        analyze_message_coverage(&[], &[PublicMessage::new("delivery", Span::new(10, 18))]);

    assert_eq!(diagnostics.len(), 1);
    assert_eq!(
        diagnostics[0].message,
        "unknown public message implementation `delivery`"
    );
}

#[test]
fn enum_form_fields_validate_variants_and_keep_typed_stubs() {
    let schema = parse_schema(
        "enum Tone { formal, casual }\ntype Voice = Tone\nenum Fruit { apple, pear }\n",
    )
    .unwrap();
    for (field, valid) in [("Voice", "formal"), ("Mood", "happy")] {
        let source = |value: &str| {
            format!("enum Mood {{ happy }}\nimpl Fruit {{\n  apple {{\n    {field} = {value}\n  }}\n}}\n")
        };
        let invalid = parse_locale(&source("typo")).unwrap();
        let diagnostics = analyze_locale_coverage(&schema, &invalid);
        assert!(diagnostics
            .iter()
            .any(|d| d.code == "linguini.unknown_enum_variant"));
        assert!(diagnostics.iter().all(|d| d.quick_fixes.is_empty()));
        let mut fixed = source(valid);
        let locale = parse_locale(&fixed).unwrap();
        let diagnostics = analyze_locale_coverage(&schema, &locale);
        let [missing] = diagnostics.as_slice() else {
            panic!("{diagnostics:?}");
        };
        let edit = missing.quick_fixes[0].action.replacement().unwrap();
        assert!(edit.text.contains(&format!("{field} = {valid}")));
        fixed.insert_str(edit.span.start, &edit.text_for_source(&fixed));
        assert!(analyze_locale_coverage(&schema, &parse_locale(&fixed).unwrap()).is_empty());
    }
}

#[test]
fn map_coverage_checks_every_key_against_its_selector() {
    let schema = parse_schema(
        "enum Size { small, large }\ntype Fit = Size\ntype Cut = Fit\nenum Fruit { apple }\n",
    )
    .unwrap();
    let locale =
        parse_locale("impl Fruit { apple { form label(Cut) { small, large => Any } } }").unwrap();
    let diagnostics = analyze_locale_coverage(&schema, &locale);
    assert!(diagnostics.is_empty(), "{diagnostics:?}");
    for (selector, arms, expected) in [
        ("Size", "small, large => Any", None),
        ("when: Date", "_ => {when}", None),
        (
            "when: Date",
            "other => Not a wildcard",
            Some("linguini.incomplete_match"),
        ),
        ("Plural", "one, other => Any", None),
        (
            "Size",
            "small, other => Any\n_ => Default",
            Some("linguini.unknown_enum_variant"),
        ),
        ("Size", "small => Any", Some("linguini.incomplete_match")),
        (
            "Plural",
            "one, bogus => Any\n_ => Default",
            Some("linguini.unknown_plural_category"),
        ),
        (
            "Plural",
            "one => Any\none, other => Default",
            Some("linguini.duplicate_branch"),
        ),
        (
            "Missing",
            "_ => Any",
            Some("linguini.unknown_dispatch_type"),
        ),
    ] {
        let source = format!("enum Size {{ small, large }}\nenum Fruit {{ apple }}\nimpl Fruit {{ apple {{ form label({selector}) {{ {arms} }} }} }}");
        let locale = parse_locale(&source).unwrap();
        let diagnostics = analyze_locale_file(&locale);
        let codes: Vec<_> = diagnostics
            .iter()
            .filter(|d| d.severity == DiagnosticSeverity::Error)
            .map(|d| d.code)
            .collect();
        assert_eq!(codes, expected.as_slice(), "{source}\n{diagnostics:?}");
    }
}

#[test]
fn coverage_edits_preserve_sources_and_produce_valid_declarations() {
    let id = SourceId(71);
    for (source, title, expected) in [
        ("enum Size { small, large }\r\nform Label(Size) {\r\n\tsmall => Small\r\n}\r\n", "add branch `large`", "large => TODO"),
        ("enum Size { small, large }\nform Label(Size, Plural) { small { _ => Small } }\n", "add branch `large`", "large {"),
        ("enum Fruit { apple, pear }\nimpl Fruit {\n  apple {\n    label = Apple\n    form count(Plural) { _ => apples }\n  }\n}\n", "add variant `pear`", "form count(Plural)"),
        ("enum Fruit { apple }\nimpl Fruit { apple { form count(Plural) { one => apple } } }\n", "add `_` branch", "_ => TODO"),
    ] {
        let locale = linguini_syntax::parse_locale_in(source, id).unwrap();
        let diagnostics = analyze_locale_file(&locale);
        let (diagnostic, fix) = diagnostics.iter().find_map(|diagnostic| {
            diagnostic.quick_fixes.iter().find(|fix| fix.title == title).map(|fix| (diagnostic, fix))
        }).unwrap_or_else(|| panic!("{diagnostics:?}"));
        let edit = fix.action.replacement().unwrap();
        assert_eq!(diagnostic.source_span.unwrap().source, id);
        assert_eq!(edit.span.source, id);
        assert!(edit.text.contains(expected), "{edit:?}");
        let mut fixed = source.to_owned();
        let inserted = edit.text_for_source(source);
        if source.contains('\r') {
            assert_eq!(inserted, "\r\n\tlarge => TODO");
        }
        if title == "add variant `pear`" {
            assert!(inserted.starts_with("\n\n  pear {\n    label = TODO\n"), "{inserted}");
        }
        fixed.replace_range(edit.span.start..edit.span.end, &inserted);
        let locale = parse_locale(&fixed).unwrap_or_else(|errors| panic!("{fixed}\n{errors:?}"));
        assert!(linguini_syntax::validate_locale_ast(&locale).is_empty(), "{fixed}");
        let remaining = analyze_locale_file(&locale);
        assert!(!remaining.iter().any(|d| d.severity == DiagnosticSeverity::Error), "{fixed}\n{remaining:?}");
    }
}

#[test]
fn branch_coverage_reports_missing_enum_variant() {
    let diagnostics = analyze_branch_coverage(BranchCoverage {
        subject: "form `Fruit.nom`",
        enum_name: "Fruit",
        variants: vec![
            NamedSpan::new("apple", Span::new(5, 10)),
            NamedSpan::new("pear", Span::new(13, 17)),
        ],
        branches: vec![NamedSpan::new("apple", Span::new(30, 35))],
        span: Span::new(20, 40),
    });

    assert_eq!(diagnostics.len(), 1);
    assert_eq!(
        diagnostics[0].message,
        "form `Fruit.nom` for enum `Fruit` is missing branch `pear`"
    );
    assert_eq!(diagnostics[0].related.len(), 1);
    assert_eq!(diagnostics[0].quick_fixes.len(), 1);
    assert_eq!(diagnostics[0].quick_fixes[0].title, "add branch `pear`");
}

#[test]
fn required_other_branch_reports_missing_fallback() {
    let diagnostics = require_other_branch(
        "plural map `Fruit.nom`",
        &[NamedSpan::new("one", Span::new(0, 3))],
        Span::new(0, 12),
    );

    assert_eq!(diagnostics.len(), 1);
    assert_eq!(
        diagnostics[0].message,
        "plural map `Fruit.nom` is missing required `other` branch"
    );
    assert_eq!(diagnostics[0].quick_fixes.len(), 1);
    assert_eq!(diagnostics[0].quick_fixes[0].title, "add `_` branch");
    assert_eq!(
        diagnostics[0].quick_fixes[0]
            .action
            .replacement()
            .expect("replacement")
            .text,
        "\n_ => TODO"
    );
}

#[test]
fn required_other_branch_accepts_fallback() {
    let diagnostics = require_other_branch(
        "plural map `Fruit.nom`",
        &[NamedSpan::new("other", Span::new(0, 5))],
        Span::new(0, 12),
    );

    assert!(diagnostics.is_empty());
}

#[test]
fn expression_analysis_accepts_valid_delivery_message() {
    let locale = parse_locale("delivery = {Delivered(count, fruit.Gender)} {fruit.nom(count)}\n")
        .expect("locale parses");
    let value = message_value(&locale, "delivery");
    let diagnostics = analyze_expressions(ExpressionAnalysis {
        variables: vec![],
        messages: vec![MessageToAnalyze::new(
            "delivery",
            value,
            vec![
                Variable::new("count", "Number", Span::new(0, 0)),
                Variable::new("fruit", "Fruit", Span::new(0, 0)),
            ],
        )],
        functions: vec![FunctionSignature::new("Delivered", 2, Span::new(12, 21))],
        forms: vec![FormSignature::new(
            "Fruit",
            vec![
                FormProperty::new("Gender", Span::new(0, 0)),
                FormProperty::plural("nom", Span::new(0, 0)),
            ],
            Span::new(0, 0),
        )],
    });

    assert!(diagnostics.is_empty(), "{diagnostics:?}");
}

#[test]
fn expression_analysis_reports_unknown_variable() {
    let locale = parse_locale("delivery = {fruit.nom}\n").expect("locale parses");
    let diagnostics = analyze_expressions(ExpressionAnalysis {
        variables: vec![],
        messages: vec![MessageToAnalyze::new(
            "delivery",
            message_value(&locale, "delivery"),
            vec![],
        )],
        functions: vec![],
        forms: vec![],
    });

    assert_eq!(diagnostics.len(), 1);
    assert_eq!(diagnostics[0].message, "unknown variable `fruit`");
}

#[test]
fn expression_analysis_reports_unknown_form_property() {
    let locale = parse_locale("delivery = {fruit.acc}\n").expect("locale parses");
    let diagnostics = analyze_expressions(ExpressionAnalysis {
        variables: vec![],
        messages: vec![MessageToAnalyze::new(
            "delivery",
            message_value(&locale, "delivery"),
            vec![Variable::new("fruit", "Fruit", Span::new(0, 0))],
        )],
        functions: vec![],
        forms: vec![FormSignature::new(
            "Fruit",
            vec![FormProperty::new("nom", Span::new(0, 0))],
            Span::new(0, 0),
        )],
    });

    assert_eq!(diagnostics.len(), 1);
    assert_eq!(
        diagnostics[0].message,
        "unknown form property `acc` on type `Fruit`"
    );
}

#[test]
fn expression_analysis_reports_function_arity() {
    let locale = parse_locale("delivery = {size(fruit)}\n").expect("locale parses");
    let diagnostics = analyze_expressions(ExpressionAnalysis {
        variables: vec![],
        messages: vec![MessageToAnalyze::new(
            "delivery",
            message_value(&locale, "delivery"),
            vec![Variable::new("fruit", "Fruit", Span::new(0, 0))],
        )],
        functions: vec![FunctionSignature::new("size", 2, Span::new(0, 0))],
        forms: vec![],
    });

    assert_eq!(diagnostics.len(), 1);
    assert_eq!(
        diagnostics[0].message,
        "function `size` expects 2 argument(s), got 1"
    );
}

#[test]
fn expression_analysis_reports_unknown_function_call() {
    let locale = parse_locale("delivery = {missing(fruit)}\n").expect("locale parses");
    let diagnostics = analyze_expressions(ExpressionAnalysis {
        variables: vec![],
        messages: vec![MessageToAnalyze::new(
            "delivery",
            message_value(&locale, "delivery"),
            vec![Variable::new("fruit", "Fruit", Span::new(0, 0))],
        )],
        functions: vec![],
        forms: vec![],
    });

    assert_eq!(diagnostics.len(), 1);
    assert_eq!(diagnostics[0].message, "unknown function `missing`");
}

#[test]
fn expression_analysis_accepts_int_plural_argument() {
    let locale =
        parse_locale("delivery = {SizeAdj(size, count, fruit.Gender)}\n").expect("locale parses");
    let diagnostics = analyze_expressions(ExpressionAnalysis {
        variables: vec![],
        messages: vec![MessageToAnalyze::new(
            "delivery",
            message_value(&locale, "delivery"),
            vec![
                Variable::new("size", "Size", Span::new(0, 0)),
                Variable::new("count", "Number", Span::new(0, 0)),
                Variable::new("fruit", "Fruit", Span::new(0, 0)),
            ],
        )],
        functions: vec![FunctionSignature::new("SizeAdj", 3, Span::new(0, 0))],
        forms: vec![FormSignature::new(
            "Fruit",
            vec![FormProperty::new("Gender", Span::new(0, 0))],
            Span::new(0, 0),
        )],
    });

    assert!(diagnostics.is_empty(), "{diagnostics:?}");
}

#[test]
fn function_pattern_analysis_reports_dispatch_depth() {
    let locale = parse_locale("form Choose(Gender, Size) {\n  male => ok\n  _ => ok\n}\n")
        .expect("locale parses");
    let diagnostics = analyze_function_patterns(&locale);

    assert_eq!(diagnostics.len(), 1);
    assert_eq!(
        diagnostics[0].message,
        "function `Choose` branch pattern expects 2 value(s), got 1"
    );
}

#[test]
fn function_pattern_analysis_accepts_selector_free_bodies_but_rejects_dispatch() {
    for source in [
        "fn Ready() { _ => ready }\n",
        "form Ready() { _ => ready }\n",
        "fn Echo(value: String) { _ => {value} }\n",
        "fn Join(left: String, right: String) { _ => {left}{right} }\n",
        "override fn Echo(value: String) { _ => {value} }\n",
    ] {
        let locale = parse_locale(source).unwrap();
        let diagnostics = analyze_function_patterns(&locale);
        assert!(diagnostics.is_empty(), "{source}: {diagnostics:?}");
    }
    for source in [
        "fn Echo(value: String) { other => {value} }\n",
        "fn Echo(value: String) { _ { _ => {value} } }\n",
        "fn Echo(value: String) { other { _ => {value} } }\n",
    ] {
        let locale = parse_locale(source).unwrap();
        let diagnostics = analyze_function_patterns(&locale);
        assert_eq!(diagnostics.len(), 1, "{source}: {diagnostics:?}");
        assert!(diagnostics[0].message.contains("expects 0 value(s)"));
    }
}

#[test]
fn expression_analysis_reports_ambiguous_implicit_plural_argument() {
    let locale = parse_locale("summary = {fruit.nom}\n").expect("locale parses");
    let diagnostics = analyze_expressions(ExpressionAnalysis {
        variables: vec![],
        messages: vec![MessageToAnalyze::new(
            "summary",
            message_value(&locale, "summary"),
            vec![
                Variable::new("apples", "Number", Span::new(0, 0)),
                Variable::new("pears", "Number", Span::new(0, 0)),
                Variable::new("fruit", "Fruit", Span::new(0, 0)),
            ],
        )],
        functions: vec![],
        forms: vec![FormSignature::new(
            "Fruit",
            vec![FormProperty::plural("nom", Span::new(0, 0))],
            Span::new(0, 0),
        )],
    });

    assert_eq!(diagnostics.len(), 1);
    assert_eq!(
        diagnostics[0].message,
        "ambiguous implicit plural argument for `fruit.nom`; pass a numeric argument explicitly"
    );
    assert_eq!(
        diagnostics[0]
            .quick_fixes
            .iter()
            .map(|fix| fix.title.as_str())
            .collect::<Vec<_>>(),
        ["pass `apples` explicitly", "pass `pears` explicitly"]
    );
}

#[test]
fn expression_analysis_accepts_single_implicit_plural_argument() {
    let locale = parse_locale("summary = {fruit.nom}\n").expect("locale parses");
    let diagnostics = analyze_expressions(ExpressionAnalysis {
        variables: vec![],
        messages: vec![MessageToAnalyze::new(
            "summary",
            message_value(&locale, "summary"),
            vec![
                Variable::new("count", "Number", Span::new(0, 0)),
                Variable::new("fruit", "Fruit", Span::new(0, 0)),
            ],
        )],
        functions: vec![],
        forms: vec![FormSignature::new(
            "Fruit",
            vec![FormProperty::plural("nom", Span::new(0, 0))],
            Span::new(0, 0),
        )],
    });

    assert!(diagnostics.is_empty(), "{diagnostics:?}");
}

#[test]
fn reference_cycle_analysis_reports_cycle() {
    let diagnostics = detect_reference_cycles(&[ReferenceNode::new(
        "delivery",
        vec![NamedSpan::new("delivery", Span::new(4, 12))],
        Span::new(0, 12),
    )]);

    assert_eq!(diagnostics.len(), 1);
    assert_eq!(
        diagnostics[0].message,
        "cyclic reference `delivery -> delivery`"
    );
}

#[test]
fn zero_argument_call_is_not_treated_as_a_reference() {
    let locale = parse_locale("delivery = {ready()}\n").expect("locale parses");
    let diagnostics = analyze_expressions(ExpressionAnalysis {
        variables: vec![Variable::new("ready", "String", Span::new(0, 0))],
        messages: vec![MessageToAnalyze::new(
            "delivery",
            message_value(&locale, "delivery"),
            vec![],
        )],
        functions: vec![FunctionSignature::new("ready", 0, Span::new(0, 0))],
        forms: vec![],
    });

    assert!(diagnostics.is_empty(), "{diagnostics:#?}");
}

#[test]
fn explicit_plural_argument_must_be_numeric() {
    let locale = parse_locale("delivery = {Plural(label)}\n").expect("locale parses");
    let diagnostics = analyze_expressions(ExpressionAnalysis {
        variables: vec![],
        messages: vec![MessageToAnalyze::new(
            "delivery",
            message_value(&locale, "delivery"),
            vec![Variable::new("label", "String", Span::new(0, 0))],
        )],
        functions: vec![],
        forms: vec![],
    });

    assert_eq!(diagnostics.len(), 1);
    assert_eq!(diagnostics[0].code, "linguini.type_mismatch");
}

#[test]
fn lowercase_plural_call_is_not_an_intrinsic() {
    let locale = parse_locale("delivery = {plural(count)}\n").expect("locale parses");
    let diagnostics = analyze_expressions(ExpressionAnalysis {
        variables: vec![],
        messages: vec![MessageToAnalyze::new(
            "delivery",
            message_value(&locale, "delivery"),
            vec![Variable::new("count", "Number", Span::new(0, 0))],
        )],
        functions: vec![],
        forms: vec![],
    });

    assert_eq!(diagnostics.len(), 1);
    assert_eq!(diagnostics[0].message, "unknown function `plural`");
}

#[test]
fn implicit_plural_requires_a_numeric_variable() {
    let locale = parse_locale("delivery = {fruit.nom}\n").expect("locale parses");
    let diagnostics = analyze_expressions(ExpressionAnalysis {
        variables: vec![],
        messages: vec![MessageToAnalyze::new(
            "delivery",
            message_value(&locale, "delivery"),
            vec![Variable::new("fruit", "Fruit", Span::new(0, 0))],
        )],
        functions: vec![],
        forms: vec![FormSignature::new(
            "Fruit",
            vec![FormProperty::plural("nom", Span::new(0, 0))],
            Span::new(0, 0),
        )],
    });

    assert_eq!(diagnostics.len(), 1);
    assert_eq!(diagnostics[0].code, "linguini.missing_plural_argument");
}

#[test]
fn typed_function_arguments_are_checked() {
    let locale = parse_locale("delivery = {choose(label)}\n").expect("locale parses");
    let diagnostics = analyze_expressions(ExpressionAnalysis {
        variables: vec![],
        messages: vec![MessageToAnalyze::new(
            "delivery",
            message_value(&locale, "delivery"),
            vec![Variable::new("label", "String", Span::new(0, 0))],
        )],
        functions: vec![FunctionSignature::typed(
            "choose",
            ["Number"],
            Span::new(0, 0),
        )],
        forms: vec![],
    });

    assert_eq!(diagnostics.len(), 1);
    assert_eq!(diagnostics[0].code, "linguini.type_mismatch");
}

#[test]
fn wildcard_order_duplicates_and_unreachable_arms_are_diagnosed() {
    let diagnostics = analyze_branch_coverage(BranchCoverage {
        subject: "form `Choose`",
        enum_name: "Gender",
        variants: vec![NamedSpan::new("male", Span::new(0, 4))],
        branches: vec![
            NamedSpan::new("_", Span::new(10, 11)),
            NamedSpan::new("male", Span::new(12, 16)),
            NamedSpan::new("male", Span::new(17, 21)),
        ],
        span: Span::new(10, 21),
    });

    assert!(diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "linguini.wildcard_order"));
    assert!(diagnostics
        .iter()
        .any(|diagnostic| diagnostic.lint_name == Some("unreachable_arm")));
    assert!(diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "linguini.duplicate_branch"));
}

#[test]
fn complete_enum_with_wildcard_reports_redundant_wildcard_lint() {
    let diagnostics = analyze_branch_coverage(BranchCoverage {
        subject: "form `Choose`",
        enum_name: "Gender",
        variants: vec![NamedSpan::new("male", Span::new(0, 4))],
        branches: vec![
            NamedSpan::new("male", Span::new(10, 14)),
            NamedSpan::new("_", Span::new(15, 16)),
        ],
        span: Span::new(10, 16),
    });

    assert_eq!(diagnostics.len(), 1);
    assert_eq!(diagnostics[0].lint_name, Some("redundant_wildcard"));
    assert_eq!(diagnostics[0].category, DiagnosticCategory::Lint);
}

#[test]
fn stub_planning_rejects_conflicting_paths_and_needs_existing_group_offsets() {
    use crate::locale::{
        analyze_locale_message_coverage, locale_message_stub_edits, ImplementedLocaleMessage,
        RequiredLocaleMessage,
    };
    for paths in [&["a", "a.b"], &["a.b", "a"], &["a", "a"], &["a..b", "c"]] {
        assert!(locale_message_stub_edits(None, paths).is_err());
    }
    let span = Span::new(0, 8);
    let diagnostics = analyze_locale_message_coverage(
        &[
            RequiredLocaleMessage::new("cart.item", span),
            RequiredLocaleMessage::new("cart.total", span),
        ],
        &[ImplementedLocaleMessage::new("cart.item", span)],
        span,
    );
    assert_eq!(diagnostics.len(), 1);
    assert!(diagnostics[0].quick_fixes.is_empty());
}

#[test]
fn nested_message_groups_use_canonical_paths_and_recursive_stubs() {
    let schema = parse_schema("shop { main { title subtitle } }\n").expect("nested schema parses");
    let locale = parse_locale("shop { main { title = Shop } }\n").expect("nested locale parses");
    let diagnostics = analyze_locale_coverage(&schema, &locale);

    let missing = diagnostics
        .iter()
        .find(|diagnostic| diagnostic.message.contains("shop.main.subtitle"))
        .expect("nested missing message");
    let replacement = missing.quick_fixes[0]
        .action
        .replacement()
        .expect("recursive stub replacement");
    let mut fixed = "shop { main { title = Shop } }\n".to_owned();
    fixed.insert_str(replacement.span.start, &replacement.text_for_source(&fixed));
    assert_eq!(fixed.matches("shop {").count(), 1);
    assert_eq!(fixed.matches("main {").count(), 1);
    assert!(fixed.contains("subtitle = TODO"));
    assert!(analyze_locale_coverage(&schema, &parse_locale(&fixed).unwrap()).is_empty());
}

#[test]
fn fallback_cycle_reports_each_edge_at_its_own_source() {
    let base =
        linguini_syntax::parse_locale_in("let a = {b}\nlet b = base\n", SourceId(11)).unwrap();
    let child = linguini_syntax::parse_locale_in("override let b = {a}\n", SourceId(12)).unwrap();
    let diagnostics = crate::analyze_locale_project_with_fallbacks(
        &[],
        &child,
        &[&base],
        LocaleCoverageOptions::default(),
    );
    let [cycle] = diagnostics.as_slice() else {
        panic!("{diagnostics:?}");
    };
    assert_eq!(cycle.code, "linguini.reference_cycle");
    assert_eq!(cycle.source_span.unwrap().source, SourceId(12));
    assert_eq!(cycle.related.len(), 2);
    assert_eq!(cycle.related[0].span, Span::in_source(SourceId(11), 9, 10));
    assert_eq!(cycle.related[1].span, Span::in_source(SourceId(12), 18, 19));
    let parent =
        linguini_syntax::parse_locale_in("let a = {b}\nlet b = {a}\n", SourceId(11)).unwrap();
    let empty = linguini_syntax::parse_locale_in("", SourceId(12)).unwrap();
    assert!(crate::analyze_locale_project_with_fallbacks(
        &[],
        &empty,
        &[&parent],
        LocaleCoverageOptions::default(),
    )
    .is_empty());
}

#[test]
fn cycle_reports_real_edges_without_inventing_alphabetical_paths() {
    let nodes = [("a", "c"), ("b", "a"), ("c", "b"), ("a", "b")]
        .into_iter()
        .enumerate()
        .map(|(i, (source, target))| {
            let span = Span::in_source(SourceId(10 + i as u32), 0, 1);
            ReferenceNode::new(source, vec![NamedSpan::new(target, span)], span)
        })
        .collect::<Vec<_>>();
    let diagnostics = detect_reference_cycles(&nodes);
    let [duplicate, cycle] = diagnostics.as_slice() else {
        panic!("{diagnostics:?}");
    };
    assert_eq!(duplicate.code, "linguini.duplicate_reference_node");
    assert_eq!(duplicate.source_span, Some(nodes[3].span));
    assert_eq!(duplicate.related[0].span, nodes[0].span);
    assert_eq!(cycle.message, "cyclic reference component `a, b, c`");
    assert_eq!(cycle.related.len(), 3);
    for (edge, node) in cycle.related.iter().zip(&nodes) {
        assert_eq!(edge.span, node.span);
        assert_eq!(
            edge.message,
            format!("`{}` references `{}`", node.name, node.references[0].name)
        );
    }
}

#[test]
fn reference_cycle_analysis_reports_one_scc_with_all_edges() {
    let diagnostics = detect_reference_cycles(&[
        ReferenceNode::new(
            "a",
            vec![NamedSpan::new("b", Span::new(1, 2))],
            Span::new(0, 2),
        ),
        ReferenceNode::new(
            "b",
            vec![NamedSpan::new("a", Span::new(4, 5))],
            Span::new(3, 5),
        ),
    ]);

    assert_eq!(diagnostics.len(), 1);
    assert_eq!(diagnostics[0].related.len(), 2);
    assert_eq!(diagnostics[0].code, "linguini.reference_cycle");
}

#[test]
fn project_expression_analysis_checks_real_message_calls() {
    let schema = parse_schema("delivery(count: Number)\n").expect("schema parses");
    let locale = parse_locale(
        "fn choose(Number, value: String) { _ => {value} }\ndelivery = {choose(count, count)}\n",
    )
    .expect("locale parses");
    let diagnostics = analyze_project_expressions(&schema, &locale);

    assert!(diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "linguini.type_mismatch"));
}

#[test]
fn project_expression_analysis_honors_typed_form_map_selectors() {
    let schema = parse_schema(
        "enum Fruit { apple }\nenum Gender { male, other }\ndelivery(fruit: Fruit, gender: Gender)\n",
    )
    .expect("schema parses");
    let locale = parse_locale(
        "impl Fruit {\n\
           apple {\n\
             form label(gender: Gender) {\n\
               male => He\n\
               _ => They\n\
             }\n\
           }\n\
         }\n\
         delivery = {fruit.label(gender)}\n",
    )
    .expect("locale parses");

    let diagnostics = analyze_project_expressions(&schema, &locale);

    assert!(diagnostics.is_empty(), "{diagnostics:#?}");
}

#[test]
fn project_expression_analysis_resolves_aliases_and_numeric_plural_arguments() {
    let schema = parse_schema(
        "enum Fruit { apple }\n\
         type Produce = Fruit\n\
         type Money = Decimal\n\
         type ShortDate = Date\n\
         delivery(fruit: Produce, count: Number, amount: Money, date: ShortDate)\n",
    )
    .expect("schema parses");
    let locale = parse_locale(
        "impl Fruit {\n\
           apple {\n\
             form label(Plural) {\n\
               one => apple\n\
               _ => apples\n\
             }\n\
           }\n\
         }\n\
         form Delivered(Plural) {\n\
           one => Delivered\n\
           _ => Delivered\n\
         }\n\
         delivery = {Delivered(count)} {fruit.label(count)} {amount @currency(code = \"USD\")} {date @date}\n",
    )
    .expect("locale parses");

    let diagnostics = analyze_project_expressions(&schema, &locale);

    assert!(diagnostics.is_empty(), "{diagnostics:#?}");
}

#[test]
fn source_less_diagnostic_has_no_source_span() {
    let diagnostic = Diagnostic::error("project problem", Span::new(0, 0)).without_source();

    assert!(diagnostic.source_span.is_none());
}

#[test]
fn function_style_lints_are_attached_by_name() {
    let locale = parse_locale(
        "enum Gender { male, female }\n\
         fn Same(Gender) {\n\
           male => same\n\
           female => same\n\
         }\n",
    )
    .expect("locale parses");
    let diagnostics = analyze_locale_file(&locale);
    let lint_names = diagnostics
        .iter()
        .filter_map(|diagnostic| diagnostic.lint_name)
        .collect::<std::collections::BTreeSet<_>>();

    assert!(lint_names.contains("fn_without_strings"));
    assert!(lint_names.contains("collapsible_arms"));

    for source in [
        "fn Echo(value: String) { _ => {value} }\n",
        "fn Numeric(value: Number) { _ => {value @number} }\n",
        "fn Receipt(value: Date) { _ => {value @date} }\n",
        "fn Flag(value: Boolean) { _ => {value} }\n",
    ] {
        let locale = parse_locale(source).unwrap();
        let diagnostics = analyze_locale_file(&locale);
        assert!(
            diagnostics.is_empty(),
            "named payloads require fn regardless of type: {source}: {diagnostics:?}"
        );
    }
}

#[test]
fn non_dispatchable_primitive_is_rejected() {
    let locale = parse_locale("form ByDate(Date) { _ => today }\n").expect("locale parses");
    let diagnostics = analyze_locale_file(&locale);

    assert!(diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "linguini.invalid_dispatch_type"));
}

fn message_value(locale: &linguini_syntax::LocaleFile, name: &str) -> linguini_syntax::TextPattern {
    locale
        .declarations()
        .iter()
        .find_map(|declaration| match declaration {
            linguini_syntax::LocaleDeclaration::Message(message) if message.name.value == name => {
                Some(message.value.clone())
            }
            _ => None,
        })
        .expect("message exists")
}

#[test]
fn formatted_call_arguments_and_inline_payloads_have_string_results() {
    let schema = parse_schema("message(value: Number)\n").unwrap();
    for body in [
        "{Echo(value @number)}",
        "{Echo(Echo(value @number))}",
        "{fn(copy: value @number) { _ => {Echo(copy)} }}",
    ] {
        let locale = parse_locale(&format!(
            "fn Echo(text: String) {{ _ => {{text}} }}\nmessage = {body}\n"
        ))
        .unwrap();
        let diagnostics = analyze_project_expressions(&schema, &locale);
        assert!(
            !diagnostics
                .iter()
                .any(|diagnostic| diagnostic.severity == DiagnosticSeverity::Error),
            "{body}: {diagnostics:?}"
        );
    }
    let locale = parse_locale(
        "fn Echo(text: String) { _ => {text} }\nmessage = {Echo(value @number) @missing}\n",
    )
    .unwrap();
    assert!(analyze_project_expressions(&schema, &locale)
        .iter()
        .any(|diagnostic| diagnostic.code == "linguini.unknown_formatter"));
}

#[test]
fn unnamed_form_calls_resolve_typed_receivers_and_validate_arguments() {
    let schema = parse_schema("enum Fruit { apple, pear }\ntype Item = Fruit\nroot(fruit: Item, count: Number, text: String)\n").unwrap();
    let forms = "impl Fruit { apple { one => apple\n_ => apples\nlabel = Apple\nform display(Plural) { one => apple\n_ => apples } }\npear { one => pear\n_ => pears\nlabel = Pear\nform display(Plural) { one => pear\n_ => pears } } }\n";
    let valid = format!(
        "{forms}{}",
        r#"fn Echo(value: String) { _ => {value} }
fn Forward(fruit: Item, count: Number) { _ => {fruit(count)} }
root = {fruit(count)} {fruit.display(count)} {fruit(Plural(count))} {Echo(fruit(count))} {Forward(fruit, count)} {fn(item: fruit) { _ => {item(count)} }}
"#
    );
    assert!(analyze_project_expressions(&schema, &parse_locale(&valid).unwrap()).is_empty());
    for (call, expected) in [
        (
            "fruit()",
            "unnamed form `Fruit` expects 1 argument(s), got 0",
        ),
        (
            "fruit(count, count)",
            "unnamed form `Fruit` expects 1 argument(s), got 2",
        ),
        (
            "fruit(text)",
            "argument 1 to unnamed form `Fruit` expects `Plural`, got `String`",
        ),
        (
            "fruit.display(text)",
            "argument 1 to form property `Fruit.display` expects `Plural`, got `String`",
        ),
        (
            "fruit.display()",
            "form property `Fruit.display` expects 1 argument(s), got 0",
        ),
        ("text(count)", "type `String` has no unnamed form"),
        ("missing(count)", "unknown function `missing`"),
    ] {
        let locale = parse_locale(&format!("{forms}root = {{{call}}}\n")).unwrap();
        let diagnostics = analyze_project_expressions(&schema, &locale);
        assert_eq!(diagnostics.len(), 1, "{call}: {diagnostics:#?}");
        assert_eq!(diagnostics[0].message, expected);
    }
    let incomplete = parse_locale("impl Fruit { apple { one => apple\n_ => apples }\npear { label = Pear\nform display(Plural) { one => pear\n_ => pears } } }\nroot = {fruit(count)}\n").unwrap();
    assert!(analyze_project_expressions(&schema, &incomplete)
        .iter()
        .any(|diagnostic| diagnostic.message == "type `Fruit` has no unnamed form"));
}

#[test]
fn inherited_globals_keep_priority_whole_declarations_and_source_local_diagnostics() {
    use linguini_syntax::{parse_locale_in, parse_schema_in};
    let schema = parse_schema_in(
        "enum Fruit { apple }\nsummary(fruit: Fruit, count: Number)\nother\n",
        SourceId(1),
    )
    .unwrap();
    let source = "let label = LOCAL\nsummary = {fruit.label}|{render(count)}|{suffix}|{render}\n";
    let locale = parse_locale_in(source, SourceId(2)).unwrap();
    let parent = parse_locale_in("impl Fruit { apple { label = PARENT } }\n", SourceId(3)).unwrap();
    let base = parse_locale_in(
        concat!(
            "let label = BASE\nlet suffix = SUFFIX\nlet render = VALUE\n",
            "fn render(count: Number) { _ => {label}:{count} }\n",
            "enum Tone { formal, casual }\n",
            "impl Fruit { apple { label = BASE\ntail = BASE_TAIL } }\n",
            "other = OTHER\n",
        ),
        SourceId(4),
    )
    .unwrap();
    let analyze = |locale: &linguini_syntax::LocaleFile| {
        super::analyze_locale_project_with_fallbacks(
            std::slice::from_ref(&schema),
            locale,
            &[&parent, &base],
            LocaleCoverageOptions {
                missing_message_severity: DiagnosticSeverity::Warning,
                ..Default::default()
            },
        )
    };
    let diagnostics = analyze(&locale);
    assert!(
        diagnostics
            .iter()
            .all(|item| item.severity != DiagnosticSeverity::Error),
        "{diagnostics:?}"
    );
    assert!(
        diagnostics
            .iter()
            .any(|item| item.message.contains("missing 1 schema message: `other`")),
        "{diagnostics:?}"
    );
    for (replacement, expected) in [
        ("fruit.tail", "unknown form property `tail`"),
        ("render(fruit)", "expects `Number`, got `Fruit`"),
    ] {
        let target = if replacement == "fruit.tail" {
            "fruit.label"
        } else {
            "render(count)"
        };
        let invalid = parse_locale_in(&source.replace(target, replacement), SourceId(2)).unwrap();
        let diagnostics = analyze(&invalid);
        let error = diagnostics
            .iter()
            .find(|item| item.message.contains(expected))
            .unwrap_or_else(|| panic!("{diagnostics:?}"));
        assert_eq!(error.source_span.unwrap().source, SourceId(2));
        if replacement == "render(fruit)" {
            assert!(error
                .related
                .iter()
                .any(|item| item.span.source == SourceId(4)));
        }
    }
    let blocked = parse_locale_in(&format!("let render = BLOCKED\n{source}"), SourceId(2)).unwrap();
    let diagnostics = analyze(&blocked);
    assert!(
        diagnostics
            .iter()
            .any(|item| item.message.contains("type `String` has no unnamed form")),
        "{diagnostics:?}"
    );

    let typed = parse_locale_in(
        "form Say(Tone) { formal => Yes\ncasual => No }\nsummary = {Say(tone)}\n",
        SourceId(2),
    )
    .unwrap();
    let typed_schema = parse_schema("summary(tone: String)\n").unwrap();
    let diagnostics = super::analyze_locale_project_with_fallbacks(
        &[typed_schema],
        &typed,
        &[&base],
        LocaleCoverageOptions::default(),
    );
    assert!(
        !diagnostics
            .iter()
            .any(|item| item.message.contains("unknown enum or category")),
        "{diagnostics:?}"
    );
    assert!(
        diagnostics
            .iter()
            .any(|item| item.message.contains("expects `Tone`, got `String`")),
        "{diagnostics:?}"
    );
}

#[test]
fn alias_typed_form_properties_keep_their_resolved_argument_type() {
    let schema = parse_schema("enum Fruit { apple }\nenum Gender { male }\ntype Tone = Gender\ntype Voice = Tone\nroot(fruit: Fruit, value: String)\n").unwrap();
    let declarations = r#"impl Fruit { apple { Tone = male
Voice = male } }
form Pronoun(Gender) { male => He }
fn Forward(tone: Tone) { _ => {Pronoun(tone)} }
"#;
    let source = format!("{declarations}root = {{Pronoun(fruit.Tone)}} / {{Pronoun(fruit.Voice)}} / {{Forward(fruit.Voice)}} / {{fn(copy: fruit.Voice) {{ _ => {{Pronoun(copy)}} }} }}\n");
    let diagnostics = analyze_project_expressions(&schema, &parse_locale(&source).unwrap());
    assert!(diagnostics.is_empty(), "{diagnostics:#?}");
    for value in ["Pronoun(value)", "Forward(value)"] {
        let invalid = parse_locale(&format!("{declarations}root = {{{value}}}\n")).unwrap();
        let diagnostics = analyze_project_expressions(&schema, &invalid);
        assert_eq!(diagnostics.len(), 1, "{diagnostics:?}");
        assert!(
            diagnostics[0]
                .message
                .contains("expects `Gender`, got `String`"),
            "{diagnostics:?}"
        );
    }
}

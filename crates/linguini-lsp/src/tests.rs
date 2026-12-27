use super::{
    completion_candidates_with_workspace, completion_items, definition_at_with_workspace,
    diagnostics, diagnostics_with_workspace, document_symbols, format_document, hover_at,
    hover_at_with_workspace, prepare_rename_at, references_at, references_at_with_workspace,
    rename_workspace_edits, semantic_tokens, CompletionKind, LinguiniDocument,
};
use linguini_syntax::SourceId;

mod fallback_navigation;
mod form_fields;
mod formatting;
mod placeholder;

#[test]
fn diagnostics_report_schema_parse_errors() {
    let document = LinguiniDocument::new(
        "file:///shop.lgs",
        "linguini-schema",
        "delivery(count: Number\n",
    );

    let diagnostics = diagnostics(&document);

    assert!(
        diagnostics.iter().any(
            |diagnostic| diagnostic.message.contains("schema syntax error")
                && diagnostic.code == "linguini.syntax"
                && diagnostic.category == linguini_analyzer::DiagnosticCategory::Syntax
        ),
        "{diagnostics:#?}"
    );
}

#[test]
fn hover_uses_doc_comments_for_schema_symbols() {
    let document = LinguiniDocument::new(
        "file:///shop.lgs",
        "linguini-schema",
        "/// Delivery label\ndelivery(count: Number)\n",
    );
    let offset = document.text.find("delivery").expect("delivery offset");

    let hover = hover_at(&document, offset).expect("hover");

    assert!(hover.contains("message `delivery`"));
    assert!(hover.contains("Delivery label"));
    assert!(hover.contains("Sample"));
    assert!(hover.contains("delivery(count: 0)"));
}

#[test]
fn schema_hover_resolves_forward_aliases_and_handles_unfinished_types() {
    let document = LinguiniDocument::new(
        "file:///shop.lgs",
        "linguini-schema",
        "delivery(fruit: Fruit, other: Basket, enabled: Flag, unknown: Missing, cycle: Loop, date: Date, title: String, cost: Decimal)\n\
         type Basket = Produce\ntype Flag = Boolean\ntype Produce = Fruit\n\
         type Loop = Next\ntype Next = Loop\nenum Fruit { pear, apple }\n",
    );
    let offset = document.text.find("delivery").expect("delivery offset");

    let hover = hover_at(&document, offset).expect("hover");

    assert!(
        hover.contains(
            "delivery(fruit: pear, other: pear, enabled: false, unknown: sample, cycle: sample, date: \"2026-05-13\", title: \"sample\", cost: 0)"
        ),
        "{hover}"
    );
}

#[test]
fn locale_hover_inherits_schema_docs_from_workspace() {
    let schema = LinguiniDocument::new(
        "file:///shop.lgs",
        "linguini-schema",
        "/// Delivery label\ndelivery(count: Number)\n",
    );
    let locale =
        LinguiniDocument::new("file:///ru.lgl", "linguini-locale", "delivery = Доставка\n");
    let offset = locale.text.find("delivery").expect("delivery offset");

    let hover = hover_at_with_workspace(&locale, offset, [schema]).expect("hover");

    assert!(hover.contains("Delivery label"));
    assert!(hover.contains("delivery(count: Number)"));
    assert!(hover.contains("delivery -> Доставка"));
}

#[test]
fn documentation_hover_and_navigation_preserve_schema_source_identity_golden() {
    let schema = LinguiniDocument::new(
        "file:///schema/shop.lgs",
        "linguini-schema",
        "/// Canonical docs\n///\n/// Second paragraph\ndelivery(count: Number)\n",
    )
    .with_source_identity("shop", None)
    .with_source_id(SourceId(41));
    let unrelated = LinguiniDocument::new(
        "file:///schema/account.lgs",
        "linguini-schema",
        "/// Wrong docs\ndelivery(count: String)\n",
    )
    .with_source_identity("account", None)
    .with_source_id(SourceId(43));
    let locale = LinguiniDocument::new(
        "file:///locale/shop/ru.lgl",
        "linguini-locale",
        "delivery = Доставка\n",
    )
    .with_source_identity("shop", Some("ru".to_owned()))
    .with_source_id(SourceId(42));
    let offset = locale.text.find("delivery").expect("offset");

    let hover = hover_at_with_workspace(&locale, offset, [unrelated.clone(), schema.clone()])
        .expect("hover");
    let (uri, span) = definition_at_with_workspace(&locale, offset, [unrelated, schema.clone()])
        .expect("definition");
    let snapshot = format!(
        "{hover}\n\n--- navigation ---\nuri: {uri}\nsource: {}\nspan: {}..{}\ntext: {}\n",
        span.source.0,
        span.start,
        span.end,
        &schema.text[span.start..span.end]
    );

    assert_eq!(
        snapshot,
        include_str!("../../../tests/fixtures/golden/snapshots/lsp-documentation-identity.txt")
    );
}

#[test]
fn locale_hover_shows_schema_signature_without_runtime_emulation() {
    let schema = LinguiniDocument::new(
        "file:///shop.lgs",
        "linguini-schema",
        "enum Fruit { apple, pear }\nenum Size { small, big }\ndelivery(fruit: Fruit, size: Size, count: Number)\n",
    );
    let locale = LinguiniDocument::new(
        "file:///en.lgl",
        "linguini-locale",
        "impl Fruit {\n  apple { form nom(Plural) { one => apple\n_ => apples } }\n}\nform SizeWord(Size, Plural) {\n  small { _ => small }\n  big { _ => big }\n}\ndelivery = Delivered {count} {SizeWord(size, count)} {fruit.nom(count)}.\n",
    );
    let offset = locale.text.find("delivery").expect("delivery offset");

    let hover = hover_at_with_workspace(&locale, offset, [schema]).expect("hover");

    assert!(hover.contains("delivery(fruit: Fruit, size: Size, count: Number)"));
    assert!(
        hover.contains("delivery -> Delivered {count} {SizeWord(size, count)} {fruit.nom(count)}.")
    );
}

#[test]
fn hover_previews_locale_message_output_shape() {
    let document = LinguiniDocument::new(
        "file:///ru.lgl",
        "linguini-locale",
        "delivery = {count} items\n",
    );
    let offset = document.text.find("delivery").expect("delivery offset");

    let hover = hover_at(&document, offset).expect("hover");

    assert!(hover.contains("delivery -> {count} items"));
}

#[test]
fn locale_hover_preserves_authored_formatter_and_call_syntax() {
    let value = r#"Prix € {Echo(amount @currency(code = EUR))} / {Now()} / {fn(n: amount @number) { _ => {n} }}"#;
    let document = LinguiniDocument::new(
        "file:///fr.lgl",
        "linguini-locale",
        format!("price = {value}\n"),
    );
    let hover = hover_at(&document, 0).expect("message hover");
    assert!(hover.contains(&format!("price -> {value}")), "{hover}");
}

#[test]
fn hover_on_plural_branch_lists_locale_samples() {
    let document = LinguiniDocument::new(
        "file:///ru.lgl",
        "linguini-locale",
        "form Count(Plural) {\n  one => item\n  few => items\n  _ => items\n}\n",
    );
    let offset = document.text.find("one").expect("one offset");

    let hover = hover_at(&document, offset).expect("hover");

    assert!(hover.contains("plural branch `one`"));
    assert!(hover.contains("Locale `ru` category `one`"));
    assert!(hover.contains("Sample numbers: 1, 21"));
}

#[test]
fn hover_on_inline_plural_branch_lists_locale_samples() {
    let document = LinguiniDocument::new(
        "file:///ru.lgl",
        "linguini-locale",
        "summary = {fn(Plural(count)) {\n  one => item\n  other => items\n}}\n",
    );
    let offset = document.text.find("one").expect("one offset");

    let hover = hover_at(&document, offset).expect("hover");

    assert!(hover.contains("plural branch `one` in `inline fn`"));
    assert!(hover.contains("Locale `ru` category `one`"));
    assert!(hover.contains("Sample numbers: 1, 21"));
}

#[test]
fn plural_hover_samples_follow_explicit_keys_and_the_selected_fallback() {
    for (body, key, label, expected) in [
        (
            "one => A\n  _ => B",
            "_",
            "fallback",
            "0, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12",
        ),
        (
            "one => A\n  other => B",
            "other",
            "fallback",
            "0, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12",
        ),
        (
            "one => A\n  other => B\n  _ => C",
            "other",
            "category `other`",
            "no integer samples in 0..=200",
        ),
        (
            "few => A\n  other => B\n  _ => C",
            "_",
            "fallback",
            "0, 1, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14",
        ),
    ] {
        for source in [
            format!("fn Count(Plural) {{\n  {body}\n}}\n"),
            format!("items = {{fn(Plural(n)) {{\n  {body}\n}}}}\n"),
            format!(
                "items = {{fn(Gender(g)) {{\n  _ => {{fn(Plural(n)) {{\n  {body}\n}}}}\n}}}}\n"
            ),
        ] {
            let offset = source.rfind(&format!("{key} =>")).unwrap();
            let document = LinguiniDocument::new("file:///ru.lgl", "linguini-locale", source);
            let hover = hover_at(&document, offset).expect("plural branch hover");
            assert!(hover.contains(&format!("Locale `ru` {label}")), "{hover}");
            assert!(
                hover.contains(&format!("Sample numbers: {expected}")),
                "{hover}"
            );
        }
    }
}

#[test]
fn hover_finds_inline_plural_inside_nested_function_dispatch() {
    let document = LinguiniDocument::new(
        "file:///ru.lgl",
        "linguini-locale",
        "fn summary(Gender, count: Number) {\n  masculine => {fn(Plural(count)) {\n    one => item\n    other => items\n  }}\n  _ => items\n}\n",
    );
    let offset = document
        .text
        .find("one => item")
        .expect("inline branch offset");

    let hover = hover_at(&document, offset).expect("hover");

    assert!(hover.contains("plural branch `one` in `inline fn`"));
    assert!(hover.contains("Locale `ru` category `one`"));
}

#[test]
fn diagnostics_include_branch_coverage() {
    let locale = LinguiniDocument::new(
        "file:///ru.lgl",
        "linguini-locale",
        "enum Gender { male, female, neuter, other }\nform SizeAdj(Plural, Gender) {\n  one {\n    male => большой\n    female => большая\n  }\n  _ => большие\n}\ndelivery = Delivered\n",
    );

    let locale_diagnostics = diagnostics(&locale);

    assert!(locale_diagnostics.iter().any(|diagnostic| diagnostic
        .message
        .contains("enum `Gender` is missing branch `neuter`")));
}

#[test]
fn completion_includes_keywords_and_document_symbols() {
    let document = LinguiniDocument::new(
        "file:///shop.lgl",
        "linguini-locale",
        "let cart_label = Cart\nenum Fruit { apple, pear }\ndelivery = {Fruit}\n",
    );

    let items = completion_items(&document, document.text.len());

    assert!(items.contains(&"impl".to_owned()));
    assert!(items.contains(&"let".to_owned()));
    assert!(items.contains(&"cart_label".to_owned()));
    assert!(items.contains(&"Fruit".to_owned()));
}

#[test]
fn completion_filters_schema_type_positions_and_preserves_kinds() {
    let source = "enum Mood { happy, sad }\ntype Label = String\nwelcome(value: String)\n";
    let document = LinguiniDocument::new("file:///app.lgs", "linguini-schema", source);
    let offset = source.rfind("String").expect("parameter type");

    let items = completion_candidates_with_workspace(&document, offset, []);

    assert!(items
        .iter()
        .any(|item| item.label == "Mood" && item.kind == CompletionKind::Enum));
    assert!(items
        .iter()
        .any(|item| item.label == "Label" && item.kind == CompletionKind::Type));
    assert!(items
        .iter()
        .any(|item| item.label == "Decimal" && item.kind == CompletionKind::Type));
    assert!(!items.iter().any(|item| item.label == "enum"));
    assert!(!items.iter().any(|item| item.label == "happy"));
}

#[test]
fn completion_uses_matching_schema_parameters_inside_placeholders() {
    let schema = LinguiniDocument::new(
        "file:///schema/shop.lgs",
        "linguini-schema",
        "welcome(name: String)\n",
    )
    .with_source_identity("shop", None);
    let source = "welcome = Hello, {name}!\n";
    let locale = LinguiniDocument::new("file:///locale/shop/en.lgl", "linguini-locale", source)
        .with_source_identity("shop", Some("en".to_owned()));
    let offset = source.find("name").expect("placeholder") + 2;

    let items = completion_candidates_with_workspace(&locale, offset, [schema]);

    assert!(items.iter().any(|item| {
        item.label == "name"
            && item.kind == CompletionKind::Variable
            && item.detail.as_deref() == Some("parameter: String")
    }));
    assert!(!items.iter().any(|item| item.label == "impl"));
}

#[test]
fn completion_uses_enclosing_dispatch_parameter_variants() {
    let source = "enum Gender { male, female }\nfn Select(Plural, Gender) {\n  one {\n    male => selected\n    _ => selected\n  }\n  _ => selected\n}\n";
    let document = LinguiniDocument::new("file:///shop.lgl", "linguini-locale", source);
    let offset = source.find("male =>").expect("branch key");

    let items = completion_candidates_with_workspace(&document, offset, []);

    for expected in ["one", "few", "male", "female", "_"] {
        assert!(
            items.iter().any(|item| item.label == expected),
            "{expected}"
        );
    }
    assert!(items
        .iter()
        .filter(|item| item.label != "_")
        .all(|item| item.kind == CompletionKind::EnumMember));
    assert!(!items.iter().any(|item| item.label == "let"));
}

#[test]
fn completion_clamps_offsets_to_unicode_boundaries() {
    let document = LinguiniDocument::new(
        "file:///shop.lgl",
        "linguini-locale",
        "welcome = Привет, {name}!\n",
    );
    let interior_utf8_offset = document.text.find('П').expect("Cyrillic text") + 1;

    let items = completion_items(&document, interior_utf8_offset);

    assert!(!items.is_empty());
}

#[test]
fn semantic_tokens_include_keywords_comments_and_text() {
    let document = LinguiniDocument::new(
        "file:///shop.lgl",
        "linguini-locale",
        "// comment\nlet cart_label = Cart\nenum Fruit { apple }\ndelivery = Delivered\n",
    );

    let tokens = semantic_tokens(&document);

    assert!(tokens.iter().any(|token| token.token_type == 0));
    assert!(tokens.iter().any(|token| token.token_type == 5));
    assert!(tokens.iter().any(|token| token.token_type == 4));
}

#[test]
fn semantic_tokens_use_utf16_columns_for_non_ascii_text() {
    let document = LinguiniDocument::new("file:///shop.lgl", "linguini-locale", "hello = Привет\n");

    let tokens = semantic_tokens(&document);
    let text_token = tokens
        .iter()
        .find(|token| token.token_type == 4)
        .expect("raw text token");

    assert_eq!(text_token.start, 7);
    assert_eq!(text_token.length, 7);
}

#[test]
fn semantic_tokens_mark_form_names_as_functions() {
    let document = LinguiniDocument::new(
        "file:///shop.lgl",
        "linguini-locale",
        "impl Fruit { apple { form nom(Plural) { one => яблоко } } }\n",
    );
    let (line, start) = document.position(document.text.find("nom").expect("nom offset"));

    let tokens = semantic_tokens(&document);

    assert!(tokens
        .iter()
        .any(|token| token.token_type == 7 && token.line == line && token.start == start));
}

#[test]
fn semantic_tokens_mark_inline_plural_intrinsic_as_the_builtin_selector_type() {
    let document = LinguiniDocument::new(
        "file:///shop.lgl",
        "linguini-locale",
        "summary = {fn(Plural(count)) {\n  one => item\n  other => items\n}}\n",
    );
    let (line, start) = document.position(document.text.find("Plural").expect("Plural offset"));

    let tokens = semantic_tokens(&document);

    assert!(tokens
        .iter()
        .any(|token| token.token_type == 2 && token.line == line && token.start == start));
}

#[test]
fn references_find_matching_identifiers() {
    let document = LinguiniDocument::new(
        "file:///shop.lgl",
        "linguini-locale",
        "enum Fruit { apple }\nimpl Fruit { apple { label = Fruit } }\n",
    );
    let offset = document.text.find("Fruit").expect("Fruit offset");

    let references = references_at(&document, offset);

    assert_eq!(references.len(), 2);
}

#[test]
fn prepare_rename_uses_identifier_under_cursor() {
    let document = LinguiniDocument::new(
        "file:///shop.lgs",
        "linguini-schema",
        "delivery(count: Number)\ncheckout(count: Number)\n",
    );
    let offset = document.text.find("checkout").expect("checkout offset");

    let span = prepare_rename_at(&document, offset).expect("rename span");

    assert_eq!(&document.text[span.start..span.end], "checkout");
}

#[test]
fn rename_workspace_edits_schema_symbol_and_locale_references() {
    let schema = LinguiniDocument::new(
        "file:///shop.lgs",
        "linguini-schema",
        "delivery(count: Number)\n",
    );
    let locale = LinguiniDocument::new(
        "file:///ru.lgl",
        "linguini-locale",
        "delivery = Доставка\nsummary = {delivery}\n",
    );
    let offset = schema.text.find("delivery").expect("delivery offset");

    let edits = rename_workspace_edits(
        [schema.clone(), locale.clone()],
        &schema,
        offset,
        "shipping",
    );

    assert_eq!(edits.len(), 3);
    assert!(edits.iter().any(|edit| edit.uri == schema.uri));
    assert_eq!(
        edits
            .iter()
            .filter(|edit| edit.uri == locale.uri)
            .map(|edit| &locale.text[edit.edit.span.start..edit.edit.span.end])
            .collect::<Vec<_>>(),
        ["delivery", "delivery"]
    );
}

#[test]
fn inline_selector_and_body_resolve_to_the_schema_parameter() {
    let schema = LinguiniDocument::new(
        "file:///shop.lgs",
        "linguini-schema",
        "enum Tone { formal, casual }\ngreeting(tone: Tone)\n",
    );
    let locale = LinguiniDocument::new(
        "file:///en.lgl",
        "linguini-locale",
        "greeting = {fn(tone) {\n  formal => {tone}\n  casual => {tone}\n}}\n",
    );
    let offset = schema.text.find("tone").expect("schema parameter offset");

    let references = references_at_with_workspace(&schema, offset, [locale.clone()]);

    assert_eq!(references.len(), 4);
    assert_eq!(
        references
            .iter()
            .filter(|reference| reference.uri == locale.uri)
            .map(|reference| &locale.text[reference.span.start..reference.span.end])
            .collect::<Vec<_>>(),
        ["tone", "tone", "tone"]
    );
}

#[test]
fn inline_binding_declaration_and_branch_references_are_document_local() {
    let document = LinguiniDocument::new(
        "file:///en.lgl",
        "linguini-locale",
        "greeting = {fn(tone, greet: name) {\n  formal => {greet}\n  casual => {greet}\n}}\n",
    );
    let offset = document.text.find("greet:").expect("binding offset");

    let references = references_at(&document, offset);

    assert_eq!(references.len(), 3);
    assert_eq!(
        references
            .iter()
            .map(|span| &document.text[span.start..span.end])
            .collect::<Vec<_>>(),
        ["greet", "greet", "greet"]
    );
}

#[test]
fn definition_from_locale_variable_reference_jumps_to_let_declaration() {
    let document = LinguiniDocument::new(
        "file:///shop.lgl",
        "linguini-locale",
        "let cart_label = Cart\nsummary = {cart_label}: {count}\n",
    );
    let offset = document.text.rfind("cart_label").expect("reference offset");

    let (uri, span) = definition_at_with_workspace(&document, offset, []).expect("definition");

    assert_eq!(uri, document.uri);
    assert_eq!(&document.text[span.start..span.end], "cart_label");
    assert_eq!(
        span.start,
        document
            .text
            .find("cart_label")
            .expect("declaration offset")
    );
}

#[test]
fn rename_updates_locale_variable_declaration_and_references() {
    let document = LinguiniDocument::new(
        "file:///shop.lgl",
        "linguini-locale",
        "let cart_label = Cart\nsummary = {cart_label}: {count}\n",
    );
    let offset = document
        .text
        .find("cart_label")
        .expect("declaration offset");

    let edits = rename_workspace_edits([document.clone()], &document, offset, "cart_title");

    assert_eq!(edits.len(), 2);
    assert!(edits.iter().all(|edit| edit.uri == document.uri));
    assert_eq!(
        edits
            .iter()
            .map(|edit| &document.text[edit.edit.span.start..edit.edit.span.end])
            .collect::<Vec<_>>(),
        ["cart_label", "cart_label"]
    );
}

#[test]
fn definition_from_locale_message_jumps_to_schema_message() {
    let schema = LinguiniDocument::new(
        "file:///shop.lgs",
        "linguini-schema",
        "delivery(count: Number)\n",
    );
    let locale =
        LinguiniDocument::new("file:///ru.lgl", "linguini-locale", "delivery = Доставка\n");
    let offset = locale.text.find("delivery").expect("delivery offset");

    let (uri, span) =
        definition_at_with_workspace(&locale, offset, [schema.clone()]).expect("definition");

    assert_eq!(uri, schema.uri);
    assert_eq!(&schema.text[span.start..span.end], "delivery");
}

#[test]
fn document_symbols_expose_top_level_items() {
    let document = LinguiniDocument::new(
        "file:///shop.lgl",
        "linguini-locale",
        "let cart_label = Cart\nenum Fruit { apple, pear }\ndelivery = Delivered\n",
    );

    let symbols = document_symbols(&document);

    assert_eq!(
        symbols
            .iter()
            .map(|symbol| symbol.name.as_str())
            .collect::<Vec<_>>(),
        ["cart_label", "Fruit", "delivery"]
    );
}

#[test]
fn formatting_returns_whole_document_edit() {
    let document = LinguiniDocument::new(
        "file:///shop.lgs",
        "linguini-schema",
        "delivery(count:Number)\n",
    );

    let edit = format_document(&document).expect("format document");

    assert_eq!(edit.new_text, "delivery(count: Number)\n");
    assert_eq!(edit.span.end, document.text.len());
}

#[test]
fn selector_free_payload_functions_have_consistent_workspace_diagnostics() {
    let schema = LinguiniDocument::new(
        "file:///schema/main.lgs",
        "linguini-schema",
        "echo(value: String)\ndate(value: Date)\n",
    )
    .with_source_identity("main", None)
    .with_source_id(SourceId(1));
    let source = "fn Echo(text: String) { _ => {text} }\nfn Receipt(value: Date) { _ => {value @date} }\necho = {Echo(value)}\ndate = {Receipt(value)}\n";
    let locale = LinguiniDocument::new("file:///locales/main/en.lgl", "linguini-locale", source)
        .with_source_identity("main", Some("en".to_owned()))
        .with_source_id(SourceId(2));
    let result = diagnostics_with_workspace(&locale, [schema.clone()]);
    assert!(result.is_empty(), "{result:?}");
    let invalid = LinguiniDocument::new(
        locale.uri.clone(),
        "linguini-locale",
        source.replace("_ => {text}", "other => {text}"),
    )
    .with_source_identity("main", Some("en".to_owned()))
    .with_source_id(SourceId(2));
    let result = diagnostics_with_workspace(&invalid, [schema]);
    assert!(
        result
            .iter()
            .any(|diagnostic| diagnostic.message.contains("expects 0 value(s)")),
        "{result:?}"
    );
}

#[test]
fn locale_diagnostics_use_only_matching_schema_namespace() {
    let shop_schema = LinguiniDocument::new(
        "file:///schema/shop.lgs",
        "linguini-schema",
        "delivery(count: Number)\n",
    )
    .with_source_identity("shop", None);
    let account_schema = LinguiniDocument::new(
        "file:///schema/account.lgs",
        "linguini-schema",
        "sign_in(email: String)\n",
    )
    .with_source_identity("account", None);
    let locale = LinguiniDocument::new(
        "file:///locales/shop/en.lgl",
        "linguini-locale",
        "delivery = Delivered\n",
    )
    .with_source_identity("shop", Some("en".to_owned()));

    let diagnostics = diagnostics_with_workspace(&locale, [shop_schema, account_schema]);

    assert!(diagnostics
        .iter()
        .all(|diagnostic| !diagnostic.message.contains("sign_in")));
}

#[test]
fn locale_diagnostics_combine_matching_schema_documents_once() {
    let types = LinguiniDocument::new(
        "file:///schema/shop-types.lgs",
        "linguini-schema",
        "enum Gender { masculine, feminine }\n",
    )
    .with_source_identity("shop", None);
    let messages = LinguiniDocument::new(
        "file:///schema/shop-messages.lgs",
        "linguini-schema",
        "type Voice = Gender\ngreeting(voice: Voice)\nfarewell\n",
    )
    .with_source_identity("shop", None);
    let locale = LinguiniDocument::new(
        "file:///locales/shop/en.lgl",
        "linguini-locale",
        "greeting = {fn(voice) {\n  masculine => Dear\n  feminine => Kind\n}}\n",
    )
    .with_source_identity("shop", Some("en".to_owned()));

    let diagnostics = diagnostics_with_workspace(&locale, [types, messages]);

    assert_eq!(
        diagnostics
            .iter()
            .filter(|diagnostic| diagnostic.message.contains("missing 1 schema message"))
            .count(),
        1,
        "{diagnostics:#?}"
    );
    assert!(diagnostics
        .iter()
        .any(|diagnostic| diagnostic.message.contains("`farewell`")));
    assert!(diagnostics.iter().all(|diagnostic| {
        !diagnostic.message.contains("unknown public message")
            && !diagnostic.message.contains("unknown variable `voice`")
    }));
}

#[test]
fn schema_semantic_diagnostics_are_reported() {
    let schema = LinguiniDocument::new(
        "file:///schema/shop.lgs",
        "linguini-schema",
        "enum Fruit { apple, apple }\ndelivery(count: Missing)\n",
    );

    let diagnostics = diagnostics(&schema);

    assert!(diagnostics.iter().any(|diagnostic| {
        diagnostic.message.contains("duplicate") && diagnostic.message.contains("variant")
    }));
    assert!(diagnostics
        .iter()
        .any(|diagnostic| diagnostic.message.contains("unknown schema type")));
}

#[test]
fn recoverable_syntax_errors_do_not_suppress_independent_semantic_diagnostics() {
    let schema = LinguiniDocument::new(
        "file:///schema/shop.lgs",
        "linguini-schema",
        "enum Fruit { apple, apple }\n#\ndelivery(count: Missing)\n",
    );

    let diagnostics = diagnostics(&schema);

    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.message.contains("schema syntax error")),
        "{diagnostics:#?}"
    );
    assert!(diagnostics.iter().any(|diagnostic| {
        diagnostic.message.contains("duplicate") && diagnostic.message.contains("variant")
    }));
    assert!(diagnostics
        .iter()
        .any(|diagnostic| diagnostic.message.contains("unknown schema type")));
}

#[test]
fn token_end_is_not_inside_rename_target() {
    let document = LinguiniDocument::new("file:///shop.lgs", "linguini-schema", "delivery\n");
    let end = document.text.find("delivery").expect("offset") + "delivery".len();

    assert!(prepare_rename_at(&document, end).is_none());
}

#[test]
fn rename_does_not_touch_unrelated_same_text() {
    let schema = LinguiniDocument::new("file:///shop.lgs", "linguini-schema", "delivery\n");
    let locale = LinguiniDocument::new(
        "file:///en.lgl",
        "linguini-locale",
        "let delivery = Local\nsummary = {delivery}\n",
    );
    let offset = schema.text.find("delivery").expect("offset");

    let edits = rename_workspace_edits([schema.clone(), locale], &schema, offset, "shipping");

    assert_eq!(edits.len(), 1);
    assert_eq!(edits[0].uri, schema.uri);
}

#[test]
fn rename_rejects_reserved_names_and_collisions() {
    let document = LinguiniDocument::new(
        "file:///shop.lgs",
        "linguini-schema",
        "delivery\nshipping\n",
    );
    let offset = document.text.find("delivery").expect("offset");

    assert!(rename_workspace_edits([document.clone()], &document, offset, "enum").is_empty());
    assert!(rename_workspace_edits([document.clone()], &document, offset, "shipping").is_empty());
}

#[test]
fn semantic_resolution_handles_zero_argument_calls_and_grouped_paths() {
    let document = LinguiniDocument::new(
        "file:///shop.lgl",
        "linguini-locale",
        "fn label() { _ => Label }\nshop { title = Title }\nsummary = {label()} {shop.title}\n",
    );

    let call = document.text.rfind("label").expect("call offset");
    let (call_uri, call_span) =
        definition_at_with_workspace(&document, call, []).expect("function definition");
    assert_eq!(call_uri, document.uri);
    assert_eq!(&document.text[call_span.start..call_span.end], "label");
    assert_eq!(
        call_span.start,
        document.text.find("label").expect("declaration")
    );

    let grouped = document.text.rfind("title").expect("grouped reference");
    let (group_uri, group_span) =
        definition_at_with_workspace(&document, grouped, []).expect("grouped definition");
    assert_eq!(group_uri, document.uri);
    assert_eq!(&document.text[group_span.start..group_span.end], "title");
}

#[test]
fn schema_parameter_references_bind_across_locale_documents() {
    let schema = LinguiniDocument::new(
        "file:///shop.lgs",
        "linguini-schema",
        "greeting(name: String)\n",
    );
    let locale = LinguiniDocument::new(
        "file:///en.lgl",
        "linguini-locale",
        "greeting = Hello, {name}!\n",
    );
    let reference = locale.text.rfind("name").expect("parameter reference");

    let (uri, span) =
        definition_at_with_workspace(&locale, reference, [schema.clone()]).expect("definition");
    assert_eq!(uri, schema.uri);
    assert_eq!(&schema.text[span.start..span.end], "name");

    let declaration = schema.text.find("name").expect("parameter declaration");
    let edits = rename_workspace_edits(
        [schema.clone(), locale.clone()],
        &schema,
        declaration,
        "customer",
    );
    assert_eq!(edits.len(), 2);
    assert!(edits.iter().any(|edit| edit.uri == schema.uri));
    assert!(edits.iter().any(|edit| edit.uri == locale.uri));
}

#[test]
fn rename_rejects_cross_kind_declaration_collisions() {
    let document = LinguiniDocument::new(
        "file:///shop.lgl",
        "linguini-locale",
        "let shipping = Shipping\ndelivery = Delivered\n",
    );
    let offset = document.text.find("delivery").expect("message declaration");

    assert!(rename_workspace_edits([document.clone()], &document, offset, "shipping").is_empty());
}

#[test]
fn workspace_references_include_declaration_metadata() {
    let schema = LinguiniDocument::new("file:///shop.lgs", "linguini-schema", "delivery\n");
    let locale = LinguiniDocument::new(
        "file:///en.lgl",
        "linguini-locale",
        "delivery = Delivered\nsummary = {delivery}\n",
    );
    let offset = schema.text.find("delivery").expect("offset");

    let references = references_at_with_workspace(&schema, offset, [schema.clone(), locale]);

    assert_eq!(references.len(), 3);
    assert_eq!(
        references
            .iter()
            .filter(|reference| reference.declaration)
            .count(),
        2
    );
}

#[test]
fn definition_does_not_fall_back_to_undefined_reference() {
    let locale = LinguiniDocument::new(
        "file:///en.lgl",
        "linguini-locale",
        "summary = {ghost}\nother = {ghost}\n",
    );
    let offset = locale.text.find("ghost").expect("offset");

    assert!(definition_at_with_workspace(&locale, offset, []).is_none());
}

#[test]
fn ambiguous_unqualified_schema_definition_is_rejected() {
    let first = LinguiniDocument::new("file:///one.lgs", "linguini-schema", "delivery\n");
    let second = LinguiniDocument::new("file:///two.lgs", "linguini-schema", "delivery\n");
    let locale = LinguiniDocument::new(
        "file:///en.lgl",
        "linguini-locale",
        "delivery = Delivered\n",
    );
    let offset = locale.text.find("delivery").expect("offset");

    assert!(definition_at_with_workspace(&locale, offset, [first, second]).is_none());
}

#[test]
fn semantic_tokens_split_multiline_raw_text() {
    let locale = LinguiniDocument::new(
        "file:///en.lgl",
        "linguini-locale",
        "message = \"\"\"\nfirst\nsecond\n\"\"\"\n",
    );

    let text_tokens = semantic_tokens(&locale)
        .into_iter()
        .filter(|token| token.token_type == 4)
        .collect::<Vec<_>>();

    assert!(text_tokens.iter().any(|token| token.line == 1));
    assert!(text_tokens.iter().any(|token| token.line == 2));
}

#[test]
fn unsupported_language_id_is_rejected() {
    assert!(LinguiniDocument::try_new("file:///notes.txt", "plaintext", "notes").is_none());
}

#[test]
fn oversized_documents_are_rejected_before_indexing_lines() {
    let source = "x".repeat(4 * 1024 * 1024 + 1);

    assert!(LinguiniDocument::try_new("file:///huge.lgl", "linguini-locale", source).is_none());
}

#[test]
fn configured_locale_drives_plural_hover_for_custom_layout() {
    let document = LinguiniDocument::new(
        "file:///translations/current.lgl",
        "linguini-locale",
        "form Count(Plural) {\n  one => item\n  _ => items\n}\n",
    )
    .with_source_identity("main", Some("ru".to_owned()));
    let offset = document.text.find("one").expect("offset");

    let hover = hover_at(&document, offset).expect("hover");

    assert!(hover.contains("Locale `ru` category `one`"));
}

#[test]
fn parser_highlighting_covers_complete_fixtures_without_a_textmate_grammar() {
    use linguini_syntax::{lex_schema_with_recovery, lex_with_recovery, TokenKind};
    for (language, source, tokens) in [
        (
            "lgs",
            include_str!("../../../tests/fixtures/golden/syntax/all.lgs"),
            lex_schema_with_recovery(include_str!(
                "../../../tests/fixtures/golden/syntax/all.lgs"
            ))
            .tokens,
        ),
        (
            "lgl",
            include_str!("../../../tests/fixtures/golden/syntax/all.lgl"),
            lex_with_recovery(include_str!(
                "../../../tests/fixtures/golden/syntax/all.lgl"
            ))
            .tokens,
        ),
    ] {
        let document = LinguiniDocument::new("linguini:fixture", language, source);
        let highlighted = semantic_tokens(&document);
        assert!(highlighted.iter().any(|token| token.token_type == 0));
        assert!(highlighted.iter().any(|token| token.token_type == 9));
        for token in tokens {
            if matches!(
                token.kind,
                TokenKind::Whitespace | TokenKind::Newline | TokenKind::Error(_)
            ) {
                continue;
            }
            let mut start = token.span.start;
            for part in source[token.span.start..token.span.end].split_inclusive('\n') {
                let text = part.trim_end_matches(['\r', '\n']);
                if !text.is_empty() {
                    let (line, column) = document.position(start);
                    assert!(
                        highlighted.iter().any(|highlight| highlight.line == line
                            && highlight.start == column
                            && highlight.length == text.encode_utf16().count() as u32),
                        "{language}: missing native highlight for {text:?}"
                    );
                }
                start += part.len();
            }
        }
        for pair in highlighted.windows(2) {
            assert!(
                pair[0].line < pair[1].line || pair[0].start + pair[0].length <= pair[1].start,
                "native highlight spans must not overlap"
            );
        }
        let standalone = crate::highlight_source(language, source).expect("standalone highlights");
        assert_eq!(standalone["version"], 1);
        let standalone = standalone["tokens"].as_array().expect("token array");
        assert_eq!(standalone.len(), highlighted.len());
        for (standalone, editor) in standalone.iter().zip(&highlighted) {
            assert_eq!(standalone["line"], editor.line);
            assert_eq!(standalone["start"], editor.start);
            assert_eq!(standalone["length"], editor.length);
            assert_eq!(
                standalone["type"],
                super::SemanticLegend::TYPES[editor.token_type as usize]
            );
        }
    }
}

#[test]
fn parser_highlighting_preserves_quoting_blocks_unicode_and_recovery() {
    let source = concat!(
        "plain = He said \"hello\" and measured 6\"\r\n",
        "joined = 🍎 {name}, \"friend\".\r\n",
        "quoted = \"\\\"hello\\\"\\n\\0\"\r\n",
        "block = \"\"\"\r\n  \"hello\" {name}\r\n  \"\"\"\r\n",
        "wire = raw\"\"\"  \"hello\"\r\n  {name}  \"\"\"\r\n",
        "unterminated = \"broken\r\n",
        "after_error = Plain after an invalid literal\r\n",
    );
    let document = LinguiniDocument::new("linguini:recovery", "lgl", source);
    let tokens = semantic_tokens(&document);
    for text in ["He said", "6\"", "🍎", "friend", "\\0", "Plain after"] {
        let (line, start) = document.position(source.find(text).expect("sample exists"));
        assert!(
            tokens.iter().any(|token| token.line == line
                && token.start <= start
                && start < token.start + token.length
                && token.token_type == 4),
            "{text:?} must be string text"
        );
    }
    for (offset, _) in source.match_indices("name") {
        let (line, start) = document.position(offset);
        assert!(
            tokens.iter().any(|token| token.line == line
                && token.start == start
                && token.length == 4
                && token.token_type != 4),
            "interpolation must stay distinct from text"
        );
    }
    // Even partially typed declarations must retain lexical colors without a complete AST.
    for end in source
        .char_indices()
        .map(|(offset, _)| offset)
        .chain([source.len()])
    {
        assert!(crate::highlight_source("lgl", &source[..end]).is_some());
    }
    assert!(crate::highlight_source("markdown", source).is_none());
    assert!(crate::highlight_source("lgl", &"x".repeat(4 * 1024 * 1024 + 1)).is_none());
}

#[test]
fn semantic_tokens_keep_utf16_offsets_across_gaps_and_empty_lines() {
    let pairs = "ж🙂{value}".repeat(120);
    for newline in ["\n", "\r\n", "\r"] {
        let source = format!("// 🍏\n\nname = raw\"\"\"\n\n  {pairs}\n\n🍏\n\"\"\"\n");
        let document =
            LinguiniDocument::new("linguini:columns", "lgl", source.replace('\n', newline));
        let tokens = semantic_tokens(&document);
        let line = tokens
            .iter()
            .filter(|token| token.line == 4)
            .collect::<Vec<_>>();
        assert_eq!(line.len(), 480);
        for (index, group) in line.chunks_exact(4).enumerate() {
            let brace = 2 + index as u32 * 10 + 3;
            assert_eq!(group[0].start + group[0].length, brace);
            assert_eq!((group[1].start, group[1].length), (brace, 1));
            assert_eq!((group[2].start, group[2].length), (brace + 1, 5));
            assert_eq!((group[3].start, group[3].length), (brace + 6, 1));
        }
        assert!(tokens
            .iter()
            .any(|token| (token.line, token.start, token.length) == (6, 0, 2)));
    }
}

#[test]
fn nesting_checks_use_the_current_text_and_kind_of_each_document() {
    let source = format!("text = {}", "(".repeat(300));
    let locale = LinguiniDocument::new("linguini:literal", "lgl", &source);
    let mut copy = locale.clone();
    assert!(locale.is_within_safety_limits());
    copy.kind = linguini_format::SourceKind::Schema;
    assert!(!copy.is_within_safety_limits());
    copy.text = "title".to_owned();
    assert!(copy.is_within_safety_limits());
    copy.text = "(".repeat(300);
    assert!(!copy.is_within_safety_limits());
    assert!(locale.is_within_safety_limits());
}

#[test]
fn nesting_limits_ignore_text_but_count_code_during_recovery() {
    let opens = "(".repeat(300);
    for (language, source) in [
        ("lgs", format!("// {opens}\nname\n")),
        (
            "lgs",
            format!("type Price = Decimal @currency(code = \"{opens}\")\n"),
        ),
        ("lgl", format!("name = {opens}\n")),
        ("lgl", format!("name = \"{opens}\"\n")),
        ("lgl", format!("name = raw\"\"\"\n{opens}\n\"\"\"\n")),
        ("lgl", format!("name = {}\n", "{{".repeat(300))),
    ] {
        let document = LinguiniDocument::new("linguini:literal", language, &source);
        assert!(document.is_within_safety_limits(), "{source}");
        assert!(!semantic_tokens(&document).is_empty());
    }

    for (language, source) in [
        ("lgs", format!("type Price = {opens}")),
        ("lgs", "group {".repeat(257)),
        ("lgl", format!("name = {{call{opens}")),
        ("lgs", "(}".repeat(257)),
    ] {
        assert!(
            crate::highlight_source(language, &source).is_none(),
            "{source}"
        );
    }
}

#[test]
fn cursor_offsets_clamp_to_the_current_line_or_end_of_file() {
    let empty = LinguiniDocument::new("linguini:empty", "lgl", "");
    assert_eq!(empty.offset(0, 0), 0);
    assert_eq!(empty.offset(u32::MAX, u32::MAX), 0);
    for newline in ["\n", "\r\n", "\r"] {
        let text = format!("🍎a{newline}{newline}");
        let document = LinguiniDocument::new("linguini:cursor", "lgl", &text);
        assert_eq!(document.offset(0, 1), 0);
        assert_eq!(document.offset(0, 2), "🍎".len());
        assert_eq!(document.offset(0, u32::MAX), "🍎a".len());
        assert_eq!(document.offset(1, 1), "🍎a".len() + newline.len());
        for line in [2, 3, u32::MAX] {
            assert_eq!(document.offset(line, 0), text.len());
            assert_eq!(document.offset(line, u32::MAX), text.len());
        }
        assert_eq!(document.position(text.len()), (2, 0));
    }
}

#[test]
fn highlight_positions_agree_for_lf_crlf_and_cr_line_endings() {
    let source = "plain = 🍎 {name}\nblock = \"\"\"\n  text {name}\n\"\"\"\n";
    let expected = semantic_tokens(&LinguiniDocument::new("linguini:lf", "lgl", source));
    for newline in ["\r\n", "\r"] {
        let document =
            LinguiniDocument::new("linguini:newlines", "lgl", source.replace('\n', newline));
        assert_eq!(semantic_tokens(&document), expected, "{newline:?}");
        let offset = document.text.find("text").expect("text offset");
        let (line, column) = document.position(offset);
        assert_eq!((line, column), (2, 2));
        assert_eq!(document.offset(line, column), offset);
    }
}

#[test]
fn locale_fallback_diagnostics_require_explicit_unambiguous_namespace_context() {
    let schema = LinguiniDocument::new(
        "file:///schema/main.lgs",
        "linguini-schema",
        "summary(count: Number)\n",
    )
    .with_source_identity("main", None)
    .with_source_id(SourceId(1));
    let base = LinguiniDocument::new(
        "file:///locales/main/en.lgl",
        "linguini-locale",
        "let suffix = BASE\nfn render(count: Number) { _ => {count} }\nsummary = BASE\n",
    )
    .with_source_identity("main", Some("en".into()))
    .with_source_id(SourceId(2));
    let locale = LinguiniDocument::new(
        "file:///locales/main/fr.lgl",
        "linguini-locale",
        "summary = {render(count)}|{suffix}\n",
    )
    .with_source_identity("main", Some("fr".into()))
    .with_source_id(SourceId(3));
    let explicit = locale.clone().with_locale_fallbacks(["en".to_owned()]);
    let valid = diagnostics_with_workspace(&explicit, [schema.clone(), base.clone()]);
    assert!(valid.is_empty(), "{valid:?}");
    let mut ambiguous = base.clone().with_source_id(SourceId(4));
    ambiguous.uri = "file:///other/locales/main/en.lgl".into();
    let foreign = base
        .clone()
        .with_source_identity("account", Some("en".into()));
    for (current, workspace) in [
        (locale, vec![schema.clone(), base.clone()]),
        (explicit.clone(), vec![schema.clone(), foreign]),
        (explicit, vec![schema, base, ambiguous]),
    ] {
        let invalid = diagnostics_with_workspace(&current, workspace);
        assert!(
            invalid
                .iter()
                .any(|item| item.message.contains("unknown function `render`")),
            "{invalid:?}"
        );
    }
}

#[test]
fn named_calls_keep_function_identity_inside_same_named_bindings() {
    let text = "fn helper(count: Number) { _ => {count} }\nfn Forward(helper: String, count: Number) { _ => {helper}|{helper(count)} }\nsummary = {fn(helper: value) { _ => {helper}|{helper(count)} }}\n";
    let document = LinguiniDocument::new("file:///main/en.lgl", "linguini-locale", text)
        .with_source_identity("main", Some("en".into()))
        .with_source_id(SourceId(1));
    let schema = LinguiniDocument::new(
        "file:///schema/main.lgs",
        "linguini-schema",
        "summary(value: String, count: Number)\n",
    )
    .with_source_identity("main", None)
    .with_source_id(SourceId(2));
    let diagnostics = diagnostics_with_workspace(&document, [schema]);
    assert!(diagnostics.is_empty(), "{diagnostics:?}");
    let foreign = LinguiniDocument::new("file:///main/fr.lgl", "linguini-locale", text)
        .with_source_identity("main", Some("fr".into()))
        .with_source_id(SourceId(3));
    let function = text.find("helper").unwrap();
    let calls = text
        .match_indices("helper(count)")
        .map(|(offset, _)| offset)
        .collect::<Vec<_>>();
    assert_eq!(calls.len(), 2);
    let expected = std::iter::once(function)
        .chain(calls.iter().copied())
        .collect::<Vec<_>>();
    let tokens = semantic_tokens(&document);
    for call in calls {
        let (uri, span) = definition_at_with_workspace(&document, call, [foreign.clone()])
            .expect("named function definition");
        assert_eq!(uri, document.uri);
        assert_eq!(span.start, function);
        let references = references_at_with_workspace(&document, call, [foreign.clone()]);
        assert!(references.iter().all(|item| item.uri == document.uri));
        assert_eq!(
            references
                .iter()
                .map(|item| item.span.start)
                .collect::<Vec<_>>(),
            expected
        );
        let edits = rename_workspace_edits(
            [document.clone(), foreign.clone()],
            &document,
            call,
            "render",
        );
        assert!(edits.iter().all(|item| item.uri == document.uri));
        assert_eq!(
            edits
                .iter()
                .map(|item| item.edit.span.start)
                .collect::<Vec<_>>(),
            expected
        );
        let (line, start) = document.position(call);
        assert!(tokens
            .iter()
            .any(|token| token.line == line && token.start == start && token.token_type == 7));
    }
    for binding in ["helper: String", "helper: value"] {
        let declaration = text.find(binding).unwrap();
        let reference = declaration + text[declaration..].find("{helper}").unwrap() + 1;
        let (_, span) = definition_at_with_workspace(&document, reference, [])
            .expect("local binding definition");
        assert_eq!(span.start, declaration);
        let edits = rename_workspace_edits([document.clone()], &document, reference, "label");
        assert_eq!(
            edits
                .iter()
                .map(|item| item.edit.span.start)
                .collect::<Vec<_>>(),
            [declaration, reference]
        );
        let (line, start) = document.position(reference);
        assert!(tokens
            .iter()
            .any(|token| token.line == line && token.start == start && token.token_type == 9));
    }
}

use super::{
    argument_keys_binding_name, emit_docs, escape_string, form_attribute_binding_name,
    form_binding_name, portable_path_component_error, property_access, property_key,
    safe_file_stem, safe_identifier, string_literal,
};

#[test]
fn declaration_specifiers_preserve_explicit_files_and_external_packages() {
    for (source, expected) in [
        ("./shared", "./shared.js"),
        ("../locale", "../locale.js"),
        ("./svelte-locale.svelte", "./svelte-locale.svelte.js"),
        ("./shared.js", "./shared.js"),
        ("./custom.mjs", "./custom.mjs"),
        ("@app/types", "@app/types"),
        ("package/types", "package/types"),
    ] {
        assert_eq!(super::declaration_import_path(source), expected);
    }
}

#[test]
fn documentation_renderer_preserves_lines_paragraphs_and_safety() {
    let mut output = String::new();
    emit_docs(
        &[
            "First paragraph".to_owned(),
            String::new(),
            "Second */ paragraph\ncontinued".to_owned(),
        ],
        "  ",
        &mut output,
    );
    assert_eq!(
        output,
        "  /**\n   * First paragraph\n   *\n   * Second * / paragraph\n   * continued\n   */\n"
    );
}

#[test]
fn identifiers_are_valid_ascii_injective_and_avoid_reserved_words() {
    assert_eq!(safe_identifier("message"), "message");
    assert_eq!(safe_identifier("String"), "String");
    assert_eq!(super::private_value_name("String"), "__lgl_name_$String");
    assert_ne!(
        super::private_value_name("String"),
        safe_identifier("__lgl_name_$String")
    );
    assert_eq!(property_key("String"), "String");
    assert_eq!(property_access("String"), ".String");
    assert_eq!(
        safe_identifier("message-name"),
        "__lgl_name_6D6573736167652D6E616D65"
    );
    assert_eq!(safe_identifier("9lives"), "__lgl_name_396C69766573");
    assert_eq!(safe_identifier("class"), "__lgl_name_636C617373");
    assert_eq!(
        safe_identifier("has space!"),
        "__lgl_name_68617320737061636521"
    );
    assert_eq!(safe_identifier("日本語"), "__lgl_name_E697A5E69CACE8AA9E");
    assert_eq!(safe_identifier("\u{0000}"), "__lgl_name_00");
    assert_eq!(safe_identifier(""), "__lgl_name_");
    assert_eq!(
        super::private_value_name("account.delete"),
        "__lgl_name_account$delete"
    );

    assert_ne!(
        safe_identifier("message-name"),
        safe_identifier("message_name")
    );
    assert_ne!(safe_identifier("9lives"), safe_identifier("_9lives"));
    assert_ne!(
        safe_identifier("class"),
        safe_identifier("__lgl_name_636C617373")
    );
    assert_ne!(
        form_binding_name("Fruit"),
        safe_identifier("__lgl_form_Fruit")
    );
}

#[test]
fn readable_internal_names_are_injective_across_namespaces_and_escaped_inputs() {
    assert_eq!(form_binding_name("Fruit"), "__lgl_form_Fruit");
    assert_eq!(form_attribute_binding_name("Gender"), "__lgl_attr_Gender");
    assert_eq!(argument_keys_binding_name("Fruit"), "__lgl_keys_Fruit");
    assert_eq!(
        argument_keys_binding_name("shop.Fruit"),
        "__lgl_keys_shop$Fruit"
    );
    assert_eq!(form_binding_name("shop.Fruit"), "__lgl_form_shop$Fruit");
    assert_eq!(safe_identifier("shop.Money"), "__lgl_name_shop$Money");
    let names = [
        "",
        "Fruit",
        "fruit",
        "class",
        "String",
        "Math",
        "undefined",
        "__lgl_name_$String",
        "__lgl_name_$undefined",
        "shop.Fruit",
        "shop$Fruit",
        "shop..Fruit",
        "a.b.c",
        "a$b.c",
        "a.b$c",
        "a$.b",
        "a.$b",
        "Fruit-name",
        "Fruit_name",
        "__lgl_form_Fruit",
        "__lgl_keys_Fruit",
        "__lgl_attr_Gender",
        "__lgl_attr_shop$Fruit",
        "__lgl_keys_shop$Fruit",
        "__lgl_keys_$E697A5",
        "__lgl_form_shop$Fruit",
        "__lgl_form_$E697A5",
        "__lgl_name_shop$Fruit",
        "__lgl_name_4672756974",
        "日本語",
        "E697A5E69CACE8AA9E",
        "\0",
        "$",
        "a.0",
        "a_0",
        "a.٠",
        "a._0",
    ];
    let mut identifiers = std::collections::BTreeSet::new();
    for source in names {
        for identifier in [
            safe_identifier(source),
            form_binding_name(source),
            argument_keys_binding_name(source),
            form_attribute_binding_name(source),
        ] {
            assert!(
                super::is_safe_identifier(&identifier),
                "invalid binding for {source:?}"
            );
            assert!(
                identifiers.insert(identifier),
                "binding collision for {source:?}"
            );
        }
    }
}

#[test]
fn file_stems_are_portable_injective_and_avoid_windows_devices() {
    assert_eq!(safe_file_stem("checkout"), "checkout");
    assert_eq!(safe_file_stem("en-US"), "en-US");
    assert_eq!(safe_file_stem("../escape"), "__lgl_path_2E2E2F657363617065");
    assert_eq!(safe_file_stem("CON"), "__lgl_path_434F4E");
    assert_eq!(safe_file_stem("日本語"), "__lgl_path_E697A5E69CACE8AA9E");
    assert_eq!(
        safe_file_stem("__lgl_path_434F4E"),
        "__lgl_path_5F5F6C676C5F706174685F343334463445"
    );
    assert_ne!(safe_file_stem("CON"), safe_file_stem("__lgl_path_434F4E"));
}

#[test]
fn path_component_validation_rejects_cross_platform_hazards() {
    for component in [
        "",
        ".",
        "..",
        "../en",
        "en/us",
        r"en\us",
        "name.",
        "name ",
        "a:b",
        "NUL",
        "COM9",
        "日本語",
        "has space",
    ] {
        assert!(
            portable_path_component_error(component).is_some(),
            "{component:?} must be rejected"
        );
    }
    for component in ["en", "en-US", "zh-Hant-TW", "locale_1"] {
        assert_eq!(
            portable_path_component_error(component),
            None,
            "{component}"
        );
    }
    assert_eq!(
        portable_path_component_error(&"a".repeat(241)),
        Some("component exceeds the portable 240-byte limit")
    );
}

#[test]
fn expression_paths_use_safe_bindings_and_property_access() {
    assert_eq!(property_access("label"), ".label");
    assert_eq!(property_access("delete"), "[\"delete\"]");
    assert_eq!(
        super::super::scope::ExpressionScope::default()
            .path(&["class".to_owned(), "delete".to_owned()]),
        "__lgl_name_636C617373[\"delete\"]"
    );
}

#[test]
fn unsafe_property_names_are_quoted_and_escaped() {
    assert_eq!(property_key("message"), "message");
    assert_eq!(property_key("$message_2"), "$message_2");
    assert_eq!(property_key("class"), "\"class\"");
    assert_eq!(property_key("2fa"), "\"2fa\"");
    assert_eq!(property_key("with-dash"), "\"with-dash\"");
    assert_eq!(property_key("日本語"), "\"日本語\"");
    assert_eq!(property_key("line\nbreak"), "\"line\\nbreak\"");
    assert_eq!(property_key("__proto__"), "[\"__proto__\"]");
}

#[test]
fn strings_escape_javascript_line_breaks_and_controls() {
    let value = "\"\\\u{0000}\u{0008}\t\n\u{000B}\u{000C}\r\u{001F}\u{007F}\u{2028}\u{2029}";
    assert_eq!(
        escape_string(value),
        "\\\"\\\\\\u0000\\b\\t\\n\\u000B\\f\\r\\u001F\\u007F\\u2028\\u2029"
    );
    assert_eq!(
        string_literal(value),
        format!("\"{}\"", escape_string(value))
    );
}

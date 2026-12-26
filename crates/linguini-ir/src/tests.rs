use crate::{
    ensure_no_unresolved_references, lower_locale, lower_schema, qualify_module, validate_ir,
    IrExpressionKind, IrFormEntry, IrInlineFunctionInput, IrTextBlockMode, IrTextPart,
};
use linguini_syntax::{parse_locale, parse_schema, LocaleDeclaration, SchemaDeclaration};
use std::fs;
use std::path::Path;

#[test]
fn schema_ir_snapshot_is_stable() {
    let schema = parse_schema(include_str!(
        "../../../tests/fixtures/golden/schema/shop.lgs"
    ))
    .expect("schema");
    let snapshot = format!("{:#?}", lower_schema(&schema));

    assert_snapshot(
        "tests/fixtures/golden/snapshots/ir-schema-shop.txt",
        &snapshot,
    );
}

#[test]
fn locale_ir_snapshot_is_stable() {
    let locale =
        parse_locale(include_str!("../../../tests/fixtures/golden/locale/ru.lgl")).expect("locale");
    let snapshot = format!("{:#?}", lower_locale(&locale));

    assert_snapshot(
        "tests/fixtures/golden/snapshots/ir-locale-ru.txt",
        &snapshot,
    );
}

#[test]
fn lowering_preserves_docs_for_every_declaration_kind() {
    let schema = lower_schema(
        &parse_schema(
            "/// Enum docs\nenum Choice { one, other }\n\
             /// Alias docs\ntype Amount = Number\n\
             /// Message first paragraph\n///\n/// Message second paragraph\nmessage(value: Amount)\n\
             /// Group docs\ngroup {\n  /// Nested docs\n  nested\n}\n",
        )
        .expect("schema"),
    );
    assert_eq!(schema.enums[0].docs, ["Enum docs"]);
    assert_eq!(schema.type_aliases[0].docs, ["Alias docs"]);
    assert_eq!(
        schema.messages[0].docs,
        ["Message first paragraph", "", "Message second paragraph"]
    );
    assert_eq!(schema.messages[1].docs, ["Nested docs"]);
    assert_eq!(schema.groups[0].docs, ["Group docs"]);

    let locale = lower_locale(
        &parse_locale(
            "/// Enum implementation docs\nenum Choice { one, other }\n\
             /// Variable docs\nlet label = Label\n\
             /// Implementation docs\nimpl Choice { one { label = One } other { label = Other } }\n\
             /// Form docs\nform Select(Choice) { one => One other => Other }\n\
             /// Function docs\nfn Pick(Choice) { one => One other => Other }\n\
             /// Message implementation docs\nmessage = Message\n\
             /// Locale group docs\ngroup {\n  /// Nested implementation docs\n  nested = Nested\n}\n",
        )
        .expect("locale"),
    );
    assert_eq!(locale.enums[0].docs, ["Enum implementation docs"]);
    assert_eq!(locale.variables[0].docs, ["Variable docs"]);
    assert_eq!(locale.forms[0].docs, ["Implementation docs"]);
    assert_eq!(locale.functions[0].docs, ["Form docs"]);
    assert_eq!(locale.functions[1].docs, ["Function docs"]);
    assert_eq!(locale.messages[0].docs, ["Message implementation docs"]);
    assert_eq!(locale.messages[1].docs, ["Nested implementation docs"]);
    assert_eq!(locale.groups[0].docs, ["Locale group docs"]);
}

#[test]
fn ir_reference_validation_accepts_golden_delivery_fixture() {
    let schema = parse_schema(include_str!(
        "../../../tests/fixtures/golden/schema/shop.lgs"
    ))
    .expect("schema");
    let locale =
        parse_locale(include_str!("../../../tests/fixtures/golden/locale/ru.lgl")).expect("locale");

    ensure_no_unresolved_references(&lower_schema(&schema), &lower_locale(&locale))
        .expect("references resolved");
}

#[test]
fn ir_reference_validation_reports_unknown_message_and_placeholder() {
    let schema = parse_schema("known(name: String)\n").expect("schema");
    let locale = parse_locale("missing = {unknown}\n").expect("locale");
    let errors = ensure_no_unresolved_references(&lower_schema(&schema), &lower_locale(&locale))
        .expect_err("unresolved references");

    assert!(errors
        .iter()
        .any(|error| error.message == "unresolved message `missing`"));
}

#[test]
fn ir_reference_validation_reports_unknown_placeholder_root() {
    let schema = parse_schema("known(name: String)\n").expect("schema");
    let locale = parse_locale("known = {unknown}\n").expect("locale");
    let errors = ensure_no_unresolved_references(&lower_schema(&schema), &lower_locale(&locale))
        .expect_err("unresolved references");

    assert!(errors
        .iter()
        .any(|error| error.message == "unresolved reference `unknown`"));
}

#[test]
fn lowering_preserves_zero_argument_call_kind_and_source_span() {
    let locale =
        parse_locale("fn ready() { _ => Ready }\nmessage = {ready()}\n").expect("locale parses");
    let module = lower_locale(&locale);
    let body = module.messages[0].body.as_ref().expect("message body");
    let crate::IrTextPart::Placeholder(expression) = &body.parts[0] else {
        panic!("placeholder");
    };

    assert_eq!(expression.kind, IrExpressionKind::Call);
    assert!(expression.arguments.is_empty());
    assert!(expression.span.end > expression.span.start);
}

#[test]
fn lowering_and_validation_preserve_inline_function_dispatch() {
    let schema = lower_schema(
        &parse_schema(
            "enum Gender { masculine, feminine, other }\ngreeting(name: String, gender: Gender)\n",
        )
        .expect("schema"),
    );
    let locale = lower_locale(
        &parse_locale(
            "greeting = {fn(gender, label: name) {\n\
               masculine => Dear {label}\n\
               feminine => Kind {label}\n\
               _ => Friend {label}\n\
             }}\n",
        )
        .expect("locale"),
    );
    let body = locale.messages[0].body.as_ref().expect("message body");
    let IrTextPart::Placeholder(expression) = &body.parts[0] else {
        panic!("inline placeholder");
    };

    assert!(expression.arguments.is_empty());
    let IrExpressionKind::InlineFunction { inputs, branches } = &expression.kind else {
        panic!("inline kind");
    };
    let IrInlineFunctionInput::Selector { value, .. } = &inputs[0] else {
        panic!("selector input");
    };
    assert_eq!(value.path, ["gender"]);
    let IrInlineFunctionInput::Binding { name, value, .. } = &inputs[1] else {
        panic!("payload binding");
    };
    assert_eq!(name, "label");
    assert_eq!(value.path, ["name"]);
    assert_eq!(
        branches
            .iter()
            .map(|branch| branch.key.as_str())
            .collect::<Vec<_>>(),
        ["masculine", "feminine", "_"]
    );
    validate_ir(&schema, &locale).expect("inline dispatch validates");
}

#[test]
fn ir_validation_requires_inline_function_enum_coverage() {
    let schema = lower_schema(
        &parse_schema("enum Gender { masculine, feminine, other }\ngreeting(gender: Gender)\n")
            .expect("schema"),
    );
    let locale = lower_locale(
        &parse_locale("greeting = {fn(gender) {\n  masculine => Dear\n  feminine => Kind\n}}\n")
            .expect("locale"),
    );

    let errors = validate_ir(&schema, &locale).expect_err("missing inline branch must fail");

    assert!(errors.iter().any(|error| {
        error.code == "IR034"
            && error
                .message
                .contains("inline fn is not exhaustive for enum `Gender`")
    }));
}

#[test]
fn ir_validation_accepts_nested_enum_and_plural_inline_dispatch() {
    let schema = lower_schema(
        &parse_schema(
            "enum Gender { masculine, feminine, other }\nsummary(gender: Gender, count: Number)\n",
        )
        .expect("schema"),
    );
    let locale = lower_locale(
        &parse_locale(
            "summary = {fn(gender, Plural(count)) {\n  masculine {\n    one => one\n    other => many\n  }\n  feminine {\n    one => one\n    other => many\n  }\n  other {\n    one => one\n    other => many\n  }\n}}\n",
        )
        .expect("locale"),
    );

    validate_ir(&schema, &locale).expect("enum and plural selectors validate");
}

#[test]
fn inline_function_lowering_matches_named_function_input_roles_and_branches() {
    let schema = lower_schema(
        &parse_schema(
            "type Label = String\nenum Tone { formal, casual }\ngreeting(label: Label, tone: Tone)\n",
        )
        .expect("schema"),
    );
    let locale = lower_locale(
        &parse_locale(
            "fn Named(Tone, label: Label) {\n\
               formal => {label}\n\
               casual => {label}\n\
             }\n\
             greeting = {fn(tone, value: label) {\n\
               formal => {value}\n\
               casual => {value}\n\
             }}\n",
        )
        .expect("locale"),
    );
    let body = locale.messages[0].body.as_ref().expect("message body");
    let IrTextPart::Placeholder(expression) = &body.parts[0] else {
        panic!("inline placeholder");
    };
    let IrExpressionKind::InlineFunction { inputs, branches } = &expression.kind else {
        panic!("inline kind");
    };

    assert!(matches!(inputs[0], IrInlineFunctionInput::Selector { .. }));
    assert!(matches!(inputs[1], IrInlineFunctionInput::Binding { .. }));
    assert!(locale.functions[0].parameters[0].name.is_none());
    assert_eq!(
        locale.functions[0].parameters[1].name.as_deref(),
        Some("label")
    );
    assert_eq!(
        branches
            .iter()
            .map(|branch| branch.key.as_str())
            .collect::<Vec<_>>(),
        locale.functions[0]
            .branches
            .iter()
            .map(|branch| branch.key.as_str())
            .collect::<Vec<_>>()
    );
    assert!(expression.path.is_empty());
    assert!(expression.arguments.is_empty());
    validate_ir(&schema, &locale).expect("named and inline function semantics match");
}

#[test]
fn inline_function_plural_selector_accepts_numeric_outer_value() {
    let schema = lower_schema(&parse_schema("summary(count: Decimal)\n").expect("schema"));
    let locale = lower_locale(
        &parse_locale(
            "summary = {fn(Plural(count)) {\n\
               one => one {count}\n\
               other => many {count}\n\
             }}\n",
        )
        .expect("locale"),
    );

    validate_ir(&schema, &locale).expect("Plural selector accepts Decimal");
}

#[test]
fn plural_results_forward_to_plural_functions_and_forms_without_becoming_numbers() {
    let schema = lower_schema(
        &parse_schema("enum Fruit { apple }\nsummary(fruit: Fruit, count: Number)\n").unwrap(),
    );
    let declarations = concat!(
        "fn Echo(value: Plural) { _ => {value} }\n",
        "fn Forward(value: Plural) { _ => {Echo(value)} }\n",
        "fn Numeric(value: Number) { _ => {value} }\n",
        "impl Fruit { apple { one => ONE\n_ => OTHER\n",
        "form nom(Plural) { one => ONE_NOM\n_ => OTHER_NOM\n} } }\n",
    );
    let valid = lower_locale(
        &parse_locale(&format!(
            "{declarations}summary = {{Echo(Plural(count))}}|{{Forward(Plural(count))}}|\
         {{fruit(Plural(count))}}|{{fruit.nom(Plural(count))}}|\
         {{fn(value: Plural(count)) {{ _ => {{Echo(value)}} }} }}\n",
        ))
        .unwrap(),
    );
    validate_ir(&schema, &valid).expect("classified values are assignable to Plural");

    for (expression, code) in [
        ("Echo(fruit)", "IR026"),
        ("Numeric(Plural(count))", "IR027"),
        ("Plural(Plural(count))", "IR026"),
    ] {
        let locale = lower_locale(
            &parse_locale(&format!("{declarations}summary = {{{expression}}}\n")).unwrap(),
        );
        let errors =
            validate_ir(&schema, &locale).expect_err("plural and numeric domains stay distinct");
        assert!(
            errors.iter().any(|error| error.code == code),
            "{expression}: {errors:?}"
        );
    }
}

#[test]
fn inline_function_rejects_unresolved_binding_rhs() {
    let schema = lower_schema(&parse_schema("summary(count: String)\n").expect("schema"));
    let locale = lower_locale(
        &parse_locale("summary = {fn(label: missing) {\n  _ => {label}\n}}\n").expect("locale"),
    );

    let errors = validate_ir(&schema, &locale).expect_err("binding RHS must resolve");
    assert!(errors
        .iter()
        .any(|error| error.code == "IR015" && error.message == "unresolved reference `missing`"));
}

#[test]
fn inline_function_branch_is_a_lexical_closure_over_outer_parameters() {
    let schema = lower_schema(
        &parse_schema("enum Tone { formal, casual }\ngreeting(tone: Tone, hidden: String)\n")
            .expect("schema"),
    );
    let locale = lower_locale(
        &parse_locale("greeting = {fn(tone) {\n  formal => {hidden}\n  casual => visible\n}}\n")
            .expect("locale"),
    );

    validate_ir(&schema, &locale).expect("outer parameters remain visible in branch text");
}

#[test]
fn inline_function_binding_can_evaluate_a_global_in_lexical_scope() {
    let schema = lower_schema(&parse_schema("greeting\n").expect("schema"));
    let locale = lower_locale(
        &parse_locale("let label = global\ngreeting = {fn(value: label) {\n  _ => {value}\n}}\n")
            .expect("locale"),
    );

    validate_ir(&schema, &locale).expect("global can initialize local payload binding");
}

#[test]
fn binding_only_and_zero_input_inline_functions_use_the_structural_wildcard() {
    let schema = lower_schema(&parse_schema("greeting(name: String)\nplain\n").expect("schema"));
    let locale = lower_locale(
        &parse_locale(
            "greeting = {fn(label: name) {\n  _ => {label} / {name}\n}}\n\
             plain = {fn() {\n  _ => ready\n}}\n",
        )
        .expect("locale"),
    );

    validate_ir(&schema, &locale).expect("selectorless inline functions validate");
}

#[test]
fn inline_bindings_have_simultaneous_rhs_scope() {
    let schema = lower_schema(&parse_schema("greeting(name: String)\n").expect("schema"));
    let locale = lower_locale(
        &parse_locale(
            "greeting = {fn(first: name, second: first) {\n  _ => {first} {second}\n}}\n",
        )
        .expect("locale"),
    );

    let errors = validate_ir(&schema, &locale).expect_err("sibling RHS must stay invisible");
    assert!(errors
        .iter()
        .any(|error| error.code == "IR015" && error.message == "unresolved reference `first`"));
}

#[test]
fn ir_boundary_rejects_selector_after_inline_binding() {
    let schema = lower_schema(
        &parse_schema("enum Tone { formal, casual }\ngreeting(name: String, tone: Tone)\n")
            .expect("schema"),
    );
    let mut locale = lower_locale(
        &parse_locale(
            "greeting = {fn(tone, label: name) {\n  formal => {label}\n  casual => {label}\n}}\n",
        )
        .expect("locale"),
    );
    let body = locale.messages[0].body.as_mut().expect("body");
    let IrTextPart::Placeholder(expression) = &mut body.parts[0] else {
        panic!("inline placeholder");
    };
    let IrExpressionKind::InlineFunction { inputs, .. } = &mut expression.kind else {
        panic!("inline function");
    };
    inputs.swap(0, 1);

    let errors = validate_ir(&schema, &locale).expect_err("input order must be validated in IR");
    assert!(errors.iter().any(|error| {
        error.code == "IR038"
            && error
                .message
                .contains("selectors must precede named payload bindings")
    }));
}

#[test]
fn named_function_dispatch_uses_only_leading_unnamed_parameters() {
    let schema = lower_schema(
        &parse_schema("enum Tone { formal, casual }\ngreeting(tone: Tone)\n").expect("schema"),
    );
    let locale = lower_locale(
        &parse_locale(
            "fn Payload(tone: Tone) {\n  _ => {tone}\n}\n\
             greeting = {Payload(tone)}\n",
        )
        .expect("locale"),
    );

    validate_ir(&schema, &locale).expect("named enum payload does not add dispatch");
}

#[test]
fn ir_boundary_rejects_named_payload_before_dispatch_parameter() {
    let schema = lower_schema(
        &parse_schema("enum Tone { formal, casual }\ngreeting(label: String, tone: Tone)\n")
            .expect("schema"),
    );
    let mut locale = lower_locale(
        &parse_locale(
            "fn Ordered(Tone, label: String) {\n\
               formal => {label}\n\
               casual => {label}\n\
             }\n\
             greeting = {Ordered(tone, label)}\n",
        )
        .expect("locale"),
    );
    locale.functions[0].parameters.swap(0, 1);

    let errors = validate_ir(&schema, &locale).expect_err("parameter order must validate in IR");
    assert!(errors.iter().any(|error| {
        error.code == "IR038"
            && error
                .message
                .contains("dispatch parameters must precede named payload parameters")
    }));
}

#[test]
fn ir_boundary_rejects_implicit_plural_form_maps() {
    let schema = lower_schema(&parse_schema("enum Fruit { apple }\n").expect("schema"));
    let mut locale = lower_locale(
        &parse_locale(
            "impl Fruit {\n\
               apple {\n\
                 form nom(Plural) {\n\
                   one => apple\n\
                   other => apples\n\
                 }\n\
               }\n\
             }\n",
        )
        .expect("locale"),
    );
    let IrFormEntry::Attribute { parameters, .. } = &mut locale.forms[0].variants[0].entries[0]
    else {
        panic!("form attribute");
    };
    parameters.clear();

    let errors = validate_ir(&schema, &locale).expect_err("implicit dispatch must fail in IR");
    assert!(errors.iter().any(|error| {
        error.code == "IR039"
            && error
                .message
                .contains("requires exactly one dispatch parameter, got 0")
    }));
}

#[test]
fn inline_function_closes_over_named_form_attribute_parameters() {
    let schema = lower_schema(&parse_schema("enum Fruit { apple }\n").expect("schema"));
    let locale = lower_locale(
        &parse_locale(
            "enum Gender { male, female }\n\
             impl Fruit {\n\
               apple {\n\
                 form label(gender: Gender) {\n\
                   male => {fn(gender) {\n\
                     male => male\n\
                     female => female\n\
                   }}\n\
                   female => female\n\
                 }\n\
               }\n\
             }\n",
        )
        .expect("locale"),
    );

    validate_ir(&schema, &locale).expect("form attribute parameter is in lexical scope");
}

#[test]
fn ir_validation_rejects_unknown_inline_enum_branch_even_with_wildcard() {
    let schema = lower_schema(
        &parse_schema("enum Gender { masculine, other }\ngreeting(gender: Gender)\n")
            .expect("schema"),
    );
    let locale = lower_locale(
        &parse_locale("greeting = {fn(gender) {\n  typo => Wrong\n  _ => Friend\n}}\n")
            .expect("locale"),
    );

    let errors = validate_ir(&schema, &locale).expect_err("unknown branch must fail");

    assert!(errors.iter().any(|error| {
        error.code == "IR036"
            && error
                .message
                .contains("unknown enum `Gender` branch `typo`")
    }));
}

#[test]
fn ir_validation_rejects_inline_branches_after_wildcard() {
    let schema = lower_schema(&parse_schema("greeting(value: String)\n").expect("schema"));
    let locale = lower_locale(
        &parse_locale("greeting = {fn(value) {\n  _ => Friend\n  later => Unreachable\n}}\n")
            .expect("locale"),
    );

    let errors = validate_ir(&schema, &locale).expect_err("wildcard ordering must fail");

    assert!(errors
        .iter()
        .any(|error| error.code == "IR037" && error.message.contains("unreachable after `_`")));
}

#[test]
fn lowering_preserves_recursive_group_paths() {
    let schema = parse_schema("shop { main { title } local { title } }\n").expect("schema parses");
    let locale = parse_locale("shop { main { title = Main } local { title = Local } }\n")
        .expect("locale parses");

    assert_eq!(
        lower_schema(&schema)
            .messages
            .iter()
            .map(|message| message.name.as_str())
            .collect::<Vec<_>>(),
        ["shop.main.title", "shop.local.title"]
    );
    assert_eq!(
        lower_locale(&locale)
            .messages
            .iter()
            .map(|message| message.name.as_str())
            .collect::<Vec<_>>(),
        ["shop.main.title", "shop.local.title"]
    );
}

#[test]
fn lowering_preserves_group_metadata_for_nested_and_empty_groups() {
    let schema = parse_schema(
        "/// Root docs\nroot {\n  /// Empty docs\n  empty {}\n  /// Nested docs\n  nested {\n    title\n  }\n}\n",
    )
    .expect("schema parses");
    let SchemaDeclaration::Group(root) = &schema.declarations()[0] else {
        panic!("expected schema group");
    };
    let module = lower_schema(&schema);

    assert_eq!(
        module
            .groups
            .iter()
            .map(|group| group.name.as_str())
            .collect::<Vec<_>>(),
        ["root", "root.empty", "root.nested"]
    );
    assert_eq!(module.groups[0].docs, ["Root docs"]);
    assert_eq!(module.groups[1].docs, ["Empty docs"]);
    assert_eq!(module.groups[2].docs, ["Nested docs"]);
    assert_eq!(module.groups[0].span, root.span);
    assert_eq!(module.groups[1].span, root.groups[0].span);
    assert_eq!(module.groups[2].span, root.groups[1].span);
    assert!(module
        .messages
        .iter()
        .any(|message| message.name == "root.nested.title"));
}

#[test]
fn lowering_preserves_locale_group_docs_and_spans() {
    let locale = parse_locale(
        "/// Root docs\nroot {\n  /// Nested docs\n  nested {\n    title = Title\n  }\n}\n",
    )
    .expect("locale parses");
    let LocaleDeclaration::Group(root) = &locale.declarations()[0] else {
        panic!("expected locale group");
    };
    let module = lower_locale(&locale);

    assert_eq!(
        module
            .groups
            .iter()
            .map(|group| group.name.as_str())
            .collect::<Vec<_>>(),
        ["root", "root.nested"]
    );
    assert_eq!(module.groups[0].docs, ["Root docs"]);
    assert_eq!(module.groups[1].docs, ["Nested docs"]);
    assert_eq!(module.groups[0].span, root.span);
    assert_eq!(module.groups[1].span, root.groups[0].span);
    assert_eq!(module.messages[0].name, "root.nested.title");
}

#[test]
fn project_namespace_keeps_local_group_named_like_filesystem_namespace_distinct() {
    let schema = parse_schema("shop { title }\n").expect("schema parses");
    let mut module = lower_schema(&schema);
    qualify_module(&mut module, "shop.checkout");

    assert_eq!(module.groups[0].name, "shop.checkout.shop");
    assert_eq!(module.messages[0].name, "shop.checkout.shop.title");
    assert_eq!(module.origins[0].name, "shop.checkout.shop");
}

#[test]
fn lowering_preserves_multiline_mode_after_normalization() {
    let locale =
        parse_locale("dedented = \"\"\"\n  Hello\n\"\"\"\nraw_value = raw\"\"\"  exact\n\"\"\"\n")
            .expect("locale parses");
    let module = lower_locale(&locale);

    assert_eq!(
        module.messages[0].body.as_ref().expect("body").mode,
        IrTextBlockMode::Dedented
    );
    assert_eq!(
        module.messages[1].body.as_ref().expect("body").mode,
        IrTextBlockMode::Raw
    );
}

#[test]
fn locale_enums_survive_lowering() {
    let locale = parse_locale("enum Gender { male, female }\n").expect("locale parses");
    let module = lower_locale(&locale);

    assert_eq!(module.enums.len(), 1);
    assert_eq!(module.enums[0].name, "Gender");
}

#[test]
fn validated_ir_rejects_duplicate_vectors() {
    let schema_file = parse_schema("message\n").expect("schema parses");
    let mut schema = lower_schema(&schema_file);
    schema.messages.push(schema.messages[0].clone());
    let locale = lower_locale(&parse_locale("message = ok\n").expect("locale parses"));

    let errors = validate_ir(&schema, &locale).expect_err("duplicate IR is invalid");
    assert!(errors.iter().any(|error| error.code == "IR001"));
}

#[test]
fn validated_ir_walks_form_text_and_nested_objects() {
    let schema = lower_schema(&parse_schema("enum Fruit { apple }\n").expect("schema parses"));
    let locale = lower_locale(
        &parse_locale("impl Fruit { apple { display { short = {missing} } } }\n")
            .expect("locale parses"),
    );

    let errors = validate_ir(&schema, &locale).expect_err("nested reference is invalid");
    assert!(errors
        .iter()
        .any(|error| error.message == "unresolved reference `missing`"));
}

#[test]
fn qualified_enum_fields_reject_undeclared_variants() {
    let mut schema = lower_schema(
        &parse_schema("enum Fruit { apple }\nenum Tone { formal }\ntype Voice = Tone\n").unwrap(),
    );
    qualify_module(&mut schema, "shop");
    for value in ["formal", "bogus"] {
        let source = format!("impl Fruit {{ apple {{ Voice = {value} }} }}\n");
        let mut locale = lower_locale(&parse_locale(&source).unwrap());
        qualify_module(&mut locale, "shop");
        let result = validate_ir(&schema, &locale);
        if value == "formal" {
            result.unwrap();
        } else {
            let errors = result.unwrap_err();
            assert_eq!(errors.len(), 1);
            assert_eq!(errors[0].code, "IR040");
        }
    }
}

#[test]
fn local_enum_can_have_exactly_one_implementation_in_either_order() {
    let schema = lower_schema(&parse_schema("").unwrap());
    let ty = "enum Size { small }\n";
    let implementation = "impl Size { small { label = Small } }\n";
    for pair in [
        format!("{ty}{implementation}"),
        format!("{implementation}{ty}"),
    ] {
        let locale = lower_locale(&parse_locale(&pair).unwrap());
        crate::validate_locale_origins(&locale).unwrap();
        validate_ir(&schema, &locale).unwrap();
        for extra in [ty, implementation, "fn Size() { _ => Other }\n"] {
            let invalid = lower_locale(&parse_locale(&format!("{pair}{extra}")).unwrap());
            assert!(crate::validate_locale_origins(&invalid).is_err());
            assert!(validate_ir(&schema, &invalid).is_err());
        }
    }
}

#[test]
fn cycles_follow_resolved_form_properties_and_inline_calls_only() {
    let schema =
        lower_schema(&parse_schema("enum Fruit { apple }\ntype Produce = Fruit\n").unwrap());
    let source = "fn Echo(item: Produce) { _ => {item.label(item)} }\n\
                  impl Fruit { apple {\n\
                    form label(next: Fruit) { _ => {fn(value: next) { _ => {Echo(value)} }} }\n\
                    short = Apple\n\
                  } }\n";
    let locale = lower_locale(
        &linguini_syntax::parse_locale_in(source, linguini_syntax::SourceId(37)).unwrap(),
    );
    let errors = validate_ir(&schema, &locale).expect_err("form calls back into Echo");
    let [error] = errors.as_slice() else {
        panic!("{errors:?}");
    };
    assert_eq!(error.code, "IR033");
    assert_eq!(error.span.unwrap().source, linguini_syntax::SourceId(37));
    assert_eq!(error.related.len(), 2);
    for (edge, expression) in error
        .related
        .iter()
        .zip(["item.label(item)", "Echo(value)"])
    {
        assert_eq!(edge.span.source, linguini_syntax::SourceId(37));
        assert_eq!(&source[edge.span.start..edge.span.end], expression);
        assert!(edge.message.contains("Fruit.label"));
        assert!(edge.message.contains("Echo()"));
    }

    let acyclic = source.replace("item.label(item)", "item.short");
    let locale = lower_locale(&parse_locale(&acyclic).unwrap());
    validate_ir(&schema, &locale).expect("a sibling property does not call Echo");
}

#[test]
fn validated_ir_reports_variable_cycle_once_with_edges() {
    let schema = lower_schema(&parse_schema("").expect("schema parses"));
    let locale = lower_locale(&parse_locale("let a = {b}\nlet b = {a}\n").expect("locale parses"));

    let errors = validate_ir(&schema, &locale).expect_err("cycle is invalid");
    let cycles = errors
        .iter()
        .filter(|error| error.code == "IR033")
        .collect::<Vec<_>>();
    assert_eq!(cycles.len(), 1, "{errors:#?}");
    assert_eq!(cycles[0].related.len(), 2);
}

#[test]
fn validated_ir_rejects_formatter_type_mismatch() {
    let schema = lower_schema(&parse_schema("message(value: String)\n").expect("schema parses"));
    let locale = lower_locale(
        &parse_locale("message = {value @date(style = \"short\")}\n").expect("locale parses"),
    );

    let errors = validate_ir(&schema, &locale).expect_err("formatter is invalid");
    assert!(errors.iter().any(|error| error.code == "IR032"));
}

#[test]
fn numeric_styles_are_static_validated_options_on_aliases_and_nested_inputs() {
    let schema = lower_schema(
        &parse_schema("type Ratio = Decimal @number(style = \"percent\")\nmessage(value: Ratio)\n")
            .unwrap(),
    );
    let locale = |body: &str| {
        lower_locale(
            &parse_locale(&format!(
                "fn Echo(value: String) {{ _ => {{value}} }}\nmessage = {body}\n"
            ))
            .unwrap(),
        )
    };
    for body in [
        "{value}",
        "{value @number(style = \"percent\")}",
        "{value @number(style = \"decimal\")}",
        "{value @number(style = \"scientific\")}",
        "{value @number(style = \"engineering\")}",
        "{value @number(style = compactShort)}",
        "{value @currency(code = USD, style = compactShort)}",
        "{Echo(value @currency(code = EUR, style = standard))}",
        "{Echo(value @number(style = compactLong))}",
        "{Echo(value @number(style = \"engineering\"))}",
        "{Echo(value @number(style = \"percent\"))}",
        "{fn(copy: value @number(style = \"percent\")) { _ => {copy} }}",
    ] {
        validate_ir(&schema, &locale(body)).unwrap();
    }
    for (body, code) in [
        (
            "{value @currency(code = EUR, style = compactLong)}",
            "IR031",
        ),
        (
            "{value @currency(code = EUR, style = compactShort, usage = cash)}",
            "IR031",
        ),
        (
            "{value @currency(code = EUR, style = compactShort, display = name)}",
            "IR031",
        ),
        ("{value @number(style = \"Engineering\")}", "IR031"),
        ("{value @number(style = \"Percent\")}", "IR031"),
        ("{Echo(value @number(style = \"\"))}", "IR031"),
        ("{value @number(max_fraction = \"2\")}", "IR030"),
    ] {
        let errors = validate_ir(&schema, &locale(body)).unwrap_err();
        assert!(
            errors.iter().any(|error| error.code == code),
            "{body}: {errors:?}"
        );
    }
    let duplicate =
        parse_locale("message = {value @number(style = \"percent\", style = \"decimal\")}\n")
            .unwrap_err();
    assert!(duplicate.iter().any(|error| error
        .message
        .contains("duplicate annotation argument `style`")));
    let strings = lower_schema(&parse_schema("message(value: String)\n").unwrap());
    assert!(
        validate_ir(&strings, &locale("{value @number(style = \"percent\")}"))
            .unwrap_err()
            .iter()
            .any(|error| error.code == "IR032")
    );
}

#[test]
fn currency_displays_are_static_options_and_formatted_call_arguments_are_strings() {
    let schema=lower_schema(&parse_schema("type Money = Decimal @currency(code = \"USD\", display = \"code\")\nmessage(value: Money)\n").unwrap());
    let locale = |body: &str| {
        lower_locale(
            &parse_locale(&format!(
                "fn Echo(value: String) {{ _ => {{value}} }}\nmessage = {body}\n"
            ))
            .unwrap(),
        )
    };
    for body in [
        "{value}",
        "{value @currency(code = \"USD\", display = \"code\")}",
        "{value @currency(code = \"USD\", display = \"symbol\", accounting = \"true\")}",
        "{value @currency(code = \"USD\", display = \"narrowSymbol\", usage = \"cash\")}",
        "{value @currency(code = USD, display = name)}",
        "{Echo(value @currency(code = \"USD\", display = \"code\"))}",
        "{fn(copy: value @currency(code = \"USD\", display = \"code\")) { _ => {copy} }}",
    ] {
        validate_ir(&schema, &locale(body)).unwrap();
    }
    for display in ["", "Code", "Name", "NarrowSymbol"] {
        let errors = validate_ir(
            &schema,
            &locale(&format!(
                "{{value @currency(code = \"USD\", display = \"{display}\")}}"
            )),
        )
        .unwrap_err();
        assert!(errors.iter().any(|error| {
            error.code == "IR031"
            && error.message
                == "currency formatter option `display` must be symbol, code, narrowSymbol, or name"
        }));
    }
    let duplicate = parse_locale(
        "message = {value @currency(code = \"USD\", display = \"symbol\", display = \"code\")}\n",
    )
    .unwrap_err();
    assert!(duplicate.iter().any(|error| error
        .message
        .contains("duplicate annotation argument `display`")));
    let strings = lower_schema(&parse_schema("message(value: String)\n").unwrap());
    assert!(validate_ir(
        &strings,
        &locale("{value @currency(code = \"USD\", display = \"code\")}")
    )
    .unwrap_err()
    .iter()
    .any(|error| error.code == "IR032"));
}

#[test]
fn validated_ir_accepts_date_time_styles_and_rejects_unknown_widths() {
    let schema = lower_schema(&parse_schema("message(value: Date)\n").expect("schema parses"));
    let valid = lower_locale(
        &parse_locale("message = {value @date(style = \"long\", time_style = \"short\")}\n")
            .expect("locale parses"),
    );
    validate_ir(&schema, &valid).expect("date and time styles are valid");

    let invalid = lower_locale(
        &parse_locale("message = {value @date(time_style = \"narrow\")}\n").expect("locale parses"),
    );
    let errors = validate_ir(&schema, &invalid).expect_err("unknown time width is invalid");
    assert!(errors.iter().any(|error| {
        error.code == "IR031"
            && error.message
                == "date formatter option `time_style` must be full, long, medium, or short"
    }));
}

#[test]
fn date_skeletons_are_static_field_ids_and_exclude_style_options() {
    let schema = lower_schema(&parse_schema("message(value: Date)\n").unwrap());
    let duplicate =
        parse_locale("message = {value @date(calendar = \"roc\", calendar = \"buddhist\")}\n")
            .unwrap_err();
    assert!(duplicate.iter().any(|error| error
        .message
        .contains("duplicate annotation argument `calendar`")));
    let locale = |arguments: &str| {
        lower_locale(&parse_locale(&format!("message = {{value @date({arguments})}}\n")).unwrap())
    };
    validate_ir(&schema, &locale("skeleton = \"yMMMd\"")).unwrap();
    validate_ir(&schema, &locale("calendar = indian, skeleton = GyMd")).unwrap();
    for calendar in [
        "gregory",
        "gregorian",
        "iso8601",
        "buddhist",
        "roc",
        "japanese",
        "indian",
    ] {
        validate_ir(
            &schema,
            &locale(&format!("calendar = {calendar:?}, skeleton = \"GyMd\"")),
        )
        .unwrap();
    }
    assert!(validate_ir(&schema, &locale("calendar = \"unknown\""))
        .unwrap_err()
        .iter()
        .any(|error| error.code == "IR031"));
    for (arguments, expected) in [
        ("skeleton = \"\"", "nonempty sequence"),
        ("skeleton = \"y-MM-dd\"", "ASCII field letters"),
        ("skeleton = \"год\"", "ASCII field letters"),
        (
            "skeleton = \"yMMMd\", style = \"long\"",
            "cannot be combined",
        ),
        (
            "time_style = \"short\", skeleton = \"Hm\"",
            "cannot be combined",
        ),
    ] {
        let errors = validate_ir(&schema, &locale(arguments)).unwrap_err();
        assert!(
            errors
                .iter()
                .any(|error| error.code == "IR031" && error.message.contains(expected)),
            "{arguments}: {errors:?}"
        );
    }
}

#[test]
fn validated_ir_rejects_non_exhaustive_plural_dispatch() {
    let schema = lower_schema(&parse_schema("").expect("schema parses"));
    let locale = lower_locale(
        &parse_locale("form Count(Plural) {\n  one => item\n}\n").expect("locale parses"),
    );

    let errors = validate_ir(&schema, &locale).expect_err("dispatch must be exhaustive");
    assert!(errors.iter().any(|error| {
        error.code == "IR034"
            && error.message
                == "function `Count` is not exhaustive for `Plural`; add an `other` or `_` branch"
    }));
}

#[test]
fn validated_ir_accepts_explicitly_exhaustive_enum_dispatch() {
    let schema = lower_schema(&parse_schema("").expect("schema parses"));
    let locale = lower_locale(
        &parse_locale(
            "enum Tone { formal, casual }\n\
             form Greeting(Tone) {\n\
               formal => Hello\n\
               casual => Hi\n\
             }\n",
        )
        .expect("locale parses"),
    );

    validate_ir(&schema, &locale).expect("all enum variants are covered");
}

#[test]
fn validated_ir_rejects_non_exhaustive_nested_enum_dispatch() {
    let schema = lower_schema(&parse_schema("").expect("schema parses"));
    let locale = lower_locale(
        &parse_locale(
            "enum Gender { male, female }\n\
             form Delivered(Plural, Gender) {\n\
               one {\n\
                 male => Delivered\n\
               }\n\
               _ => Delivered\n\
             }\n",
        )
        .expect("locale parses"),
    );

    let errors = validate_ir(&schema, &locale).expect_err("nested dispatch must be exhaustive");
    assert!(errors.iter().any(|error| {
        error.code == "IR034"
            && error.message
                == "function `Delivered` is not exhaustive for enum `Gender`; missing branch `female`"
    }));
}

#[test]
fn validated_ir_rejects_non_exhaustive_impl_map() {
    let schema = lower_schema(&parse_schema("").expect("schema parses"));
    let locale = lower_locale(
        &parse_locale(
            "enum Fruit { apple }\n\
             impl Fruit {\n\
               apple {\n\
                 form nom(Plural) {\n\
                   one => apple\n\
                 }\n\
               }\n\
             }\n",
        )
        .expect("locale parses"),
    );

    let errors = validate_ir(&schema, &locale).expect_err("impl map must be exhaustive");
    assert!(errors.iter().any(|error| {
        error.code == "IR034"
            && error.message
                == "form `Fruit.nom` is not exhaustive for `Plural`; add an `other` or `_` branch"
    }));
}

#[test]
fn override_resolution_replaces_value_but_preserves_provenance() {
    let locale =
        parse_locale("message = first\noverride message = second\n").expect("locale parses");
    assert!(matches!(
        locale.declarations()[1],
        LocaleDeclaration::Override(_)
    ));
    let module = lower_locale(&locale);

    assert_eq!(module.messages.len(), 1);
    assert_eq!(
        module
            .origins
            .iter()
            .filter(|origin| origin.name == "message")
            .count(),
        2
    );
    assert!(module
        .origins
        .last()
        .is_some_and(|origin| origin.is_override));

    let errors = crate::validate_locale_origins(&module)
        .expect_err("same-source overrides cannot reach code generation");
    let conflict = errors.iter().find(|error| error.code == "IR000").unwrap();
    assert_eq!(conflict.span, Some(module.origins[1].span));
    assert_eq!(conflict.related[0].span, module.origins[0].span);
}

#[test]
fn override_group_removes_descendants_but_preserves_group_provenance() {
    let locale = parse_locale(
        "shop {\n  title = First\n  nested { old = Old }\n}\n\
         override shop {\n  title = Second\n}\n",
    )
    .expect("locale parses");
    let module = lower_locale(&locale);

    assert_eq!(
        module
            .groups
            .iter()
            .map(|group| group.name.as_str())
            .collect::<Vec<_>>(),
        ["shop"]
    );
    assert_eq!(
        module
            .messages
            .iter()
            .map(|message| message.name.as_str())
            .collect::<Vec<_>>(),
        ["shop.title"]
    );
    let origins = module
        .origins
        .iter()
        .map(|origin| (origin.name.as_str(), origin.is_override))
        .collect::<Vec<_>>();
    assert_eq!(
        origins,
        [
            ("shop", false),
            ("shop.title", false),
            ("shop.nested", false),
            ("shop.nested.old", false),
            ("shop", true),
            ("shop.title", true),
        ]
    );
}

#[test]
fn validation_rejects_duplicate_and_cross_kind_group_paths() {
    let duplicate =
        lower_schema(&parse_schema("one { first }\none { second }\n").expect("schema parses"));
    let locale = lower_locale(&parse_locale("").expect("locale parses"));
    let errors = validate_ir(&duplicate, &locale).expect_err("duplicate groups must fail");
    assert!(errors.iter().any(|error| error.code == "IR001"));

    let cross_kind = lower_schema(&parse_schema("same\nsame { child }\n").expect("schema parses"));
    let errors = validate_ir(&cross_kind, &locale).expect_err("cross-kind path must fail");
    assert!(errors
        .iter()
        .any(|error| { error.code == "IR002" && error.message.contains("same") }));
}

#[test]
fn project_namespace_qualifies_declarations_types_references_and_origins() {
    let schema = parse_schema(
        "enum Size { small, big }\ntype ChosenSize = Size\nsummary(size: ChosenSize)\n",
    )
    .expect("schema parses");
    let mut schema = lower_schema(&schema);
    qualify_module(&mut schema, "shop.checkout");

    assert_eq!(schema.enums[0].name, "shop.checkout.Size");
    assert_eq!(schema.type_aliases[0].name, "shop.checkout.ChosenSize");
    assert_eq!(schema.type_aliases[0].target, "shop.checkout.Size");
    assert_eq!(schema.messages[0].name, "shop.checkout.summary");
    assert_eq!(
        schema.messages[0].parameters[0].ty,
        "shop.checkout.ChosenSize"
    );
    assert!(schema
        .origins
        .iter()
        .all(|origin| origin.name.starts_with("shop.checkout.")));

    let locale = parse_locale(
        "form SizeWord(Size) { small => small, big => big }\n\
         let label = Size\n\
         summary = {label}: {SizeWord(size)} {fruit.nom(count)}\n",
    )
    .expect("locale parses");
    let mut locale = lower_locale(&locale);
    qualify_module(&mut locale, "shop.checkout");

    assert_eq!(locale.functions[0].name, "shop.checkout.SizeWord");
    assert_eq!(locale.functions[0].parameters[0].ty, "shop.checkout.Size");
    assert_eq!(locale.variables[0].name, "shop.checkout.label");
    assert_eq!(locale.messages[0].name, "shop.checkout.summary");
    let paths = locale.messages[0]
        .body
        .as_ref()
        .expect("message body")
        .parts
        .iter()
        .filter_map(|part| match part {
            IrTextPart::Placeholder(expression) => Some(expression.path.join(".")),
            IrTextPart::Text(_) => None,
        })
        .collect::<Vec<_>>();
    let path_parts = locale.messages[0]
        .body
        .as_ref()
        .expect("message body")
        .parts
        .iter()
        .filter_map(|part| match part {
            IrTextPart::Placeholder(expression) => Some(expression.path.clone()),
            IrTextPart::Text(_) => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(
        paths,
        ["shop.checkout.label", "shop.checkout.SizeWord", "fruit.nom"]
    );
    assert_eq!(
        path_parts,
        [
            vec!["shop.checkout.label"],
            vec!["shop.checkout.SizeWord"],
            vec!["fruit", "nom"]
        ]
    );
}

#[test]
fn project_namespace_qualifies_inline_input_calls_but_keeps_bindings_local() {
    let locale = parse_locale(
        "enum Tone { formal, casual }\n\
         fn Wrap(value: String) { _ => {value} }\n\
         greeting = {fn(tone, label: Wrap(name)) {\n\
           formal => {label}\n\
           casual => {label}\n\
         }}\n",
    )
    .expect("locale parses");
    let mut locale = lower_locale(&locale);
    qualify_module(&mut locale, "shop.checkout");

    let body = locale.messages[0].body.as_ref().expect("message body");
    let IrTextPart::Placeholder(expression) = &body.parts[0] else {
        panic!("inline placeholder");
    };
    let IrExpressionKind::InlineFunction { inputs, branches } = &expression.kind else {
        panic!("inline kind");
    };

    let IrInlineFunctionInput::Selector { value, .. } = &inputs[0] else {
        panic!("selector input");
    };
    assert_eq!(value.path, ["tone"]);
    let IrInlineFunctionInput::Binding { name, value, .. } = &inputs[1] else {
        panic!("payload binding");
    };
    assert_eq!(name, "label");
    assert_eq!(value.path, ["shop.checkout.Wrap"]);
    let crate::IrFunctionBranchValue::Text(text) = &branches[0].value else {
        panic!("text branch");
    };
    let IrTextPart::Placeholder(reference) = &text.parts[0] else {
        panic!("capture reference");
    };
    assert_eq!(reference.path, ["label"]);
}

#[test]
fn locale_qualification_preserves_schema_and_nested_lexical_scopes() {
    let mut schema = lower_schema(
        &parse_schema("enum Item { apple }\nsection { root(helper: Item, count: Number) }\n")
            .unwrap(),
    );
    let mut locale = lower_locale(
        &parse_locale(concat!(
            "fn helper(count: Number) { _ => {count} }\n",
            "fn Forward(helper: Item, count: Number) { _ => {helper} / {helper(count)} }\n",
            "fn pick(item: Item) { _ => {item} }\n",
            "impl Item { apple { form label(pick: Item) { apple => {pick} / {pick(pick)} } } }\n",
            "section { root = {helper} / {helper(count)} / {Forward(helper,count)} / ",
            "{fn(helper: helper) { _ => {helper} / {helper(count)} }} / {helper.label(helper)}\n}\n",
        )).unwrap(),
    );
    crate::qualify_locale_module(&mut locale, &schema, "shop.checkout");
    qualify_module(&mut schema, "shop.checkout");
    ensure_no_unresolved_references(&schema, &locale).unwrap();
    let message = &locale.messages[0];
    assert_eq!(message.name, "shop.checkout.section.root");
    assert!(
        message.parameters.is_empty(),
        "schema keeps ownership of signatures"
    );
    let paths = message
        .body
        .as_ref()
        .unwrap()
        .parts
        .iter()
        .filter_map(|part| match part {
            IrTextPart::Placeholder(expression) => Some(expression.path.join(".")),
            IrTextPart::Text(_) => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(
        paths,
        [
            "helper",
            "shop.checkout.helper",
            "shop.checkout.Forward",
            "",
            "helper.label"
        ]
    );
    assert!(locale
        .origins
        .iter()
        .all(|origin| origin.name.starts_with("shop.checkout.")));
}

#[test]
fn namespace_qualification_reads_inherited_globals_without_mutating_the_context() {
    let mut schema = lower_schema(
        &parse_schema("enum Fruit { apple }\nroot(helper: Fruit, count: Number)\n").unwrap(),
    );
    let mut primary =
        lower_locale(&parse_locale("root = {helper}|{helper(count)}|{suffix}\n").unwrap());
    let mut inherited = lower_locale(
        &parse_locale("let suffix = BASE\nfn helper(count: Number) { _ => {count} }\n").unwrap(),
    );
    let mut context = primary.clone();
    context.try_append(inherited.clone()).unwrap();
    let unchanged = context.clone();
    crate::qualify_locale_module_in_context(&mut primary, &schema, &context, "shop.checkout");
    crate::qualify_locale_module_in_context(&mut inherited, &schema, &context, "shop.checkout");
    assert_eq!(context, unchanged);
    let paths = primary.messages[0]
        .body
        .as_ref()
        .unwrap()
        .parts
        .iter()
        .filter_map(|part| match part {
            IrTextPart::Placeholder(expression) => Some(expression.path.join(".")),
            IrTextPart::Text(_) => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(
        paths,
        ["helper", "shop.checkout.helper", "shop.checkout.suffix"]
    );
    primary.try_append(inherited).unwrap();
    qualify_module(&mut schema, "shop.checkout");
    ensure_no_unresolved_references(&schema, &primary).unwrap();
}

#[test]
fn reference_validation_resolves_qualified_functions_and_variables() {
    let mut schema = lower_schema(
        &parse_schema(
            "enum Size { small, big }\n\
             enum Fruit { apple }\n\
             enum Gender { male, other }\n\
             summary(size: Size, fruit: Fruit)\n",
        )
        .expect("schema parses"),
    );
    qualify_module(&mut schema, "shop.checkout");
    let mut locale = lower_locale(
        &parse_locale(
            "form SizeWord(Size) { small => small\n_ => big }\n\
             impl Fruit { apple { Gender = male } }\n\
             let label = Size\n\
             summary = {label}: {SizeWord(size)} {fruit.Gender}\n",
        )
        .expect("locale parses"),
    );
    qualify_module(&mut locale, "shop.checkout");

    ensure_no_unresolved_references(&schema, &locale)
        .expect("qualified locale dependencies resolve");
}

fn assert_snapshot(path: &str, snapshot: &str) {
    if std::env::var_os("LINGUINI_UPDATE_SNAPSHOTS").is_some() {
        fs::write(repo_root().join(path), snapshot).expect("write snapshot");
    }

    let expected = fs::read_to_string(repo_root().join(path)).expect("read snapshot");
    assert_eq!(snapshot, expected);
}

fn repo_root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("repo root")
}

#[test]
fn try_append_rejects_duplicate_symbols_across_kinds() {
    use crate::{IrMessage, IrModuleBuilder, IrSymbolConflict, IrSymbolKind};

    let module_with = |name: &str| {
        IrModuleBuilder::new()
            .push_message(IrMessage {
                name: name.to_owned(),
                docs: Vec::new(),
                parameters: Vec::new(),
                body: None,
            })
            .build()
            .expect("single message module")
    };

    let mut target = module_with("shop.title");
    target
        .try_append(module_with("shop.subtitle"))
        .expect("distinct names compose");
    assert_eq!(target.messages().len(), 2);

    let conflict = target
        .try_append(module_with("shop.title"))
        .expect_err("duplicate names are rejected");
    assert_eq!(
        conflict,
        IrSymbolConflict {
            kind: IrSymbolKind::Message,
            name: "shop.title".to_owned(),
        }
    );
    // The conflicting source must not leak into the target.
    assert_eq!(target.messages().len(), 2);
}

#[test]
fn builder_rejects_duplicate_names_at_construction() {
    use crate::{IrEnum, IrGroup, IrMessage, IrModuleBuilder};
    use linguini_syntax::Span;

    // One name may exist in different declaration kinds, but never twice
    // within one kind.
    let error = IrModuleBuilder::new()
        .push_enum(IrEnum {
            name: "Fruit".to_owned(),
            docs: Vec::new(),
            variants: vec!["apple".to_owned()],
        })
        .push_message(IrMessage {
            name: "Fruit".to_owned(),
            docs: Vec::new(),
            parameters: Vec::new(),
            body: None,
        })
        .build()
        .expect("distinct kinds may share one name");
    let _ = &error;

    let error = IrModuleBuilder::new()
        .push_group(IrGroup {
            name: "shop".to_owned(),
            docs: Vec::new(),
            span: Span::new(0, 0),
        })
        .push_group(IrGroup {
            name: "shop".to_owned(),
            docs: Vec::new(),
            span: Span::new(1, 2),
        })
        .build()
        .expect_err("duplicate names inside one kind cannot escape construction");
    assert_eq!(error.name, "shop");
}

#[test]
fn symbol_queries_cover_every_declaration_kind() {
    use crate::{
        IrEnum, IrForm, IrGroup, IrMessage, IrModuleBuilder, IrOrigin, IrSymbolKind, IrText,
    };
    use linguini_syntax::Span;

    let module = IrModuleBuilder::new()
        .push_enum(IrEnum {
            name: "Fruit".to_owned(),
            docs: Vec::new(),
            variants: Vec::new(),
        })
        .push_message(IrMessage {
            name: "title".to_owned(),
            docs: Vec::new(),
            parameters: Vec::new(),
            body: Some(IrText {
                parts: Vec::new(),
                mode: IrTextBlockMode::Inline,
                span: Span::new(0, 0),
            }),
        })
        .push_group(IrGroup {
            name: "shop".to_owned(),
            docs: Vec::new(),
            span: Span::new(0, 0),
        })
        .push_form(IrForm {
            name: "label".to_owned(),
            docs: Vec::new(),
            variants: Vec::new(),
        })
        .push_function(crate::IrFunction {
            kind: crate::IrFunctionKind::Form,
            name: "gender".to_owned(),
            docs: Vec::new(),
            parameters: Vec::new(),
            branches: Vec::new(),
        })
        .push_origin(IrOrigin {
            kind: IrSymbolKind::Message,
            name: "title".to_owned(),
            span: Span::new(0, 0),
            is_override: false,
        })
        .build()
        .expect("unique fixture");

    assert!(module.contains_symbol(IrSymbolKind::Enum, "Fruit"));
    assert!(module.contains_symbol(IrSymbolKind::Message, "title"));
    assert!(module.contains_symbol(IrSymbolKind::Group, "shop"));
    assert!(module.contains_symbol(IrSymbolKind::Form, "label"));
    assert!(module.contains_symbol(IrSymbolKind::Function, "gender"));
    assert!(!module.contains_non_group_symbol("shop"));
    assert!(module.contains_non_group_symbol("title"));
    assert_eq!(module.origins().len(), 1);
}

#[test]
fn retain_symbols_filters_declarations_and_provenance() {
    use crate::{IrMessage, IrModuleBuilder, IrOrigin, IrSymbolKind};
    use linguini_syntax::Span;

    let module = IrModuleBuilder::new()
        .push_message(IrMessage {
            name: "keep".to_owned(),
            docs: Vec::new(),
            parameters: Vec::new(),
            body: None,
        })
        .push_message(IrMessage {
            name: "drop.me".to_owned(),
            docs: Vec::new(),
            parameters: Vec::new(),
            body: None,
        })
        .push_origin(IrOrigin {
            kind: IrSymbolKind::Message,
            name: "keep".to_owned(),
            span: Span::new(0, 0),
            is_override: false,
        })
        .push_origin(IrOrigin {
            kind: IrSymbolKind::Message,
            name: "drop.me".to_owned(),
            span: Span::new(0, 0),
            is_override: false,
        })
        .build()
        .expect("fixture");

    let sliced = IrModuleBuilder::seeded(&module)
        .retain_symbols(|kind, name| kind != IrSymbolKind::Message || !name.contains('.'))
        .build()
        .expect("slicing a unique module preserves uniqueness");

    assert_eq!(sliced.messages().len(), 1);
    assert_eq!(sliced.messages()[0].name, "keep");
    assert_eq!(sliced.origins().len(), 1);
}

#[test]
fn typed_ir_rejects_cross_domain_declaration_kinds() {
    use crate::{IrModuleBuilder, IrTypeAlias, IrVariable, LocaleIr, SchemaIr};

    let schema_with_variable = IrModuleBuilder::new()
        .push_variable(IrVariable {
            name: "value".to_owned(),
            docs: Vec::new(),
            value: crate::IrText {
                parts: Vec::new(),
                mode: IrTextBlockMode::Inline,
                span: linguini_syntax::Span::new(0, 0),
            },
        })
        .build()
        .expect("unique module");
    assert!(SchemaIr::try_from_module(schema_with_variable).is_err());

    let locale_with_alias = IrModuleBuilder::new()
        .push_type_alias(IrTypeAlias {
            name: "Alias".to_owned(),
            target: "String".to_owned(),
            docs: Vec::new(),
            formatters: Vec::new(),
        })
        .build()
        .expect("unique module");
    assert!(LocaleIr::try_from_module(locale_with_alias).is_err());

    assert!(
        SchemaIr::try_from_module(lower_schema(&parse_schema("hello\n").expect("schema"))).is_ok()
    );
    assert!(LocaleIr::try_from_module(lower_locale(
        &parse_locale("hello = Hello\n").expect("locale")
    ))
    .is_ok());
}

#[test]
fn typed_validation_preserves_project_domain_types() {
    let schema = crate::lower_schema_typed(&parse_schema("hello\n").expect("schema"));
    let locale = crate::lower_locale_typed(&parse_locale("hello = Hello\n").expect("locale"));

    let project = crate::validate_typed_ir(&schema, &locale).expect("typed project validates");

    assert!(std::ptr::eq(project.schema(), &schema));
    assert!(std::ptr::eq(project.locale(), &locale));
}

#[test]
fn validation_accepts_callable_variants_and_checks_every_variant_and_argument() {
    let schema = lower_schema(
        &parse_schema(
            "enum Fruit { apple, pear }\nroot(fruit: Fruit, count: Number, text: String)\n",
        )
        .expect("schema"),
    );
    let valid = "impl Fruit {\n apple { one => apple\n _ => apples\n label = Apple }\n pear { one => pear\n _ => pears\n label = Pear }\n}\nroot = {fruit(count)}: {fruit.label}\n";
    let locale = lower_locale(&parse_locale(valid).expect("locale"));
    validate_ir(&schema, &locale).expect("callable variants validate");
    for invalid in [
        valid.replace("fruit(count)", "fruit()"),
        valid.replace("fruit(count)", "fruit(count, count)"),
        valid.replace("fruit(count)", "fruit(text)"),
        valid.replace("one => pear\n _ => pears\n ", ""),
    ] {
        let locale =
            lower_locale(&parse_locale(&invalid).expect("invalid semantic fixture parses"));
        assert!(
            validate_ir(&schema, &locale).is_err(),
            "must reject {invalid}"
        );
    }
}

#[test]
fn nested_formatter_results_are_strings_and_all_annotations_are_validated() {
    let schema = lower_schema(&parse_schema("message(value: Number)\n").unwrap());
    let source = |body: &str| {
        lower_locale(
            &parse_locale(&format!(
                "fn Echo(text: String) {{ _ => {{text}} }}\nmessage = {body}\n"
            ))
            .unwrap(),
        )
    };
    for body in [
        "{Echo(value @number)}",
        "{Echo(Echo(value @number))}",
        "{fn(copy: value @number) { _ => {Echo(copy)} }}",
    ] {
        validate_ir(&schema, &source(body)).unwrap();
    }
    for (body, code) in [
        ("{Echo(value @missing)}", "IR028"),
        ("{Echo(value @number(extra = \"x\"))}", "IR030"),
        ("{fn(copy: value @date) { _ => {copy} }}", "IR032"),
        (
            "{fn(copy: Echo(value @number) @missing) { _ => {copy} }}",
            "IR028",
        ),
    ] {
        let errors = validate_ir(&schema, &source(body)).unwrap_err();
        assert_eq!(
            errors.iter().filter(|error| error.code == code).count(),
            1,
            "{body}: {errors:?}"
        );
    }
}

#[test]
fn currency_usage_is_static_and_validated_in_aliases_and_expressions() {
    for usage in ["standard", "cash"] {
        let schema = lower_schema(&parse_schema(&format!("type Price = Decimal @currency(code = \"CHF\", usage = {usage:?})\nroot(value: Price, amount: Decimal)\n")).unwrap());
        let locale = lower_locale(&parse_locale(&format!("root = {{value}} / {{amount @currency(code = \"DKK\", usage = {usage:?}, accounting = \"true\", display = \"code\")}}\n")).unwrap());
        validate_ir(&schema, &locale).unwrap();
    }
    let schema = lower_schema(&parse_schema("root(value: Decimal)\n").unwrap());
    for usage in ["Cash", "cash ", "bank", ""] {
        let locale = lower_locale(
            &parse_locale(&format!(
                "root = {{value @currency(code = \"CHF\", usage = {usage:?})}}\n"
            ))
            .unwrap(),
        );
        let errors = validate_ir(&schema, &locale).unwrap_err();
        assert!(
            errors
                .iter()
                .any(|error| error.code == "IR031" && error.message.contains("usage")),
            "{errors:?}"
        );
    }
    let duplicate = parse_locale(
        "root = {value @currency(code = \"CHF\", usage = \"cash\", usage = \"standard\")}\n",
    )
    .unwrap_err();
    assert!(duplicate.iter().any(|error| error
        .message
        .contains("duplicate annotation argument `usage`")));
}

#[test]
fn date_zones_validate_offsets_named_zones_and_aliases() {
    for value in [
        "UTC",
        "+00:00",
        "-00:00",
        "+05:30",
        "-23:59",
        "America/New_York",
        "US/Eastern",
    ] {
        let schema = lower_schema(
            &parse_schema(&format!(
                "type LocalDate = Date @date(time_zone = {value:?})\nmessage(value: LocalDate)\n"
            ))
            .unwrap(),
        );
        let locale = lower_locale(
            &parse_locale(&format!(
                "message = {{value @date(time_zone = {value:?})}}\n"
            ))
            .unwrap(),
        );
        assert!(validate_ir(&schema, &locale).is_ok(), "{value}");
    }
    for value in ["America/Invalid", "+24:00", "+5:30", "-00:60", "UTC "] {
        let schema = lower_schema(&parse_schema("message(value: Date)\n").unwrap());
        let locale = lower_locale(
            &parse_locale(&format!(
                "message = {{value @date(time_zone = {value:?})}}\n"
            ))
            .unwrap(),
        );
        let errors = validate_ir(&schema, &locale).unwrap_err();
        assert!(
            errors
                .iter()
                .any(|error| error.code == "IR031" && error.message.contains("time_zone")),
            "{value}"
        );
    }
}

#[test]
fn bare_formatter_values_lower_to_the_same_typed_options_as_quoted_values() {
    use linguini_core::formatting::{CurrencyDisplay, CurrencyUsage, Formatter};
    let bare = lower_schema(&parse_schema("type Money = Decimal @currency(code = EUR, accounting = true, display = code, usage = cash)\n").unwrap());
    let quoted = lower_schema(&parse_schema("type Money = Decimal @currency(code = \"EUR\", accounting = \"true\", display = \"code\", usage = \"cash\")\n").unwrap());
    assert_eq!(
        bare.type_aliases()[0].formatters,
        quoted.type_aliases()[0].formatters
    );
    let Formatter::Currency(options) = bare.type_aliases()[0].formatters[0].options().unwrap()
    else {
        panic!("currency options")
    };
    assert_eq!(options.code.as_str(), "EUR");
    assert!(options.accounting);
    assert_eq!(options.display, CurrencyDisplay::Code);
    assert_eq!(options.usage, CurrencyUsage::Cash);
}

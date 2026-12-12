use super::*;
use linguini_ir::{lower_locale, lower_schema};
use linguini_syntax::{parse_locale_in, parse_schema, SourceId};

#[test]
fn shared_plural_selectors_classify_at_each_call_site_before_slicing() {
    let schema = lower_schema(&parse_schema("root(n: Number)\nother(n: Number)\n").unwrap());
    let locale = lower_locale(
        &parse_locale_in(
            concat!(
                "fn A(Plural) { one => Single\n _ => More\n}\n",
                "fn B(Plural, label: String) { _ => {label}\n}\n",
                "fn Echo(value: Plural) { _ => {A(value)}\n}\n",
                "root = {A(n)}|{B(n, A(n))}|{fn(Plural(n)) { one => One\n _ => Other\n}}\n",
                "other = {A(n)}\n",
            ),
            SourceId(1),
        )
        .unwrap(),
    );
    let lowered = lower_inline_functions(&schema, &locale);
    assert_eq!(lower_inline_functions(&schema, &lowered), lowered);
    let [a, b, echo, ..] = lowered.functions() else {
        panic!("missing selectors")
    };
    assert_eq!(a.parameters[0].ty, "String");
    assert_eq!(b.parameters[0].ty, "Plural");
    assert_eq!(echo.parameters[0].ty, "Plural");
    let IrFunctionBranchValue::Text(body) = &echo.branches[0].value else {
        panic!("expected text")
    };
    let mut inputs = vec![];
    for text in lowered
        .messages()
        .iter()
        .filter_map(|m| m.body.as_ref())
        .chain([body])
    {
        crate::requirements::visit_eager_calls(text, |call| {
            if let Some(name) = crate::direct_plural_input(call) {
                inputs.push(name);
            }
            if call.path == ["A"] {
                let argument = &call.arguments[0];
                assert_eq!(argument.span, argument.arguments[0].span);
            }
        });
    }
    assert_eq!(inputs, ["n", "n", "n", "n", "value"]);
}

#[test]
fn lifting_preserves_captures_defaults_source_identity_and_input_order() {
    let schema = lower_schema(&parse_schema("type Price = Decimal @currency(code = \"EUR\")\nsummary(price: Price, label: String)\n").expect("schema"));
    let locale = lower_locale(&parse_locale_in("summary = {fn(Plural(price), copy: label) { one => {copy}: {price} _ => {fn(alias: price) { _ => {alias} }} }}\n", SourceId(19)).expect("locale"));
    let lowered = lower_inline_functions(&schema, &locale);
    assert!(!crate::module_uses_inline_functions(&lowered));
    assert_eq!(lower_inline_functions(&schema, &lowered), lowered);
    assert_eq!(lowered.functions().len(), 2);
    let body = lowered.messages()[0].body.as_ref().expect("body");
    let IrTextPart::Placeholder(call) = &body.parts[0] else {
        panic!("inline call");
    };
    assert_eq!(call.kind, IrExpressionKind::Call);
    assert_eq!(
        call.arguments
            .iter()
            .map(|argument| argument.path.join("."))
            .collect::<Vec<_>>(),
        vec!["Plural", "label", "price"]
    );
    let helper = lowered
        .functions()
        .iter()
        .find(|function| function.name == call.path[0])
        .expect("outer function");
    assert_eq!(
        helper
            .parameters
            .iter()
            .map(|parameter| (parameter.name.as_deref(), parameter.ty.as_str()))
            .collect::<Vec<_>>(),
        vec![
            (None, "String"),
            (Some("copy"), "String"),
            (Some("price"), "Price")
        ]
    );
    assert_eq!(
        crate::formatter_requests(&schema, &lowered),
        crate::formatter_requests(&schema, &locale)
    );
    for function in lowered.functions() {
        let origin = lowered
            .origins()
            .iter()
            .find(|origin| origin.kind == IrSymbolKind::Function && origin.name == function.name)
            .expect("generated source identity");
        assert_eq!(origin.span.source, SourceId(19));
    }
    let closure = crate::message_dependency_closure(&schema, "en", &lowered, "summary")
        .expect("dependency closure");
    assert_eq!(closure.locale_module().functions().len(), 2);
    assert!(closure.source_ids().contains(&SourceId(19)));
}

#[test]
fn lifted_names_do_not_shadow_source_bindings_or_existing_functions() {
    let schema = lower_schema(&parse_schema("summary(summary_inline: String)\n").expect("schema"));
    let locale = lower_locale(&parse_locale_in("fn summary_inline(value: String) { _ => {value} }\nfn summary_inline2(value: String) { _ => {value} }\nsummary = {fn(copy: summary_inline) { _ => {copy} }}\n", SourceId(20)).expect("locale"));
    let lowered = lower_inline_functions(&schema, &locale);
    assert_eq!(
        lowered.functions().last().expect("helper").name,
        "summary_inline3"
    );
}

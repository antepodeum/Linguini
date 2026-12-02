use std::collections::BTreeMap;

use crate::templates::ExpressionFragment;

use super::facts::ExpressionFacts;
use super::scope::ExpressionScope;
use linguini_ir::{
    is_plural_intrinsic, IrBranch, IrExpression, IrExpressionKind, IrFormEntry, IrFormatter,
    IrFormatterKind, IrFunctionBranch, IrFunctionParameter, IrModule, IrText, IrTextPart, IrValue,
};

use super::names::{private_value_name, property_access, property_key, string_literal};
use super::{render_jsdoc_type, EcmaOptions, TypeModel};

pub(super) fn form_object(
    schema: &IrModule,
    entries: &[IrFormEntry],
    options: &EcmaOptions,
    facts: &ExpressionFacts,
) -> String {
    let fields = entries
        .iter()
        .filter_map(|entry| match entry {
            IrFormEntry::Attribute {
                name,
                parameters,
                value,
            } => Some(minijinja::context! { key => property_key(name), value => attribute_expression(schema, value, parameters, options, facts) }),
            IrFormEntry::Branch(_) => None,
        })
        .collect::<Vec<_>>();
    let branches = entries
        .iter()
        .filter_map(|entry| match entry {
            IrFormEntry::Attribute { .. } => None,
            IrFormEntry::Branch(branch) => Some(branch.clone()),
        })
        .collect::<Vec<_>>();

    if branches.is_empty() {
        return ExpressionFragment::Object.render(minijinja::context! { fields });
    }
    let dispatcher = map_expression(
        schema,
        &branches,
        &[IrFunctionParameter {
            name: None,
            ty: "Plural".to_owned(),
        }],
        options,
        facts,
    );
    if fields.is_empty() {
        return dispatcher;
    }
    // Assigning to function properties such as name or length requires descriptors.
    if entries.iter().any(|entry| {
        matches!(entry, IrFormEntry::Attribute { name, .. }
        if matches!(name.as_str(), "name" | "length" | "caller" | "arguments" | "__proto__"))
    }) {
        return ExpressionFragment::DefineProperties
            .render(minijinja::context! { fields, dispatcher });
    }
    ExpressionFragment::Object.render(minijinja::context! { fields, dispatcher })
}

fn attribute_expression(
    schema: &IrModule,
    value: &IrValue,
    parameters: &[IrFunctionParameter],
    options: &EcmaOptions,
    facts: &ExpressionFacts,
) -> String {
    if let IrValue::Text(text) = value {
        let literal = text
            .parts
            .iter()
            .try_fold(String::new(), |mut value, part| {
                if let IrTextPart::Text(text) = part {
                    value.push_str(text);
                    Some(value)
                } else {
                    None
                }
            });
        if let Some(value) = literal {
            // Enum-valued attributes must retain their literal union when a form is indexed.
            return ExpressionFragment::LiteralAttribute.render(minijinja::context! { value });
        }
    }
    value_expression_with_parameters(schema, value, parameters, options, facts)
}

fn value_expression_with_parameters(
    schema: &IrModule,
    value: &IrValue,
    parameters: &[IrFunctionParameter],
    options: &EcmaOptions,
    facts: &ExpressionFacts,
) -> String {
    match value {
        IrValue::Text(text) => text_expression(text, options, facts),
        IrValue::Map(branches) => map_expression(schema, branches, parameters, options, facts),
        IrValue::Object(entries) => form_object(schema, entries, options, facts),
    }
}

pub fn map_expression(
    schema: &IrModule,
    branches: &[IrBranch],
    parameters: &[IrFunctionParameter],
    options: &EcmaOptions,
    facts: &ExpressionFacts,
) -> String {
    let dispatch = parameters
        .first()
        .expect("validated form maps have one dispatch parameter");
    let parameter = super::names::form_parameter_name(
        dispatch,
        branches,
        &options.plural_function,
        facts.reserved_bindings(),
    );
    let context = ExpressionScope::new(parameters.iter().filter_map(|input| {
        input.name.as_ref().map(|name| {
            (
                name.clone(),
                linguini_codegen::resolve_type_name(schema, &input.ty).to_owned(),
                parameter.clone(),
            )
        })
    }));
    let selector = selector_expression(&parameter, dispatch.ty == "Plural", true, options);
    let decision = linguini_codegen::form_dispatch_plan(branches, selector, |text| {
        text_expression_with_context(text, &context, &BTreeMap::new(), options, facts)
    });
    let body = crate::templates::render(
        "dispatch",
        minijinja::context! { node => decision_context(&decision, 0) },
    );
    let parameter_type = if dispatch.ty == "Plural" {
        render_jsdoc_type(&TypeModel::NumberInput)
    } else {
        render_jsdoc_type(&TypeModel::from_source_name(&dispatch.ty))
    };
    crate::templates::render(
        "dispatch_function",
        minijinja::context! {
            parameter, parameter_type, body,
        },
    )
    .trim_end()
    .to_owned()
}

pub(super) fn text_expression(
    text: &IrText,
    options: &EcmaOptions,
    facts: &ExpressionFacts,
) -> String {
    text_expression_with_context(
        text,
        &ExpressionScope::default(),
        &BTreeMap::new(),
        options,
        facts,
    )
}

pub(super) fn text_expression_with_context(
    text: &IrText,
    context: &ExpressionScope,
    default_formatters: &BTreeMap<String, Vec<IrFormatter>>,
    options: &EcmaOptions,
    facts: &ExpressionFacts,
) -> String {
    let mut parts = Vec::new();
    let mut input = text.parts.iter().peekable();
    while let Some(part) = input.next() {
        let value = match part {
            IrTextPart::Text(raw) => {
                let mut literal = std::borrow::Cow::Borrowed(raw.as_str());
                while let Some(IrTextPart::Text(next)) = input.peek() {
                    literal.to_mut().push_str(next);
                    input.next();
                }
                string_literal(&literal)
            }
            IrTextPart::Placeholder(expression) => {
                expression_string(expression, context, default_formatters, options, facts)
            }
        };
        parts.push(value);
    }
    match parts.len() {
        0 => string_literal(""),
        1 => parts.pop().expect("single expression"),
        _ => ExpressionFragment::Concat.render(minijinja::context! { values => parts }),
    }
}

fn expression_string(
    expression: &IrExpression,
    context: &ExpressionScope,
    default_formatters: &BTreeMap<String, Vec<IrFormatter>>,
    options: &EcmaOptions,
    facts: &ExpressionFacts,
) -> String {
    let value = unformatted_expression_value(expression, context, options, facts);
    let formatters =
        if expression.formatters.is_empty() && expression.kind == IrExpressionKind::Reference {
            expression
                .path
                .first()
                .and_then(|name| default_formatters.get(name))
                .map_or(expression.formatters.as_slice(), Vec::as_slice)
        } else {
            expression.formatters.as_slice()
        };
    let (formatted, produces_string) = apply_formatters(value, formatters);
    if produces_string
        || facts.expression_has_string_result(expression, context.keys().map(String::as_str))
    {
        return formatted;
    }
    ExpressionFragment::StringCoercion.render(minijinja::context! { value => formatted })
}

pub(super) fn expression_value(
    expression: &IrExpression,
    context: &ExpressionScope,
    options: &EcmaOptions,
    facts: &ExpressionFacts,
) -> String {
    let value = unformatted_expression_value(expression, context, options, facts);
    apply_formatters(value, &expression.formatters).0
}

fn unformatted_expression_value(
    expression: &IrExpression,
    context: &ExpressionScope,
    options: &EcmaOptions,
    facts: &ExpressionFacts,
) -> String {
    assert!(
        !matches!(expression.kind, IrExpressionKind::InlineFunction { .. }),
        "inline dispatch must be lowered before rendering"
    );
    let Some((root, properties)) = expression.path.split_first() else {
        return string_literal("");
    };
    let called = expression.kind == IrExpressionKind::Call;
    let path = if called && properties.is_empty() && is_plural_intrinsic(root) {
        options.plural_function.clone()
    } else if facts.is_global_call(expression) {
        private_value_name(&expression.path.join("."))
    } else if let Some(ty) = context.get(root) {
        if properties.is_empty() && !called {
            context.binding(root)
        } else {
            let suffix = properties
                .iter()
                .map(|part| property_access(part))
                .collect::<String>();
            ExpressionFragment::FormLookup.render(minijinja::context! {
                form => facts.form_lookup(ty, properties), root => context.binding(root), suffix,
            })
        }
    } else {
        facts
            .global_variable_binding(&expression.path)
            .unwrap_or_else(|| context.path(&expression.path))
    };
    if !called {
        return path;
    }
    let arguments = expression
        .arguments
        .iter()
        .map(|argument| expression_value(argument, context, options, facts))
        .collect::<Vec<_>>();
    ExpressionFragment::Call.render(minijinja::context! { path, arguments })
}

pub(super) fn function_dispatch_body(
    parameters: &[IrFunctionParameter],
    branches: &[IrFunctionBranch],
    context: &ExpressionScope,
    default_formatters: &BTreeMap<String, Vec<IrFormatter>>,
    options: &EcmaOptions,
    facts: &ExpressionFacts,
) -> String {
    let parameter_names = super::names::function_parameter_names(
        parameters,
        branches,
        &options.plural_function,
        facts.reserved_bindings(),
    );
    let decision = linguini_codegen::function_dispatch_plan(
        parameters,
        branches,
        |index| {
            index.map_or_else(
                || "undefined".to_owned(),
                |index| {
                    let parameter = &parameters[index];
                    selector_expression(
                        &parameter_names[index],
                        parameter.ty == "Plural",
                        parameter.ty != "String",
                        options,
                    )
                },
            )
        },
        |text| text_expression_with_context(text, context, default_formatters, options, facts),
    );
    crate::templates::render(
        "dispatch",
        minijinja::context! { node => decision_context(&decision, 0) },
    )
}

fn decision_context(
    decision: &linguini_codegen::Decision<String, String>,
    depth: usize,
) -> minijinja::Value {
    use linguini_codegen::Decision;
    use minijinja::context;
    match decision {
        Decision::Return(value) => context! { kind => "return", value },
        Decision::Branch {
            selector,
            arms,
            fallback,
        } => {
            let arms: Vec<_> = arms.iter().map(|arm| context! { keys => &arm.keys, result => decision_context(&arm.result, depth + 1) }).collect();
            context! {
                kind => "branch", selector, arms,
                fallback => fallback.as_ref().map(|node| decision_context(node, depth + 1)),
                key_binding => format!("__lgl_key_{depth}"),
            }
        }
    }
}

fn selector_expression(value: &str, plural: bool, coerce: bool, options: &EcmaOptions) -> String {
    crate::templates::render(
        "selector",
        minijinja::context! {
            value, plural, coerce, plural_function => &options.plural_function,
        },
    )
    .trim_end()
    .to_owned()
}

fn apply_formatters(value: String, formatters: &[IrFormatter]) -> (String, bool) {
    let mut produces_string = false;
    let formatted = formatters.iter().fold(value, |current, formatter| {
        if matches!(formatter.kind(), IrFormatterKind::Unknown(_)) {
            return current;
        }
        produces_string = true;
        let name = super::formatters::formatter_binding(&linguini_codegen::FormatterRequest::new(
            formatter,
        ));
        crate::templates::render(
            "formatter_call",
            minijinja::context! { name, value => current },
        )
        .trim_end()
        .to_owned()
    });
    (formatted, produces_string)
}

#[cfg(test)]
mod tests {
    use super::{expression_string, expression_value, form_object, EcmaOptions, ExpressionScope};
    use linguini_ir::{lower_locale, IrExpression, IrExpressionKind, IrFormatter, IrFormatterKind};
    use linguini_syntax::{parse_locale, Span};
    use std::collections::BTreeMap;

    fn expression(kind: IrExpressionKind, path: &[&str]) -> IrExpression {
        IrExpression {
            kind,
            path: path.iter().map(|part| (*part).to_owned()).collect(),
            arguments: Vec::new(),
            formatters: Vec::new(),
            span: Span::new(0, 0),
        }
    }

    #[test]
    fn only_applied_string_formatters_remove_expression_coercion() {
        let context = ExpressionScope::default();
        let options = EcmaOptions::default();
        let unknown = IrFormatter::new(IrFormatterKind::Unknown("custom".to_owned()), Vec::new());
        for (kind, expected) in [
            (IrFormatterKind::Number, "formatNumber(value)"),
            (IrFormatterKind::Currency, "formatCurrency_code_USD(value)"),
            (IrFormatterKind::Date, "formatDate(value)"),
        ] {
            let arguments = if kind == IrFormatterKind::Currency {
                vec![linguini_ir::IrFormatterArgument {
                    name: "code".into(),
                    value: "USD".into(),
                }]
            } else {
                Vec::new()
            };
            let formatter = IrFormatter::new(kind, arguments);
            let mut value = expression(IrExpressionKind::Reference, &["value"]);
            let defaults = BTreeMap::from([("value".to_owned(), vec![formatter.clone()])]);
            assert_eq!(
                expression_string(&value, &context, &defaults, &options, &Default::default()),
                expected
            );
            value.formatters = vec![unknown.clone()];
            assert_eq!(
                expression_string(&value, &context, &defaults, &options, &Default::default()),
                "String(value)"
            );
            value.formatters = vec![unknown.clone(), formatter, unknown.clone()];
            assert_eq!(
                expression_string(&value, &context, &defaults, &options, &Default::default()),
                expected
            );
        }
    }

    #[test]
    fn zero_argument_global_call_differs_from_reference() {
        let context = ExpressionScope::default();
        let options = EcmaOptions::default();

        assert_eq!(
            expression_value(
                &expression(IrExpressionKind::Call, &["ready"]),
                &context,
                &options,
                &Default::default(),
            ),
            "ready()"
        );
        assert_eq!(
            expression_value(
                &expression(IrExpressionKind::Reference, &["ready"]),
                &context,
                &options,
                &Default::default(),
            ),
            "ready"
        );
    }

    #[test]
    fn canonical_plural_call_uses_configured_function() {
        let context = ExpressionScope::default();
        let options = EcmaOptions {
            plural_function: "selectPlural".to_owned(),
            ..EcmaOptions::default()
        };

        assert_eq!(
            expression_value(
                &expression(IrExpressionKind::Call, &["Plural"]),
                &context,
                &options,
                &Default::default(),
            ),
            "selectPlural()"
        );
        assert_eq!(
            expression_value(
                &expression(IrExpressionKind::Call, &["plural"]),
                &context,
                &options,
                &Default::default(),
            ),
            "plural()"
        );
    }

    #[test]
    fn zero_argument_form_calls_differ_from_form_references() {
        let context =
            ExpressionScope::from(BTreeMap::from([("item".to_owned(), "Item".to_owned())]));
        let options = EcmaOptions::default();

        assert_eq!(
            expression_value(
                &expression(IrExpressionKind::Call, &["item"]),
                &context,
                &options,
                &Default::default(),
            ),
            "__lgl_form_Item[item]()"
        );
        assert_eq!(
            expression_value(
                &expression(IrExpressionKind::Reference, &["item"]),
                &context,
                &options,
                &Default::default(),
            ),
            "item"
        );
        assert_eq!(
            expression_value(
                &expression(IrExpressionKind::Call, &["item", "label"]),
                &context,
                &options,
                &Default::default(),
            ),
            "__lgl_form_Item[item].label()"
        );
        assert_eq!(
            expression_value(
                &expression(IrExpressionKind::Reference, &["item", "label"]),
                &context,
                &options,
                &Default::default(),
            ),
            "__lgl_form_Item[item].label"
        );
    }

    #[test]
    fn unnamed_form_selector_does_not_shadow_custom_plural_helper() {
        let locale = lower_locale(
            &parse_locale(
                "impl Fruit { apple { form label(Plural) {\none => One\n_ => Other\n} } }\n",
            )
            .unwrap(),
        );
        let code = form_object(
            &linguini_ir::IrModule::default(),
            &locale.forms()[0].variants[0].entries,
            &EcmaOptions {
                plural_function: "value".into(),
                ..EcmaOptions::default()
            },
            &Default::default(),
        );
        let files = [crate::EcmaGeneratedFile {path: "form.js".into(), contents: format!("const value = input => input === 1 ? 'one' : 'other';\nexport const form = {code};")}];
        assert_eq!(
            crate::test_runtime::execute_project(
                &files,
                r#"
import assert from 'node:assert/strict';
const {form} = await import('./form.js');
assert.equal(form.label(1), 'One');
assert.equal(form.label(2), 'Other');
console.log('ok');
"#
            ),
            "ok"
        );
    }

    #[test]
    fn explicit_non_plural_form_selector_uses_string_dispatch() {
        let locale = lower_locale(
            &parse_locale(
                "impl Fruit {\n  apple {\n    form label(gender: Gender) {\n      male => He\n      _ => They\n    }\n  }\n}\n",
            )
            .expect("locale"),
        );
        let entries = &locale.forms()[0].variants[0].entries;

        let emitted = form_object(
            &linguini_ir::IrModule::default(),
            entries,
            &EcmaOptions::default(),
            &Default::default(),
        );

        assert!(emitted.contains("label: /** @type {(gender: Gender) => string} */ ((gender) => {"));
        assert!(emitted.contains("if (String(gender) === \"male\") return \"He\";"));
        assert!(!emitted.contains("selectBranch("));
        assert!(!emitted.contains("pluralEn(gender)"));
    }
    #[test]
    fn intrinsic_call_does_not_resolve_a_same_named_parameter_as_a_form() {
        let context = ExpressionScope::new([
            ("Plural".to_owned(), "Item".to_owned(), "operand".to_owned()),
            ("count".to_owned(), "Number".to_owned(), "count2".to_owned()),
        ]);
        let mut call = expression(IrExpressionKind::Call, &["Plural"]);
        call.arguments
            .push(expression(IrExpressionKind::Reference, &["count"]));
        let options = EcmaOptions {
            plural_function: "selectPlural".into(),
            ..Default::default()
        };
        assert_eq!(
            expression_value(&call, &context, &options, &Default::default()),
            "selectPlural(count2)"
        );
        assert_eq!(
            expression_value(
                &expression(IrExpressionKind::Reference, &["Plural"]),
                &context,
                &options,
                &Default::default()
            ),
            "operand"
        );
    }

    #[test]
    fn named_form_selector_avoids_the_classifier_and_preserves_parameter_references() {
        let locale = lower_locale(
            &parse_locale(
                "impl Fruit { apple { form label(value: Plural) {\n\
                 one => {value} / {value2}\n\
                 _ => {value} / {value2}\n\
                 } } }\n",
            )
            .unwrap(),
        );
        let code = form_object(
            &linguini_ir::IrModule::default(),
            &locale.forms()[0].variants[0].entries,
            &EcmaOptions {
                plural_function: "value".into(),
                ..Default::default()
            },
            &Default::default(),
        );
        let files = [crate::EcmaGeneratedFile {
            path: "form.js".into(),
            contents: format!(
                "const value2='Second';\n\
                 const calls=[];\n\
                 const value=input=>{{calls.push(input);return input===1?'one':'other';}};\n\
                 export const form={code};\n\
                 export {{calls}};"
            ),
        }];
        assert_eq!(
            crate::test_runtime::execute_project(
                &files,
                r#"
import assert from 'node:assert/strict';
const {form,calls}=await import('./form.js');
assert.equal(form.label(1),'1 / Second');
assert.equal(form.label(2),'2 / Second');
assert.deepEqual(calls,[1,2]);
console.log('verified');
"#
            ),
            "verified"
        );
    }
}

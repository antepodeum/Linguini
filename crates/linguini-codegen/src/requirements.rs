//! Shared IR requirements and generated-expression result facts.

use std::collections::{BTreeMap, BTreeSet};

use linguini_ir::{
    is_plural_intrinsic, IrExpression, IrExpressionKind, IrFormEntry, IrFormatter, IrFormatterKind,
    IrFunctionBranch, IrFunctionBranchValue, IrFunctionParameter, IrInlineFunctionInput, IrModule,
    IrText, IrTextPart, IrValue,
};

mod plural_demand;
pub use plural_demand::{plural_category_demand, PluralCategoryDemand};

/// String-valued operations in validated IR. Named/inline functions and callable form
/// branches return text; the plural intrinsic returns a category string. Raw references
/// are unproven here; use `StringResultFacts` for generated locale text variables.
pub fn expression_has_string_result(expression: &IrExpression) -> bool {
    matches!(
        expression.kind,
        IrExpressionKind::Call | IrExpressionKind::InlineFunction { .. }
    )
}

/// String results established by generated text declarations in a locale scope.
/// Raw parameters retain coercion, including parameters whose source type is `String`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StringResultFacts {
    text_variables: BTreeSet<String>,
}

impl StringResultFacts {
    /// Every locale variable is a generated text expression, even when it is not a literal.
    pub fn for_module(module: &IrModule) -> Self {
        Self {
            text_variables: module
                .variables()
                .iter()
                .map(|item| item.name.clone())
                .collect(),
        }
    }

    /// Query the resolved scope while conservatively respecting local binding shadowing.
    pub fn expression_has_string_result<'a>(
        &self,
        expression: &IrExpression,
        local_bindings: impl IntoIterator<Item = &'a str>,
    ) -> bool {
        if expression_has_string_result(expression) {
            return true;
        }
        let [name] = expression.path.as_slice() else {
            return false;
        };
        expression.kind == IrExpressionKind::Reference
            && expression.arguments.is_empty()
            && self.text_variables.contains(name)
            && !local_bindings.into_iter().any(|local| local == name)
    }
}

/// Semantic capabilities required by a schema and its effective locale implementation.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FormatterRequirements {
    /// Decimal-number formatting is used.
    pub number: bool,
    /// Currency formatting is used.
    pub currency: bool,
    /// Date formatting is used.
    pub date: bool,
}

impl FormatterRequirements {
    /// Whether any formatter is required.
    pub fn any(self) -> bool {
        self.number || self.currency || self.date
    }

    /// Whether decimal symbols and patterns are required for number or currency formatting.
    pub fn needs_number_data(self) -> bool {
        self.number || self.currency
    }

    fn record(&mut self, formatter: &IrFormatter) {
        match formatter.kind() {
            IrFormatterKind::Number => self.number = true,
            IrFormatterKind::Currency => self.currency = true,
            IrFormatterKind::Date => self.date = true,
            IrFormatterKind::Unknown(_) => {}
        }
    }
}

/// Whether any expression in this module contains an inline function.
pub fn module_uses_inline_functions(module: &IrModule) -> bool {
    module
        .variables()
        .iter()
        .any(|item| text_uses_inline(&item.value))
        || module
            .messages()
            .iter()
            .filter_map(|item| item.body.as_ref())
            .any(text_uses_inline)
        || module.forms().iter().any(|form| {
            form.variants
                .iter()
                .any(|variant| variant.entries.iter().any(form_entry_uses_inline))
        })
        || module
            .functions()
            .iter()
            .any(|function| function.branches.iter().any(function_branch_uses_inline))
}

/// Collects explicit formatters and automatic parameter formatters, following type aliases.
pub fn formatter_requirements(schema: &IrModule, locale: &IrModule) -> FormatterRequirements {
    let mut requirements = FormatterRequirements::default();
    for request in crate::formatter_requests(schema, locale) {
        requirements.record(request.formatter());
    }
    requirements
}

/// Whether emitting this schema/locale pair requires locale plural normalization.
pub fn plural_required(schema: &IrModule, locale: &IrModule) -> bool {
    locale
        .variables()
        .iter()
        .any(|variable| text_requires_plural(&variable.value, &BTreeMap::new()))
        || locale.messages().iter().any(|message| {
            let context = schema
                .messages()
                .iter()
                .find(|signature| signature.name == message.name)
                .map(|signature| {
                    signature
                        .parameters
                        .iter()
                        .map(|parameter| (parameter.name.clone(), parameter.ty.clone()))
                        .collect::<BTreeMap<_, _>>()
                })
                .unwrap_or_default();
            message
                .body
                .as_ref()
                .is_some_and(|body| text_requires_plural(body, &context))
        })
        || locale.forms().iter().any(|form| {
            form.variants
                .iter()
                .any(|variant| variant.entries.iter().any(form_entry_requires_plural))
        })
        || locale.functions().iter().any(|function| {
            function
                .parameters
                .iter()
                .any(|parameter| parameter.name.is_none() && parameter.ty == "Plural")
                || {
                    let context = parameter_context(&function.parameters);
                    function
                        .branches
                        .iter()
                        .any(|branch| function_branch_requires_plural(branch, &context))
                }
        })
}

fn parameter_context(parameters: &[IrFunctionParameter]) -> BTreeMap<String, String> {
    parameters
        .iter()
        .filter_map(|parameter| {
            parameter
                .name
                .as_ref()
                .map(|name| (name.clone(), parameter.ty.clone()))
        })
        .collect()
}

fn form_entry_requires_plural(entry: &IrFormEntry) -> bool {
    match entry {
        IrFormEntry::Attribute {
            parameters, value, ..
        } => {
            parameters.first().is_some_and(|parameter| {
                matches!(value, IrValue::Map(_)) && parameter.ty == "Plural"
            }) || value_requires_plural(value, &parameter_context(parameters))
        }
        // Form-level branches are always dispatched through the locale plural function.
        IrFormEntry::Branch(_) => true,
    }
}

fn value_requires_plural(value: &IrValue, context: &BTreeMap<String, String>) -> bool {
    match value {
        IrValue::Text(text) => text_requires_plural(text, context),
        IrValue::Map(branches) => branches
            .iter()
            .any(|branch| text_requires_plural(&branch.value, context)),
        IrValue::Object(entries) => entries.iter().any(form_entry_requires_plural),
    }
}

fn function_branch_requires_plural(
    branch: &IrFunctionBranch,
    context: &BTreeMap<String, String>,
) -> bool {
    match &branch.value {
        IrFunctionBranchValue::Text(text) => text_requires_plural(text, context),
        IrFunctionBranchValue::Dispatch(branches) => branches
            .iter()
            .any(|branch| function_branch_requires_plural(branch, context)),
    }
}

fn text_requires_plural(text: &IrText, context: &BTreeMap<String, String>) -> bool {
    text.parts.iter().any(|part| match part {
        IrTextPart::Text(_) => false,
        IrTextPart::Placeholder(expression) => expression_requires_plural(expression, context),
    })
}

fn expression_requires_plural(
    expression: &IrExpression,
    context: &BTreeMap<String, String>,
) -> bool {
    if expression
        .arguments
        .iter()
        .any(|argument| expression_requires_plural(argument, context))
    {
        return true;
    }
    if expression.kind == IrExpressionKind::Call
        && expression.path.len() == 1
        && is_plural_intrinsic(&expression.path[0])
    {
        return true;
    }
    let IrExpressionKind::InlineFunction { inputs, branches } = &expression.kind else {
        return false;
    };
    let mut branch_context = context.clone();
    for input in inputs {
        let value = match input {
            IrInlineFunctionInput::Binding { name, value, .. } => {
                if let Some(ty) = expression_type(value, context) {
                    branch_context.insert(name.clone(), ty);
                }
                value
            }
            IrInlineFunctionInput::Selector { value, .. } => {
                if expression_type(value, context).as_deref() == Some("Plural")
                    && !is_plural_intrinsic_call(value)
                {
                    return true;
                }
                value
            }
        };
        if expression_requires_plural(value, context) {
            return true;
        }
    }
    branches
        .iter()
        .any(|branch| function_branch_requires_plural(branch, &branch_context))
}

fn is_plural_intrinsic_call(expression: &IrExpression) -> bool {
    expression.kind == IrExpressionKind::Call
        && expression.path.len() == 1
        && is_plural_intrinsic(&expression.path[0])
}

/// A direct argument read, with no property access, nested call, or formatting.
pub fn direct_plural_input(expression: &IrExpression) -> Option<&str> {
    if !is_plural_intrinsic_call(expression) {
        return None;
    }
    direct_input(expression)
}

pub(crate) fn direct_input(expression: &IrExpression) -> Option<&str> {
    let [argument] = expression.arguments.as_slice() else {
        return None;
    };
    let [name] = argument.path.as_slice() else {
        return None;
    };
    (argument.kind == IrExpressionKind::Reference && argument.formatters.is_empty()).then_some(name)
}

/// Collect repeated classifications within one straight-line text expression.
/// The backend must still preserve observable conversions of non-primitive inputs.
pub fn repeated_plural_inputs(text: &IrText) -> BTreeSet<&str> {
    let mut seen = BTreeSet::new();
    let mut repeated = BTreeSet::new();
    visit_eager_calls(text, |expression| {
        if let Some(name) = direct_plural_input(expression) {
            if !seen.insert(name) {
                repeated.insert(name);
            }
        }
    });
    repeated
}

/// Inline inputs run in the caller, but branch bodies have their own scope.
pub(crate) fn visit_eager_calls<'a>(text: &'a IrText, mut call: impl FnMut(&'a IrExpression)) {
    fn visit<'a>(expression: &'a IrExpression, call: &mut impl FnMut(&'a IrExpression)) {
        for argument in &expression.arguments {
            visit(argument, call);
        }
        match &expression.kind {
            IrExpressionKind::Reference => {}
            IrExpressionKind::Call => call(expression),
            IrExpressionKind::InlineFunction { inputs, .. } => {
                for input in inputs {
                    let (IrInlineFunctionInput::Selector { value, .. }
                    | IrInlineFunctionInput::Binding { value, .. }) = input;
                    visit(value, call);
                }
            }
        }
    }
    for part in &text.parts {
        if let IrTextPart::Placeholder(expression) = part {
            visit(expression, &mut call);
        }
    }
}

fn expression_type(
    expression: &IrExpression,
    context: &BTreeMap<String, String>,
) -> Option<String> {
    crate::expression_value_type(expression, context)
}

fn form_entry_uses_inline(entry: &IrFormEntry) -> bool {
    match entry {
        IrFormEntry::Attribute { value, .. } => value_uses_inline(value),
        IrFormEntry::Branch(branch) => text_uses_inline(&branch.value),
    }
}

fn value_uses_inline(value: &IrValue) -> bool {
    match value {
        IrValue::Text(text) => text_uses_inline(text),
        IrValue::Map(branches) => branches
            .iter()
            .any(|branch| text_uses_inline(&branch.value)),
        IrValue::Object(entries) => entries.iter().any(form_entry_uses_inline),
    }
}

fn function_branch_uses_inline(branch: &IrFunctionBranch) -> bool {
    match &branch.value {
        IrFunctionBranchValue::Text(text) => text_uses_inline(text),
        IrFunctionBranchValue::Dispatch(branches) => {
            branches.iter().any(function_branch_uses_inline)
        }
    }
}

fn text_uses_inline(text: &IrText) -> bool {
    text.parts.iter().any(|part| match part {
        IrTextPart::Text(_) => false,
        IrTextPart::Placeholder(expression) => expression_uses_inline(expression),
    })
}

fn expression_uses_inline(expression: &IrExpression) -> bool {
    matches!(&expression.kind, IrExpressionKind::InlineFunction { .. })
        || expression.arguments.iter().any(expression_uses_inline)
        || match &expression.kind {
            IrExpressionKind::InlineFunction { inputs, branches } => {
                inputs.iter().any(|input| {
                    let value = match input {
                        IrInlineFunctionInput::Binding { value, .. }
                        | IrInlineFunctionInput::Selector { value, .. } => value,
                    };
                    expression_uses_inline(value)
                }) || branches.iter().any(function_branch_uses_inline)
            }
            IrExpressionKind::Reference | IrExpressionKind::Call => false,
        }
}

#[cfg(test)]
mod string_result_tests {
    use super::*;
    use linguini_syntax::{parse_locale, Span};

    #[test]
    fn generated_text_facts_respect_scope_and_reference_shape() {
        let module = linguini_ir::lower_locale(
            &parse_locale("let product = Brand\nlet alias = {product}\n").unwrap(),
        );
        let facts = StringResultFacts::for_module(&module);
        let mut expression = IrExpression {
            kind: IrExpressionKind::Reference,
            path: vec!["alias".into()],
            arguments: Vec::new(),
            formatters: Vec::new(),
            span: Span::new(0, 0),
        };
        assert!(facts.expression_has_string_result(&expression, []));
        assert!(!facts.expression_has_string_result(&expression, ["alias"]));
        assert!(facts.expression_has_string_result(&expression, ["value"]));
        expression.path = vec!["product".into()];
        assert!(facts.expression_has_string_result(&expression, []));
        expression.path.push("length".into());
        assert!(!facts.expression_has_string_result(&expression, []));
        expression.path = vec!["value".into()];
        assert!(!facts.expression_has_string_result(&expression, []));
        expression.kind = IrExpressionKind::Call;
        assert!(facts.expression_has_string_result(&expression, []));
    }
}

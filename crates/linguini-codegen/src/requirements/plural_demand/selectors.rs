//! Track explicit classifications used only as selectors, including lowered inline calls.

use super::*;
use linguini_ir::IrFunction;

pub(super) struct SelectorUses<'a> {
    functions: BTreeMap<&'a str, &'a IrFunction>,
    forwarded: BTreeMap<&'a str, BTreeSet<usize>>,
}

impl<'a> SelectorUses<'a> {
    pub(super) fn new(locale: &'a IrModule) -> Self {
        Self {
            functions: locale
                .functions()
                .iter()
                .map(|f| (f.name.as_str(), f))
                .collect(),
            forwarded: BTreeMap::new(),
        }
    }

    pub(super) fn observes_category(&self, function: &IrFunction, index: usize) -> bool {
        function.parameters[index].ty == "Plural"
            || self
                .forwarded
                .get(function.name.as_str())
                .is_some_and(|indices| indices.contains(&index))
    }

    pub(super) fn branches_expose_category(&mut self, branches: &[IrFunctionBranch]) -> bool {
        branches.iter().any(|branch| match &branch.value {
            IrFunctionBranchValue::Text(text) => self.text_exposes_category(text),
            IrFunctionBranchValue::Dispatch(children) => self.branches_expose_category(children),
        })
    }

    pub(super) fn text_exposes_category(&mut self, text: &IrText) -> bool {
        text.parts.iter().any(|part| match part {
            IrTextPart::Text(_) => false,
            IrTextPart::Placeholder(expression) => self.expression_exposes_category(expression),
        })
    }

    fn expression_exposes_category(&mut self, expression: &IrExpression) -> bool {
        if is_plural_intrinsic_call(expression) {
            return true;
        }
        for (index, argument) in expression.arguments.iter().enumerate() {
            if !is_plural_intrinsic_call(argument) {
                if self.expression_exposes_category(argument) {
                    return true;
                }
                continue;
            }
            // Only an unnamed selector has no way to return or pass on the
            // category. Payloads, form lookups and unknown calls stay observable.
            if expression.kind != IrExpressionKind::Call || !argument.formatters.is_empty() {
                return true;
            }
            let function = match expression.path.as_slice() {
                [name] => self.functions.get(name.as_str()),
                path => self.functions.get(path.join(".").as_str()),
            };
            let Some(&function) = function else {
                return true;
            };
            if function
                .parameters
                .get(index)
                .is_none_or(|parameter| parameter.name.is_some())
            {
                return true;
            }
            self.forwarded
                .entry(&function.name)
                .or_default()
                .insert(index);
            if argument
                .arguments
                .iter()
                .any(|value| self.expression_exposes_category(value))
            {
                return true;
            }
        }
        false
    }
}

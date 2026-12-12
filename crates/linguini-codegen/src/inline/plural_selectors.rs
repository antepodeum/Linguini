//! Expose repeated classifications to the caller before slicing locale dependencies.

use super::plural_call;
use crate::requirements::{direct_input, visit_eager_calls};
use linguini_core::PLURAL_TYPE_NAME;
use linguini_ir::{IrExpression, IrExpressionKind, IrModule};
use std::collections::{BTreeMap, BTreeSet};

/// A sole, unnamed selector evaluates immediately and cannot expose the raw input.
/// With more arguments, moving conversion could reorder a throw or force a lazy branch.
pub(super) fn selected(module: &IrModule) -> BTreeSet<&str> {
    let candidates = module
        .functions()
        .iter()
        .filter_map(|function| {
            let [parameter] = function.parameters.as_slice() else {
                return None;
            };
            (parameter.name.is_none() && parameter.ty == PLURAL_TYPE_NAME)
                .then_some(function.name.as_str())
        })
        .collect::<BTreeSet<_>>();
    if candidates.is_empty() {
        return candidates;
    }
    let mut selected = BTreeSet::new();
    for message in module.messages() {
        let Some(text) = &message.body else { continue };
        let mut previous = BTreeMap::new();
        visit_eager_calls(text, |call| {
            let function = candidates.get(call.path.join(".").as_str()).copied();
            if function.is_none() && !plural_call(call) {
                return;
            }
            if let Some(function) = function {
                if matches!(call.arguments.as_slice(), [value] if already_classified(value)) {
                    selected.insert(function);
                    return;
                }
            }
            if let Some(name) = direct_input(call) {
                if let Some(first) = previous.insert(name, function) {
                    selected.extend(first);
                    selected.extend(function);
                }
            }
        });
    }
    selected
}

fn already_classified(value: &IrExpression) -> bool {
    plural_call(value) && value.formatters.is_empty()
}

/// Rewrite every caller, including functions and forms that can share this declaration.
pub(super) fn classify(selected: &BTreeSet<&str>, call: &mut IrExpression) {
    let [argument] = call.arguments.as_mut_slice() else {
        return;
    };
    if already_classified(argument) || !selected.contains(call.path.join(".").as_str()) {
        return;
    }
    let selector = IrExpression {
        kind: IrExpressionKind::Call,
        path: vec![PLURAL_TYPE_NAME.to_owned()],
        arguments: vec![],
        formatters: vec![],
        span: argument.span,
    };
    let input = std::mem::replace(argument, selector);
    argument.arguments.push(input);
}

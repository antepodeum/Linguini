//! Source parameter types and their private ECMAScript bindings share one lexical scope.

use std::cell::Cell;
use std::collections::BTreeMap;

use crate::templates::plural_reuse;
use linguini_ir::{IrExpression, IrText};

use super::names::{
    allocate_parameter_name, property_access, public_value_name, safe_identifier, text_names,
};

#[derive(Default)]
pub(super) struct ExpressionScope {
    types: BTreeMap<String, String>,
    bindings: BTreeMap<String, String>,
    plurals: BTreeMap<String, PluralBinding>,
    pub(super) arguments: BTreeMap<usize, BTreeMap<usize, String>>,
}

struct PluralBinding {
    category: String,
    reusable: String,
    emitted: Cell<bool>,
}

impl From<BTreeMap<String, String>> for ExpressionScope {
    fn from(types: BTreeMap<String, String>) -> Self {
        Self {
            types,
            ..Self::default()
        }
    }
}

impl ExpressionScope {
    pub(super) fn new(values: impl IntoIterator<Item = (String, String, String)>) -> Self {
        let mut scope = Self::default();
        for (source, ty, binding) in values {
            scope.types.insert(source.clone(), ty);
            scope.bindings.insert(source, binding);
        }
        scope
    }

    pub(super) fn get(&self, name: &str) -> Option<&String> {
        self.types.get(name)
    }

    pub(super) fn plan_plural_bindings(
        &mut self,
        message: &str,
        text: &IrText,
        options: &super::EcmaOptions,
        facts: &super::facts::ExpressionFacts,
    ) -> String {
        let classifier = &options.plural_function;
        let inputs = linguini_codegen::repeated_plural_inputs(text);
        let plan = facts.selectors.get(message);
        if inputs.is_empty() && plan.is_none() {
            return String::new();
        }
        let mut used = self.bindings.values().cloned().collect();
        text_names(text, &mut used);
        used.insert(classifier.to_owned());
        used.extend(facts.reserved_bindings().iter().cloned());
        let mut declarations = Vec::new();
        if let Some(plan) = plan {
            let (part, _) = plan.positions()[0];
            let linguini_ir::IrTextPart::Placeholder(call) = &text.parts[part] else {
                unreachable!("only a call can dispatch on a selector")
            };
            // Read properties before the first conversion. A later call can still
            // observe a different key or throw, so only substitute this call's reads.
            for (index, argument) in call.arguments.iter().enumerate().skip(1) {
                if argument.path.len() < 2 {
                    continue;
                }
                let name = super::names::property_binding_name(&argument.path, &mut used);
                let value = super::expr::expression_value(argument, self, options, facts);
                declarations.push(plural_reuse::read(&name, &value));
                self.arguments.entry(part).or_default().insert(index, name);
            }
            let input = self.binding(plan.input());
            let selector = allocate_parameter_name(&format!("{input}Selector"), &mut used);
            declarations.push(plural_reuse::selector(&selector, &input, classifier));
            for &(part, index) in plan.positions() {
                self.arguments
                    .entry(part)
                    .or_default()
                    .insert(index, selector.clone());
            }
        }
        for name in inputs {
            let Some(parameter) = self.bindings.get(name) else {
                continue;
            };
            let category = allocate_parameter_name(&format!("{parameter}Category"), &mut used);
            let reusable = allocate_parameter_name(&format!("{parameter}IsPrimitive"), &mut used);
            declarations.push(plural_reuse::bindings(parameter, &reusable, &category));
            self.plurals.insert(
                name.to_owned(),
                PluralBinding {
                    category,
                    reusable,
                    emitted: Cell::new(false),
                },
            );
        }
        declarations.join("\n")
    }

    /// Arguments and concatenated parts are emitted in evaluation order. Assign at the
    /// original first call, after any earlier property access or coercion that might throw.
    pub(super) fn plural_call(&self, expression: &IrExpression, call: String) -> String {
        let Some(binding) = linguini_codegen::direct_plural_input(expression)
            .and_then(|name| self.plurals.get(name))
        else {
            return call;
        };
        if binding.emitted.replace(true) {
            plural_reuse::later(&binding.reusable, &binding.category, &call)
        } else {
            plural_reuse::first(&binding.category, &call)
        }
    }

    pub(super) fn keys(&self) -> impl Iterator<Item = &String> {
        self.types.keys()
    }

    pub(super) fn binding(&self, name: &str) -> String {
        self.bindings
            .get(name)
            .cloned()
            .unwrap_or_else(|| safe_identifier(name))
    }

    pub(super) fn path(&self, path: &[String]) -> String {
        let Some((root, properties)) = path.split_first() else {
            return String::new();
        };
        let mut output = self.bindings.get(root).cloned().unwrap_or_else(|| {
            if self.types.contains_key(root) {
                safe_identifier(root)
            } else {
                public_value_name(root)
            }
        });
        for property in properties {
            output.push_str(&property_access(property));
        }
        output
    }
}

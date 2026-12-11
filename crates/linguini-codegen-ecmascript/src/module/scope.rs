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

    pub(super) fn plan_plural_bindings(&mut self, text: &IrText, classifier: &str) -> String {
        let inputs = linguini_codegen::repeated_plural_inputs(text);
        if inputs.is_empty() {
            return String::new();
        }
        let mut used = self.bindings.values().cloned().collect();
        text_names(text, &mut used);
        used.insert(classifier.to_owned());
        let mut declarations = Vec::new();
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

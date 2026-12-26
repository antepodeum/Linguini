//! Shared TypeScript call signatures for generated messages.
//!
//! A schema message has one source-level parameter list, but the bundler API accepts both the
//! historical positional form and a named object form.  Keeping the derivation here means the
//! runtime emitter, declaration emitter, and nested message object all render exactly the same
//! contract.

use crate::templates::signature;
use linguini_ir::IrMessage;
use std::collections::{btree_map::Entry, BTreeMap, BTreeSet};

use super::names::{
    argument_keys_binding_name, emit_docs_with_tags, property_access, property_key,
    safe_identifier, JsDocTag,
};
use super::type_model::{render_jsdoc_type, render_typescript_type, TypeModel};

const IMPLEMENTATION_ARGS: &str = "__lgl_args";

/// The source property and generated binding for one message parameter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct MessageCallParameter {
    source_name: String,
    binding: String,
    ty: TypeModel,
}

impl MessageCallParameter {
    /// The TypeScript object-property spelling for the original source name.
    pub(crate) fn property_key(&self) -> String {
        property_key(&self.source_name)
    }
}

/// A named call reads its keys in schema order, independently of parameter types.
/// Physical leaves own their declarations and never share bindings across files.
#[derive(Default)]
pub(super) struct ArgumentKeyBindings<'a>(BTreeMap<Vec<&'a str>, ArgumentKeyBinding<'a>>);

struct ArgumentKeyBinding<'a> {
    owner: &'a str,
    name: String,
}

fn argument_keys(message: &IrMessage) -> Vec<&str> {
    message.parameters.iter().map(|p| p.name.as_str()).collect()
}

impl<'a> ArgumentKeyBindings<'a> {
    pub(super) fn register(&mut self, message: &'a IrMessage) {
        if message.parameters.is_empty() {
            return;
        }
        match self.0.entry(argument_keys(message)) {
            Entry::Vacant(entry) => {
                entry.insert(ArgumentKeyBinding {
                    owner: &message.name,
                    name: argument_keys_binding_name(&message.name),
                });
            }
            Entry::Occupied(mut entry) => {
                if let Some(shared) = super::names::shared_argument_keys_binding_name(entry.key()) {
                    entry.get_mut().name = shared;
                }
            }
        }
    }

    pub(super) fn bind(
        &self,
        message: &IrMessage,
        signature: &mut MessageCallSignature,
        output: &mut String,
    ) {
        if !signature.is_parameterized() {
            return;
        }
        let binding = &self.0[&argument_keys(message)];
        signature.keys_binding.clone_from(&binding.name);
        if message.name == binding.owner {
            output.push_str(&signature.argument_keys_declaration());
        }
    }
}

/// A normalized call contract for one schema message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct MessageCallSignature {
    parameters: Vec<MessageCallParameter>,
    keys_binding: String,
}

impl MessageCallSignature {
    pub(crate) fn from_message(message: &IrMessage) -> Self {
        Self {
            keys_binding: argument_keys_binding_name(&message.name),
            parameters: message
                .parameters
                .iter()
                .map(|parameter| MessageCallParameter {
                    source_name: parameter.name.clone(),
                    binding: safe_identifier(&parameter.name),
                    ty: TypeModel::from_source_name(&parameter.ty),
                })
                .collect(),
        }
    }

    pub(crate) fn avoid_reserved_bindings(
        mut self,
        reserved: &BTreeSet<String>,
        plural_function: &str,
    ) -> Self {
        let mut used = reserved.clone();
        used.insert(plural_function.to_owned());
        used.extend(
            self.parameters
                .iter()
                .map(|parameter| parameter.binding.clone()),
        );
        for parameter in &mut self.parameters {
            if reserved.contains(&parameter.binding) || parameter.binding == plural_function {
                parameter.binding =
                    super::names::allocate_parameter_name(&parameter.binding, &mut used);
            }
        }
        self
    }

    pub(crate) fn is_parameterized(&self) -> bool {
        !self.parameters.is_empty()
    }

    /// Positional call parameters, for example `count: number, date: globalThis.Date | number | string`.
    pub(crate) fn positional_params(&self) -> String {
        signature::positional(self.parameter_types())
    }

    /// Required named-object argument type, preserving source property names.
    pub(crate) fn named_object_type(&self) -> String {
        signature::named(self.parameter_types())
    }

    /// The implementation rest parameter accepted by the generated runtime leaf.
    ///
    /// Tuple labels deliberately use generated bindings while the object branch uses source
    /// property keys.  This gives the implementation one type-safe input shape while keeping
    /// expression references valid for reserved and punctuation-bearing source names.
    pub(crate) fn implementation_rest_params(&self) -> String {
        signature::rest(IMPLEMENTATION_ARGS)
    }

    pub(crate) fn parameter_bindings(&self) -> Vec<String> {
        self.parameters
            .iter()
            .map(|parameter| parameter.binding.clone())
            .collect()
    }

    /// Emit the one normalization/destructure statement used by implementations.
    pub(crate) fn normalized_bindings_statement(&self) -> String {
        let bindings = self
            .parameters
            .iter()
            .map(|parameter| &parameter.binding)
            .collect::<Vec<_>>();
        crate::templates::render(
            "module/normalization",
            minijinja::context! {
                bindings, keys_binding => &self.keys_binding, arguments => IMPLEMENTATION_ARGS,
                tuple => signature::tuple(self.parameter_types()),
            },
        )
        .trim_end()
        .to_owned()
    }

    /// Read native function arguments directly, preserving named-property evaluation order.
    pub(crate) fn direct_bindings_statement(&self) -> String {
        let parameters = self
            .parameters
            .iter()
            .map(|parameter| {
                minijinja::context! {
                    binding => &parameter.binding,
                    access => property_access(&parameter.source_name),
                    ty => render_jsdoc_type(&parameter.ty),
                }
            })
            .collect::<Vec<_>>();
        crate::templates::render(
            "module/normalization",
            minijinja::context! { direct => true, parameters, keys_binding => &self.keys_binding },
        )
        .trim_end()
        .to_owned()
    }

    /// Static source keys belong to module initialization, never to a message call.
    pub(crate) fn argument_keys_declaration(&self) -> String {
        let keys = self
            .parameters
            .iter()
            .map(|parameter| &parameter.source_name)
            .collect::<Vec<_>>();
        crate::templates::render(
            "module/normalization",
            minijinja::context! { declaration => true, keys, keys_binding => &self.keys_binding },
        )
    }

    /// The public callable value type used by locale and nested message objects.
    pub(crate) fn callable_type(&self) -> String {
        self.render_callable(signature::callable_declaration)
    }

    pub(crate) fn javascript_callable_type(&self) -> String {
        self.render_callable(signature::callable_jsdoc)
    }

    fn render_callable(&self, render: fn(minijinja::Value) -> String) -> String {
        if self.is_parameterized() {
            render(self.parameter_types())
        } else {
            render_typescript_type(&TypeModel::String)
        }
    }

    fn parameter_types(&self) -> minijinja::Value {
        self.parameters
            .iter()
            .map(|parameter| {
                minijinja::context! {
                    binding => &parameter.binding, property => parameter.property_key(),
                    ty => render_typescript_type(&parameter.ty),
                }
            })
            .collect()
    }

    fn positional_doc_tags(&self) -> Vec<JsDocTag> {
        self.parameters
            .iter()
            .map(|parameter| JsDocTag::Param {
                name: parameter.binding.clone(),
                ty: render_jsdoc_type(&parameter.ty),
            })
            .chain(std::iter::once(JsDocTag::Returns {
                ty: "string".to_owned(),
            }))
            .collect()
    }

    fn named_doc_tags(&self) -> Vec<JsDocTag> {
        vec![
            JsDocTag::Param {
                name: "args".to_owned(),
                ty: self.named_object_type(),
            },
            JsDocTag::Returns {
                ty: "string".to_owned(),
            },
        ]
    }

    /// Render both public overload declarations for a top-level message.
    pub(crate) fn overload_declarations(
        &self,
        name: &str,
        docs: &[String],
        exported: bool,
    ) -> String {
        if !self.is_parameterized() {
            let mut output = String::new();
            super::names::emit_docs(docs, "", &mut output);
            output.push_str(&crate::templates::render(
                "declarations/constant",
                minijinja::context! { name, exported, ty => "string", blank_line => exported },
            ));
            return output;
        }

        let mut output = String::new();
        emit_docs_with_tags(docs, &self.positional_doc_tags(), "", &mut output);
        output.push_str(&crate::templates::render("declarations/function", minijinja::context! { name, exported, parameters => self.positional_params(), blank_line => false }));
        emit_docs_with_tags(docs, &self.named_doc_tags(), "", &mut output);
        output.push_str(&crate::templates::render("declarations/function", minijinja::context! { name, exported, parameters => signature::named_argument(self.parameter_types()), blank_line => exported }));
        output
    }

    /// Render checked-JavaScript overloads plus the implementation contract.
    pub(crate) fn javascript_implementation_docs(&self, docs: &[String]) -> String {
        if !self.is_parameterized() {
            let mut output = String::new();
            super::names::emit_docs(docs, "", &mut output);
            return output;
        }

        let mut positional = vec![JsDocTag::Overload];
        positional.extend(self.positional_doc_tags());
        let mut named = vec![JsDocTag::Overload];
        named.extend(self.named_doc_tags());
        let implementation = vec![JsDocTag::Returns {
            ty: "string".to_owned(),
        }];

        let mut output = String::new();
        emit_docs_with_tags(docs, &positional, "", &mut output);
        emit_docs_with_tags(docs, &named, "", &mut output);
        emit_docs_with_tags(&[], &implementation, "", &mut output);
        output
    }

    /// Render a callable type with docs on each call signature when embedded in an object type.
    pub(crate) fn callable_type_with_docs(&self, docs: &[String], indent: &str) -> String {
        if !self.is_parameterized() {
            return self.callable_type();
        }
        let child_indent = format!("{indent}  ");
        let overloads = [
            (self.positional_doc_tags(), self.positional_params()),
            (
                self.named_doc_tags(),
                signature::named_argument(self.parameter_types()),
            ),
        ]
        .into_iter()
        .map(|(tags, parameters)| {
            let mut documentation = String::new();
            emit_docs_with_tags(docs, &tags, &child_indent, &mut documentation);
            minijinja::context! { docs => documentation, parameters }
        })
        .collect::<Vec<_>>();
        crate::templates::render(
            "declarations/callable",
            minijinja::context! { indent, overloads },
        )
    }
}

#[cfg(test)]
mod tests {
    use super::MessageCallSignature;
    use linguini_ir::{IrMessage, IrParameter};

    fn message(parameters: &[(&str, &str)]) -> IrMessage {
        IrMessage {
            name: "message".to_owned(),
            docs: vec!["A message".to_owned()],
            parameters: parameters
                .iter()
                .map(|(name, ty)| IrParameter {
                    name: (*name).to_owned(),
                    ty: (*ty).to_owned(),
                })
                .collect(),
            body: None,
        }
    }

    #[test]
    fn parameterless_messages_remain_values() {
        let signature = MessageCallSignature::from_message(&message(&[]));
        assert_eq!(signature.callable_type(), "string");
        assert_eq!(signature.positional_params(), "");
        assert_eq!(
            signature.overload_declarations("message", &[], true),
            "export declare const message: string;\n\n"
        );
    }

    #[test]
    fn one_parameter_has_positional_and_named_shapes() {
        let signature = MessageCallSignature::from_message(&message(&[("count", "Number")]));
        assert_eq!(
            signature.positional_params(),
            "count: number | bigint | string"
        );
        assert_eq!(
            signature.named_object_type(),
            "{ count: number | bigint | string }"
        );
        assert_eq!(signature.implementation_rest_params(), "...__lgl_args");
        assert_eq!(
            signature.normalized_bindings_statement(),
            "const [count] = /** @type {[count: number | bigint | string]} */ (normalizeMessageArgs(__lgl_args, __lgl_keys_message));"
        );
        assert_eq!(
            signature.callable_type(),
            "{ (count: number | bigint | string): string; (args: { count: number | bigint | string }): string; }"
        );
        assert_eq!(
            signature.javascript_callable_type(),
            "((count: number | bigint | string) => string) & ((args: { count: number | bigint | string }) => string)"
        );
    }

    #[test]
    fn multiple_parameters_keep_order_and_required_properties() {
        let signature =
            MessageCallSignature::from_message(&message(&[("first", "String"), ("when", "Date")]));
        assert_eq!(
            signature.positional_params(),
            "first: string, when: globalThis.Date | number | string"
        );
        assert_eq!(
            signature.named_object_type(),
            "{ first: string; when: globalThis.Date | number | string }"
        );
        assert_eq!(signature.parameter_bindings(), vec!["first", "when"]);
    }

    #[test]
    fn reserved_and_punctuation_names_are_collision_safe() {
        let signature = MessageCallSignature::from_message(&message(&[
            ("default", "String"),
            ("__lgl_args", "String"),
            ("display-name", "String"),
            ("__proto__", "String"),
        ]));
        assert_eq!(
            signature.parameter_bindings(),
            vec![
                "__lgl_name_64656661756C74",
                "__lgl_name_5F5F6C676C5F61726773",
                "__lgl_name_646973706C61792D6E616D65",
                "__proto__",
            ]
        );
        assert_eq!(
            signature.named_object_type(),
            "{ \"default\": string; __lgl_args: string; \"display-name\": string; [\"__proto__\"]: string }"
        );
        assert!(signature
            .implementation_rest_params()
            .starts_with("...__lgl_args"));
    }

    #[test]
    fn overload_docs_are_preserved_on_both_signatures() {
        let signature = MessageCallSignature::from_message(&message(&[("count", "Number")]));
        let declarations =
            signature.overload_declarations("message", &["A message".to_owned()], true);
        assert_eq!(declarations.matches(" * A message").count(), 2);
        assert!(declarations.contains(" * @param {number | bigint | string} count"));
        assert!(declarations.contains(" * @param {{ count: number | bigint | string }} args"));
        assert_eq!(declarations.matches(" * @returns {string}").count(), 2);
        assert!(declarations
            .contains("export declare function message(count: number | bigint | string): string;"));
        assert!(declarations.contains(
            "export declare function message(args: { count: number | bigint | string }): string;"
        ));
        let implementation = signature.javascript_implementation_docs(&["A message".to_owned()]);
        assert_eq!(implementation.matches(" * A message").count(), 2);
        assert_eq!(implementation.matches(" * @overload").count(), 2);
        assert_eq!(implementation.matches("@returns {string}").count(), 3);
        assert!(implementation.contains(" * @param {number | bigint | string} count"));
        assert!(implementation.contains(" * @param {{ count: number | bigint | string }} args"));
    }

    #[test]
    fn generated_doc_tags_escape_hostile_source_parameter_names() {
        let signature = MessageCallSignature::from_message(&message(&[("*/", "String")]));
        let declarations =
            signature.overload_declarations("message", &["Safe prose".to_owned()], true);

        assert!(declarations.contains("@param {string} __lgl_name_2A2F"));
        assert!(declarations.contains("@param {{ \"* /\": string }} args"));
        assert_eq!(declarations.matches("* /\": string }} args").count(), 1);
    }
}

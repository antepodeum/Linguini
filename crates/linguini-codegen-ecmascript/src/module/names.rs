use crate::ecmascript::is_identifier_text;
use std::collections::BTreeSet;

use linguini_ir::{
    IrExpression, IrExpressionKind, IrFunctionBranchValue, IrInlineFunctionInput, IrTextPart,
};

mod compiler;

/// Stable readable names for source selectors declared by type instead of by name.
pub(super) fn function_parameter_names(
    parameters: &[linguini_ir::IrFunctionParameter],
    branches: &[linguini_ir::IrFunctionBranch],
    plural_function: &str,
    reserved: &BTreeSet<String>,
) -> Vec<String> {
    let mut used = parameters
        .iter()
        .filter_map(|parameter| parameter.name.as_deref().map(safe_identifier))
        .collect::<BTreeSet<_>>();
    used.insert(plural_function.to_owned());
    used.extend(reserved.iter().cloned());
    branch_names(branches, &mut used);
    parameters
        .iter()
        .map(|parameter| {
            if let Some(name) = &parameter.name {
                let base = safe_identifier(name);
                return if reserved.contains(&base) || base == plural_function {
                    allocate_parameter_name(&base, &mut used)
                } else {
                    base
                };
            }
            let ty = parameter.ty.rsplit('.').next().unwrap_or(&parameter.ty);
            let mut chars = ty.chars();
            let base = safe_identifier(
                &chars
                    .next()
                    .map(|first| first.to_lowercase().collect::<String>() + chars.as_str())
                    .unwrap_or_else(|| "value".to_owned()),
            );
            allocate_parameter_name(&base, &mut used)
        })
        .collect()
}

/// Keep the usual map selector readable while avoiding referenced globals and the classifier.
pub(super) fn form_parameter_name(
    parameter: &linguini_ir::IrFunctionParameter,
    branches: &[linguini_ir::IrBranch],
    plural_function: &str,
    reserved: &BTreeSet<String>,
) -> String {
    let mut used = BTreeSet::from([plural_function.to_owned()]);
    used.extend(reserved.iter().cloned());
    for branch in branches {
        text_names(&branch.value, &mut used);
    }
    if let Some(name) = &parameter.name {
        let base = safe_identifier(name);
        if !reserved.contains(&base) && base != plural_function {
            return base;
        }
        allocate_parameter_name(&base, &mut used)
    } else {
        allocate_parameter_name("value", &mut used)
    }
}

/// Preserve the source path in temporaries used to stage property reads.
pub(super) fn property_binding_name(path: &[String], used: &mut BTreeSet<String>) -> String {
    let mut base = path[0].clone();
    for property in &path[1..] {
        let mut chars = property.chars();
        if let Some(first) = chars.next() {
            base.extend(first.to_uppercase());
            base.push_str(chars.as_str());
        }
    }
    allocate_parameter_name(&safe_identifier(&base), used)
}

pub(super) fn allocate_parameter_name(base: &str, used: &mut BTreeSet<String>) -> String {
    let mut name = base.to_owned();
    let mut suffix = 2;
    while !used.insert(name.clone()) {
        name = format!("{base}{suffix}");
        suffix += 1;
    }
    name
}

fn expression_names(expression: &IrExpression, used: &mut BTreeSet<String>) {
    if let Some(root) = expression.path.first() {
        used.insert(safe_identifier(root));
    }
    for argument in &expression.arguments {
        expression_names(argument, used);
    }
    if let IrExpressionKind::InlineFunction { inputs, branches } = &expression.kind {
        for input in inputs {
            let value = match input {
                IrInlineFunctionInput::Binding { name, value, .. } => {
                    used.insert(safe_identifier(name));
                    value
                }
                IrInlineFunctionInput::Selector { value, .. } => value,
            };
            expression_names(value, used);
        }
        branch_names(branches, used);
    }
}

pub(super) fn text_names(text: &linguini_ir::IrText, used: &mut BTreeSet<String>) {
    for part in &text.parts {
        if let IrTextPart::Placeholder(expression) = part {
            expression_names(expression, used);
        }
    }
}

fn branch_names(branches: &[linguini_ir::IrFunctionBranch], used: &mut BTreeSet<String>) {
    for branch in branches {
        match &branch.value {
            IrFunctionBranchValue::Text(text) => text_names(text, used),
            IrFunctionBranchValue::Dispatch(children) => branch_names(children, used),
        }
    }
}

/// Local bindings for source-owned values must leave compiler identifiers available.
pub(super) fn private_value_name(name: &str) -> String {
    value_name(name, compiler::inline_name(name))
}

pub(super) fn public_value_name(name: &str) -> String {
    value_name(name, compiler::catalog_name(name))
}

pub(super) fn plural_value_name(name: &str) -> String {
    value_name(name, compiler::plural_name(name))
}

fn value_name(name: &str, compiler_owned: bool) -> String {
    if is_runtime_global(name) || (is_identifier_text(name) && compiler_owned) {
        // A leading separator distinguishes this readable binding from both encoded
        // names and qualified paths. Source properties keep their original spelling.
        return format!("__lgl_name_${name}");
    }
    safe_identifier(name)
}

pub fn safe_identifier(name: &str) -> String {
    if is_safe_identifier(name) && !name.starts_with("__lgl_") {
        return name.to_owned();
    }

    if let Some(path) = readable_qualified_name(name) {
        return format!("__lgl_name_{path}");
    }
    encoded_name("__lgl_name_", name)
}

/// Source type symbols also need to leave TypeScript primitive/operator names available.
pub(super) fn safe_type_identifier(name: &str) -> String {
    let identifier = safe_identifier(name);
    if compiler::type_keyword(&identifier) {
        format!("__lgl_type_{identifier}")
    } else {
        identifier
    }
}

/// Intrinsics used by generated expressions, formatters, and shared helpers must stay
/// available even when a source declaration has the same name.
fn is_runtime_global(name: &str) -> bool {
    matches!(
        name,
        "String"
            | "Number"
            | "BigInt"
            | "Date"
            | "Math"
            | "Object"
            | "Array"
            | "Reflect"
            | "Symbol"
            | "JSON"
            | "RegExp"
            | "Boolean"
            | "Set"
            | "Map"
            | "WeakMap"
            | "Promise"
            | "Intl"
            | "Error"
            | "TypeError"
            | "RangeError"
            | "NaN"
            | "Infinity"
            | "undefined"
    )
}

fn readable_qualified_name(name: &str) -> Option<String> {
    // The separator cannot appear inside a readable component. Encoded names contain
    // only hex digits after their prefix, so the two representations cannot collide.
    (name.contains('.')
        && name
            .split('.')
            .all(|part| is_identifier_text(part) && !part.contains('$')))
    .then(|| name.replace('.', "$"))
}

pub fn safe_file_stem(name: &str) -> String {
    if portable_path_component_error(name).is_none() && !name.starts_with("__lgl_path_") {
        return name.to_owned();
    }

    encoded_name("__lgl_path_", name)
}

pub(super) fn javascript_import_path(path: &str) -> String {
    if path.ends_with(".js") {
        path.to_owned()
    } else {
        format!("{path}.js")
    }
}

/// Internal module stems refer to emitted JavaScript; external specifiers stay caller-owned.
pub(super) fn declaration_import_path(path: &str) -> String {
    if (path.starts_with("./") || path.starts_with("../"))
        && ![".js", ".mjs", ".cjs", ".ts", ".mts", ".cts", ".json"]
            .iter()
            .any(|extension| path.ends_with(extension))
    {
        format!("{path}.js")
    } else {
        path.to_owned()
    }
}

pub fn portable_path_component_error(name: &str) -> Option<&'static str> {
    if name.is_empty() {
        return Some("component is empty");
    }
    if name.len() > 240 {
        return Some("component exceeds the portable 240-byte limit");
    }
    if matches!(name, "." | "..") {
        return Some("component is a traversal segment");
    }
    if name.ends_with('.') || name.ends_with(' ') {
        return Some("component ends with a dot or space");
    }
    if name.chars().any(|character| {
        character.is_control()
            || matches!(
                character,
                '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*'
            )
    }) {
        return Some(
            "component contains a separator, control character, or platform-invalid character",
        );
    }
    if !name
        .bytes()
        .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
    {
        return Some("component contains non-portable characters");
    }
    if is_windows_reserved_stem(name) {
        return Some("component is a reserved Windows device name");
    }
    None
}

fn encoded_name(prefix: &str, name: &str) -> String {
    let mut output = String::from(prefix);
    for byte in name.as_bytes() {
        use std::fmt::Write;

        write!(output, "{byte:02X}").expect("writing to a String cannot fail");
    }
    output
}

pub fn form_binding_name(name: &str) -> String {
    scoped_binding_name("__lgl_form_", name)
}

pub(super) fn form_attribute_binding_name(name: &str) -> String {
    scoped_binding_name("__lgl_attr_", name)
}

pub(super) fn argument_keys_binding_name(name: &str) -> String {
    scoped_binding_name("__lgl_keys_", name)
}

pub(super) fn shared_argument_keys_binding_name(keys: &[&str]) -> Option<String> {
    // Keep the first message's binding when a key contains a path separator.
    keys.iter()
        .all(|key| !key.contains('.'))
        .then(|| scoped_binding_name("__lgl_shared_keys_", &keys.join(".")))
}

fn scoped_binding_name(prefix: &str, name: &str) -> String {
    if is_identifier_text(name) && !name.contains('$') {
        return format!("{prefix}{name}");
    }
    if let Some(path) = readable_qualified_name(name) {
        return format!("{prefix}{path}");
    }
    // A leading separator distinguishes escaped names from ordinary hex-looking names.
    encoded_name(&format!("{prefix}$"), name)
}

pub fn property_access(name: &str) -> String {
    render_property(name, true)
}

pub fn property_key(name: &str) -> String {
    render_property(name, false)
}

fn render_property(name: &str, access: bool) -> String {
    let identifier = is_safe_identifier(name);
    crate::templates::render(
        "property",
        minijinja::context! {
            name, access, identifier,
            computed => if access { !identifier } else { name == "__proto__" },
        },
    )
}

#[cfg(test)]
pub(crate) use crate::ecmascript::escape_string;
pub(crate) use crate::ecmascript::string_literal;

pub fn escape_comment(value: &str) -> String {
    value.replace("*/", "* /")
}

/// Render source documentation as safe JSDoc immediately before a generated declaration.
///
/// Consecutive source entries remain one block with explicit lines and blank paragraphs. Backend
/// tags are supplied separately. Escaping comment terminators prevents generated output from being
/// prematurely closed by hostile prose or source identifiers.
pub fn emit_docs(docs: &[String], indent: &str, output: &mut String) {
    emit_docs_with_tags(docs, &[], indent, output);
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum JsDocTag {
    Overload,
    Param { name: String, ty: String },
    Returns { ty: String },
    Typedef { name: String, ty: String },
}

pub(crate) fn emit_docs_with_tags(
    docs: &[String],
    tags: &[JsDocTag],
    indent: &str,
    output: &mut String,
) {
    if docs.is_empty() && tags.is_empty() {
        return;
    }
    let mut lines = docs
        .iter()
        .flat_map(|doc| doc.split('\n'))
        .map(escape_comment)
        .collect::<Vec<_>>();
    if !docs.is_empty() && !tags.is_empty() {
        lines.push(String::new());
    }
    lines.extend(tags.iter().map(|tag| {
        use crate::templates::doc_tag;
        let line = match tag {
            JsDocTag::Overload => doc_tag::overload(),
            JsDocTag::Param { name, ty } => doc_tag::param(name, ty),
            JsDocTag::Returns { ty } => doc_tag::returns(ty),
            JsDocTag::Typedef { name, ty } => doc_tag::typedef(name, ty),
        };
        escape_comment(&line)
    }));
    output.push_str(&crate::templates::render(
        "types/documentation",
        minijinja::context! { indent, lines },
    ));
}

pub fn ts_type(name: &str) -> String {
    super::type_model::render_typescript_type(&super::type_model::TypeModel::from_source_name(name))
}

fn is_safe_identifier(name: &str) -> bool {
    is_identifier_text(name) && !is_reserved_word(name)
}

fn is_windows_reserved_stem(name: &str) -> bool {
    let stem = name.split('.').next().unwrap_or(name);
    matches!(
        stem.to_ascii_uppercase().as_str(),
        "CON"
            | "PRN"
            | "AUX"
            | "NUL"
            | "COM1"
            | "COM2"
            | "COM3"
            | "COM4"
            | "COM5"
            | "COM6"
            | "COM7"
            | "COM8"
            | "COM9"
            | "LPT1"
            | "LPT2"
            | "LPT3"
            | "LPT4"
            | "LPT5"
            | "LPT6"
            | "LPT7"
            | "LPT8"
            | "LPT9"
    )
}

fn is_reserved_word(name: &str) -> bool {
    matches!(
        name,
        "arguments"
            | "await"
            | "break"
            | "case"
            | "catch"
            | "class"
            | "const"
            | "continue"
            | "debugger"
            | "default"
            | "delete"
            | "do"
            | "else"
            | "enum"
            | "eval"
            | "export"
            | "extends"
            | "false"
            | "finally"
            | "for"
            | "function"
            | "if"
            | "implements"
            | "import"
            | "in"
            | "instanceof"
            | "interface"
            | "let"
            | "new"
            | "null"
            | "package"
            | "private"
            | "protected"
            | "public"
            | "return"
            | "static"
            | "super"
            | "switch"
            | "this"
            | "throw"
            | "true"
            | "try"
            | "typeof"
            | "var"
            | "void"
            | "while"
            | "with"
            | "yield"
    )
}

#[cfg(test)]
mod tests;

use linguini_ir::{IrMessage, IrModule, IrSymbolKind};
use linguini_syntax::Span;

use crate::ecmascript::{
    EcmaImport, EcmaImportBindings, EcmaModule, EcmaModuleKind, EcmaModuleOutput, EcmaNamedImport,
    EcmaReExport, EcmaStatement,
};

use super::emit::schema_type_names;
use super::exports::{default_context, ValueExport};
use super::names::{
    declaration_import_path, emit_docs, safe_file_stem, safe_identifier, safe_type_identifier,
};
use super::signature::MessageCallSignature;
use super::tree::{nested_message_tree, MessageTree};

pub(super) fn locale_declaration_with_namespaces(
    schema: &IrModule,
    locale: &str,
    namespaces: &[String],
) -> EcmaModule {
    let mut imports = Vec::new();
    let mut output = String::new();
    for namespace in namespaces {
        let file_stem = safe_file_stem(namespace);
        imports.push(ValueExport::new(namespace).import(format!("./{locale}/{file_stem}.js")));
    }
    if let Some(type_import) = type_import(schema, "../shared") {
        imports.push(type_import);
    }
    let renderer = super::type_tree::MessageTreeType::locale_declaration(schema);
    let mut mappings = Vec::new();
    emit_type_alias_declarations(schema, &renderer, &mut output, &mut mappings);
    for namespace in namespaces {
        output.push_str(&ValueExport::new(namespace).statement(true));
    }
    let exports = emit_message_declarations(schema, &renderer, &mut output, &mut mappings);
    emit_default_declaration_with_namespaces(&exports, namespaces, &mut output);
    render_declaration_module(
        format!("locales/{locale}.d.ts"),
        imports,
        type_re_exports(schema, "../shared"),
        output,
        mappings,
    )
}

pub(super) fn locale_declaration_with_shared_import(
    schema: &IrModule,
    output_path: &str,
    shared_import_path: &str,
    namespace_alias: Option<&str>,
) -> EcmaModule {
    let imports = type_import(schema, shared_import_path)
        .into_iter()
        .collect::<Vec<_>>();
    let mut output = String::new();
    let renderer = super::type_tree::MessageTreeType::locale_declaration(schema);
    let mut mappings = Vec::new();
    emit_type_alias_declarations(schema, &renderer, &mut output, &mut mappings);
    let exports = emit_message_declarations(schema, &renderer, &mut output, &mut mappings);
    emit_default_declaration(&exports, &mut output);
    if let Some(namespace_alias) = namespace_alias {
        let identifier = safe_identifier(namespace_alias);
        if !exports.iter().any(|export| export.name == identifier) {
            output.push('\n');
            output.push_str(&ValueExport::alias(namespace_alias, "lgl").statement(false));
        }
    }
    render_declaration_module(
        output_path.to_owned(),
        imports,
        type_re_exports(schema, shared_import_path),
        output,
        mappings,
    )
}

fn type_import(schema: &IrModule, shared_import_path: &str) -> Option<EcmaImport> {
    let type_names = schema_type_names(schema);
    (!type_names.is_empty()).then(|| EcmaImport {
        specifier: declaration_import_path(shared_import_path),
        bindings: EcmaImportBindings::TypeNamed(
            type_names
                .into_iter()
                .map(|name| EcmaNamedImport::new(&name, &name))
                .collect(),
        ),
    })
}

fn type_re_exports(schema: &IrModule, shared_import_path: &str) -> Vec<EcmaReExport> {
    let type_names = schema_type_names(schema);
    (!type_names.is_empty())
        .then(|| {
            EcmaReExport::type_named(
                declaration_import_path(shared_import_path),
                type_names
                    .into_iter()
                    .map(|name| EcmaNamedImport::new(&name, &name))
                    .collect(),
            )
        })
        .into_iter()
        .collect()
}

struct PublicTypeAlias<'a> {
    source_name: &'a str,
    kind: IrSymbolKind,
    docs: &'a [String],
    public_name: String,
    generated_name: String,
}

fn public_type_aliases(schema: &IrModule) -> Vec<PublicTypeAlias<'_>> {
    use std::collections::{BTreeMap, BTreeSet};
    let types = schema
        .enums()
        .iter()
        .map(|item| (item.name.as_str(), IrSymbolKind::Enum, item.docs.as_slice()))
        .chain(schema.type_aliases().iter().map(|item| {
            (
                item.name.as_str(),
                IrSymbolKind::TypeAlias,
                item.docs.as_slice(),
            )
        }))
        .collect::<Vec<_>>();
    let mut public_name_counts = BTreeMap::new();
    for (name, ..) in &types {
        *public_name_counts
            .entry(name.rsplit('.').next().unwrap_or(name))
            .or_insert(0_usize) += 1;
    }
    let generated_names = types
        .iter()
        .map(|(name, ..)| safe_type_identifier(name))
        .collect::<BTreeSet<_>>();
    types
        .into_iter()
        .filter_map(|(name, kind, docs)| {
            let public_name = safe_type_identifier(name.rsplit('.').next().unwrap_or(name));
            let generated_name = safe_type_identifier(name);
            (public_name != generated_name
                && public_name_counts.get(name.rsplit('.').next().unwrap_or(name)) == Some(&1)
                && !generated_names.contains(&public_name))
            .then_some(PublicTypeAlias {
                source_name: name,
                kind,
                docs,
                public_name,
                generated_name,
            })
        })
        .collect()
}

fn emit_type_alias_declarations(
    schema: &IrModule,
    renderer: &super::type_tree::MessageTreeType<'_>,
    output: &mut String,
    mappings: &mut Vec<(usize, Span)>,
) {
    let mut next_line = output.bytes().filter(|byte| *byte == b'\n').count();
    for alias in public_type_aliases(schema) {
        let start = output.len();
        emit_docs(alias.docs, "", output);
        output.push_str(&crate::templates::render(
            "declarations/alias",
            minijinja::context! { name => alias.public_name, ty => alias.generated_name },
        ));
        renderer.map(
            alias.kind,
            alias.source_name,
            next_line,
            &output[start..],
            mappings,
        );
        next_line += output[start..]
            .bytes()
            .filter(|byte| *byte == b'\n')
            .count();
    }
}

fn render_declaration_module(
    output_path: String,
    imports: Vec<EcmaImport>,
    re_exports: Vec<EcmaReExport>,
    body: String,
    mappings: Vec<(usize, Span)>,
) -> EcmaModule {
    let mut module = EcmaModule::new(EcmaModuleOutput::new(
        EcmaModuleKind::Declaration,
        output_path,
        None,
    ));
    module.extend_imports(imports);
    for item in re_exports {
        module.push_re_export(item);
    }
    module.push_statement_with_mappings(EcmaStatement::type_declaration(body, None), mappings);
    module
}

fn emit_message_declarations(
    schema: &IrModule,
    renderer: &super::type_tree::MessageTreeType<'_>,
    output: &mut String,
    mappings: &mut Vec<(usize, Span)>,
) -> Vec<ValueExport> {
    let nested = nested_message_tree(schema);
    let mut exports = Vec::new();
    let mut next_line = output.bytes().filter(|byte| *byte == b'\n').count();
    for signature in schema.messages() {
        if signature.name.contains('.') {
            continue;
        }
        let start = output.len();
        emit_function_declaration(signature, output);
        renderer.map(
            IrSymbolKind::Message,
            &signature.name,
            next_line,
            &output[start..],
            mappings,
        );
        next_line += output[start..]
            .bytes()
            .filter(|byte| *byte == b'\n')
            .count();
        exports.push(ValueExport::new(&signature.name));
    }
    for (group, messages) in nested.children {
        let start = output.len();
        emit_message_object_declaration(&group, &messages, renderer, next_line, output, mappings);
        next_line += output[start..]
            .bytes()
            .filter(|byte| *byte == b'\n')
            .count();
        exports.push(ValueExport::new(&group));
    }
    exports
}

fn emit_message_object_declaration(
    name: &str,
    tree: &MessageTree,
    renderer: &super::type_tree::MessageTreeType<'_>,
    first_line: usize,
    output: &mut String,
    mappings: &mut Vec<(usize, Span)>,
) {
    let start = output.len();
    emit_docs(&tree.docs, "", output);
    let type_line = first_line
        + output[start..]
            .bytes()
            .filter(|byte| *byte == b'\n')
            .count();
    let export = ValueExport::new(name);
    let (ty, child_mappings) = renderer.render_namespace(tree, name);
    let declaration = crate::templates::render(
        "declarations/constant",
        minijinja::context! { name => &export.binding, ty, exported => export.is_direct(), blank_line => export.is_direct() },
    );
    let opening_end = output.len() + declaration.find('\n').unwrap_or(declaration.len());
    output.push_str(&declaration);
    renderer.map(
        IrSymbolKind::Group,
        name,
        first_line,
        &output[start..opening_end],
        mappings,
    );
    mappings.extend(
        child_mappings
            .into_iter()
            .map(|(line, span)| (type_line + line, span)),
    );
    export.append_alias(output, true);
}

fn emit_function_declaration(signature: &IrMessage, output: &mut String) {
    let export = ValueExport::new(&signature.name);
    output.push_str(
        &MessageCallSignature::from_message(signature).overload_declarations(
            &export.binding,
            &signature.docs,
            export.is_direct(),
        ),
    );
    export.append_alias(output, true);
}

fn emit_default_declaration(exports: &[ValueExport], output: &mut String) {
    emit_default_declaration_with_namespaces(exports, &[], output);
}

fn emit_default_declaration_with_namespaces(
    exports: &[ValueExport],
    namespaces: &[String],
    output: &mut String,
) {
    output.push_str(&crate::templates::render(
        "declarations/default",
        default_context(exports, namespaces),
    ));
}

//! Render the module dependencies retained by the output plan.

use std::borrow::Cow;

use super::{
    is_identifier_text, string_literal, EcmaImport, EcmaImportBindings, EcmaNamedImport,
    EcmaReExport, EcmaReExportBindings,
};
use crate::templates::edge;
use minijinja::{context, Value};

fn export_name(name: &str) -> Cow<'_, str> {
    if is_identifier_text(name) {
        Cow::Borrowed(name)
    } else {
        Cow::Owned(string_literal(name))
    }
}

fn import_names(values: &[EcmaNamedImport], types: &[EcmaNamedImport]) -> Value {
    values
        .iter()
        .map(|name| (name, false))
        .chain(types.iter().map(|name| (name, true)))
        .map(|(name, type_only)| {
            let imported = export_name(&name.imported);
            let alias = (imported != name.local).then_some(&name.local);
            context! { imported, alias, type_only }
        })
        .collect()
}

fn export_names(names: &[EcmaNamedImport]) -> Value {
    names
        .iter()
        .map(|name| {
            let alias = (name.local != name.imported).then(|| export_name(&name.local));
            context! { imported => export_name(&name.imported), alias, type_only => false }
        })
        .collect()
}

pub(super) fn render_import(item: &EcmaImport) -> String {
    let source = item.specifier.as_str();
    match &item.bindings {
        EcmaImportBindings::SideEffect => edge::side_effect(source),
        EcmaImportBindings::Default(local) => edge::default_import(local, source),
        EcmaImportBindings::Namespace(local) => edge::namespace_import(local, source),
        EcmaImportBindings::Named(names) => {
            edge::named_import(import_names(names, &[]), source, false)
        }
        EcmaImportBindings::TypeNamed(names) => {
            edge::named_import(import_names(names, &[]), source, true)
        }
        EcmaImportBindings::NamedWithTypes { values, types } => {
            edge::named_import(import_names(values, types), source, false)
        }
    }
}

pub(super) fn render_re_export(item: &EcmaReExport) -> String {
    let source = item.specifier.as_str();
    match &item.bindings {
        EcmaReExportBindings::All => edge::export_all(source, false),
        EcmaReExportBindings::TypeAll => edge::export_all(source, true),
        EcmaReExportBindings::Named(names) => {
            edge::named_export(export_names(names), source, false)
        }
        EcmaReExportBindings::TypeNamed(names) => {
            edge::named_export(export_names(names), source, true)
        }
    }
}

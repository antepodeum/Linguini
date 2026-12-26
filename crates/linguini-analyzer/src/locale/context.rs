//! Borrow inherited global declarations without changing source roots or translation coverage.

use crate::{Diagnostic, NamedSpan};
use linguini_syntax::{LocaleDeclaration, LocaleFile, SchemaDeclaration, SchemaFile};
use std::collections::{BTreeMap, BTreeSet};

/// A borrowed fallback declaration together with its original source root.
#[derive(Debug, Clone, Copy)]
pub struct InheritedLocaleGlobal<'a> {
    /// Source that owns the selected whole declaration.
    pub source: &'a LocaleFile,
    /// Selected enum, form, variable, or function, preserving override wrappers and spans.
    pub declaration: &'a LocaleDeclaration,
}

/// Select inherited globals in highest-to-lowest fallback priority.
///
/// Every declaration in a nearer source claims its name, including messages and groups.
/// Declarations from the same source claim names together, preserving value/call pairs.
/// Source roots and translation coverage are never composed or modified.
pub fn inherited_locale_globals<'a>(
    locale: &'a LocaleFile,
    fallbacks: &[&'a LocaleFile],
) -> Vec<InheritedLocaleGlobal<'a>> {
    let mut owned = locale
        .declarations()
        .iter()
        .map(declaration_name)
        .collect::<BTreeSet<_>>();
    let mut inherited = Vec::new();
    for fallback in fallbacks {
        for declaration in fallback.declarations() {
            if !owned.contains(declaration_name(declaration)) && is_global(declaration) {
                inherited.push(InheritedLocaleGlobal {
                    source: fallback,
                    declaration,
                });
            }
        }
        // Declarations from one source can share a name in value and call positions. Claim
        // names after the whole source, matching whole-declaration fallback composition.
        owned.extend(fallback.declarations().iter().map(declaration_name));
    }
    inherited
}

fn declaration_name(declaration: &LocaleDeclaration) -> &str {
    match declaration {
        LocaleDeclaration::Enum(item) => &item.name.value,
        LocaleDeclaration::Variable(item) => &item.name.value,
        LocaleDeclaration::Form(item) => &item.name.value,
        LocaleDeclaration::Function(item) => &item.name.value,
        LocaleDeclaration::Message(item) => &item.name.value,
        LocaleDeclaration::Group(item) => &item.name.value,
        LocaleDeclaration::Override(inner) => declaration_name(inner),
    }
}

pub(super) fn check_local_overrides(locale: &LocaleFile, diagnostics: &mut Vec<Diagnostic>) {
    let declarations = locale.declarations();
    if !declarations
        .iter()
        .any(|item| matches!(item, LocaleDeclaration::Override(_)))
    {
        return;
    }

    let mut first = BTreeMap::new();
    for declaration in declarations {
        let name = declaration_name(declaration);
        match first.entry(name) {
            std::collections::btree_map::Entry::Vacant(slot) => {
                slot.insert(declaration.span());
            }
            std::collections::btree_map::Entry::Occupied(slot)
                if matches!(declaration, LocaleDeclaration::Override(_)) =>
            {
                diagnostics.push(
                    Diagnostic::error(
                        format!("cannot override `{name}` in the same locale file"),
                        declaration.span(),
                    )
                    .with_code("linguini.local_override")
                    .with_related(*slot.get(), "first declaration is here"),
                );
            }
            _ => {}
        }
    }
}

fn is_global(declaration: &LocaleDeclaration) -> bool {
    match declaration {
        LocaleDeclaration::Enum(_)
        | LocaleDeclaration::Variable(_)
        | LocaleDeclaration::Form(_)
        | LocaleDeclaration::Function(_) => true,
        LocaleDeclaration::Message(_) | LocaleDeclaration::Group(_) => false,
        LocaleDeclaration::Override(inner) => is_global(inner),
    }
}

pub(crate) fn schema_types(
    schemas: &[SchemaFile],
) -> (
    linguini_core::TypeAliases<'_>,
    BTreeMap<String, Vec<NamedSpan>>,
) {
    let mut enums = BTreeMap::new();
    let mut aliases = Vec::new();
    for declaration in schemas.iter().flat_map(|schema| schema.declarations()) {
        match declaration {
            SchemaDeclaration::Enum(item) => {
                enums.entry(item.name.value.clone()).or_insert_with(|| {
                    item.variants
                        .iter()
                        .map(|variant| NamedSpan::new(&variant.value, variant.span))
                        .collect::<Vec<_>>()
                });
            }
            SchemaDeclaration::TypeAlias(item) => {
                aliases.push((item.name.value.as_str(), item.target.value.as_str()))
            }
            SchemaDeclaration::Message(_) | SchemaDeclaration::Group(_) => {}
        }
    }
    let index = aliases
        .iter()
        .copied()
        .collect::<linguini_core::TypeAliases<'_>>();
    for (alias, _) in aliases {
        if let Some(variants) = index
            .resolve(alias)
            .ok()
            .and_then(|ty| enums.get(ty))
            .cloned()
        {
            enums.entry(alias.to_owned()).or_insert(variants);
        }
    }
    (index, enums)
}

pub(crate) fn extend_locale_enum_context(
    declaration: &LocaleDeclaration,
    enum_variants: &mut BTreeMap<String, Vec<NamedSpan>>,
) {
    match declaration {
        LocaleDeclaration::Enum(item) => {
            enum_variants
                .entry(item.name.value.clone())
                .or_insert_with(|| {
                    item.variants
                        .iter()
                        .map(|variant| NamedSpan::new(&variant.value, variant.span))
                        .collect()
                });
        }
        LocaleDeclaration::Override(inner) => {
            extend_locale_enum_context(inner, enum_variants);
        }
        LocaleDeclaration::Form(_)
        | LocaleDeclaration::Variable(_)
        | LocaleDeclaration::Function(_)
        | LocaleDeclaration::Message(_)
        | LocaleDeclaration::Group(_) => {}
    }
}

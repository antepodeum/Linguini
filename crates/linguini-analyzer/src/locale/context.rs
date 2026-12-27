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

pub(super) fn declaration_name(declaration: &LocaleDeclaration) -> &str {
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

pub(crate) fn check_local_declarations(locale: &LocaleFile, diagnostics: &mut Vec<Diagnostic>) {
    use LocaleDeclaration::{Enum, Form, Message, Override};

    let mut first = BTreeMap::new();
    let mut pairs = BTreeSet::new();
    for declaration in locale.declarations() {
        let name = declaration_name(declaration);
        let item = match declaration {
            Override(inner) => inner.as_ref(),
            item => item,
        };
        let original = match first.entry(name) {
            std::collections::btree_map::Entry::Vacant(slot) => {
                slot.insert(item);
                continue;
            }
            std::collections::btree_map::Entry::Occupied(slot) => *slot.get(),
        };
        let diagnostic = if matches!(declaration, Override(_)) {
            Diagnostic::error(
                format!("cannot override `{name}` in the same locale file"),
                declaration.span(),
            )
            .with_code("linguini.local_override")
        } else {
            // Enum and message repetitions have their own coverage diagnostics.
            if matches!(
                (original, item),
                (Enum(_), Enum(_)) | (Message(_), Message(_))
            ) {
                continue;
            }
            if matches!((original, item), (Enum(_), Form(_)) | (Form(_), Enum(_)))
                && pairs.insert(name)
            {
                continue;
            }
            Diagnostic::error(
                format!("duplicate locale declaration `{name}`"),
                declaration.span(),
            )
            .with_code("linguini.duplicate_declaration")
        };
        diagnostics.push(diagnostic.with_related(original.span(), "first declaration is here"));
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

/// Resolve the same enum domains for locale expressions and editor suggestions.
pub fn locale_types<'a, 'b>(
    schemas: impl IntoIterator<Item = &'a SchemaFile>,
    locale: &'b LocaleFile,
    inherited: impl IntoIterator<Item = &'b LocaleDeclaration>,
) -> (
    linguini_core::TypeAliases<'a>,
    BTreeMap<String, Vec<NamedSpan>>,
) {
    let (aliases, mut enums) = schema_types(schemas);
    for declaration in locale.declarations().iter().chain(inherited) {
        extend_locale_enum_context(declaration, &mut enums);
    }
    (aliases, enums)
}

pub(crate) fn schema_types<'a>(
    schemas: impl IntoIterator<Item = &'a SchemaFile>,
) -> (
    linguini_core::TypeAliases<'a>,
    BTreeMap<String, Vec<NamedSpan>>,
) {
    let mut enums = BTreeMap::new();
    let mut aliases = Vec::new();
    for declaration in schemas.into_iter().flat_map(|schema| schema.declarations()) {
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

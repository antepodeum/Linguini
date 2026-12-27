//! Lazy and static entry points for the selected namespaces.

use std::collections::BTreeMap;

use minijinja::context;

use super::{EcmaModule, EcmaModuleKind, EcmaModuleOutput, EcmaStatement};
use crate::module::names::{property_key, safe_file_stem, string_literal};
use crate::module::{EcmaLocaleArtifact, EcmaLocaleArtifactKind, EcmaProjectOptions};

pub(in crate::module) fn modules(
    artifacts: &[EcmaLocaleArtifact],
    options: &EcmaProjectOptions,
) -> Vec<EcmaModule> {
    let mut namespaces = BTreeMap::new();
    for artifact in artifacts {
        let EcmaLocaleArtifactKind::Namespace { namespace } = &artifact.kind else {
            continue;
        };
        namespaces
            .entry(namespace)
            .or_insert_with(Vec::new)
            .push(context! {
                property => property_key(&artifact.locale),
                path => string_literal(&format!("../{}", artifact.module_path)),
            });
    }

    let base = options
        .base_locale
        .as_deref()
        .expect("validated project has a base locale");
    let mut modules = Vec::new();
    for (namespace, sources) in namespaces {
        let stem = safe_file_stem(namespace);
        let values = context! { base_locale => string_literal(base), namespace => string_literal(namespace), sources };
        for (kind, extension, template) in [
            (EcmaModuleKind::JavaScript, "js", "project/catalog"),
            (
                EcmaModuleKind::Declaration,
                "d.ts",
                "project/catalog_declarations",
            ),
            (
                EcmaModuleKind::JavaScript,
                "static.js",
                "project/static_catalog",
            ),
            (
                EcmaModuleKind::Declaration,
                "static.d.ts",
                "project/static_catalog_declarations",
            ),
        ] {
            if kind.is_declaration() && !options.declaration {
                continue;
            }
            let path = format!("catalogs/{stem}.{extension}");
            let mut module = EcmaModule::new(EcmaModuleOutput::new(kind, path, None));
            module.push_statement(EcmaStatement::generated(crate::templates::render(
                template,
                values.clone(),
            )));
            modules.push(module);
        }
    }
    modules
}

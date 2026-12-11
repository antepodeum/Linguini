//! Per-symbol ESM artifacts used by physical bundler message leaves.

use std::collections::{BTreeMap, BTreeSet};

use linguini_ir::{IrFormEntry, IrModule, IrModuleBuilder, IrSymbolKind, IrValue};
use linguini_syntax::SourceId;

use crate::ecmascript::{
    EcmaImport, EcmaImportBindings, EcmaModule, EcmaModuleOutput, EcmaNamedImport, EcmaSource,
    EcmaStatement,
};

use super::emit::{self, emit_forms, emit_local_functions, emit_variables};
use super::formatters::{formatter_helper_names, plural_required};
use super::names::{
    form_attribute_binding_name, form_binding_name, javascript_import_path, private_value_name,
    safe_type_identifier,
};
use super::{project_locale_options, EcmaCodegenError, EcmaModuleKind, ValidatedEcmaProject};

const MAX_PORTABLE_PATH_BYTES: usize = 240;
const MAX_ENCODED_NAME_BYTES: usize = 96;

/// Stable semantic symbol class shared with other code-generation backends.
pub use linguini_codegen::SemanticSymbolKind as EcmaSemanticSymbolKind;
use linguini_codegen::{
    direct_symbol_dependencies as direct_dependencies,
    semantic_symbol_source_ids as symbol_source_ids, semantic_symbol_span as symbol_span,
};

/// Exact direct semantic ESM edge.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct EcmaSemanticImport {
    pub kind: EcmaSemanticSymbolKind,
    pub name: String,
    /// Consumer-local identifier; form edges bind a namespace through `ecmascript_bindings`.
    pub binding: String,
    pub module_path: String,
    pub import_path: String,
    pub source_ids: Vec<SourceId>,
    pub type_only: bool,
}

impl EcmaSemanticImport {
    /// Structured consumer binding. Form modules expose attribute tables or an opaque value
    /// through a namespace; other value symbols retain a named export.
    pub fn ecmascript_bindings(&self) -> EcmaImportBindings {
        let named = || vec![EcmaNamedImport::new(&self.binding, &self.binding)];
        if self.type_only {
            EcmaImportBindings::TypeNamed(named())
        } else if self.kind == EcmaSemanticSymbolKind::LocaleForm {
            EcmaImportBindings::Namespace(self.binding.clone())
        } else {
            EcmaImportBindings::Named(named())
        }
    }
}

/// Stable descriptor for one generated semantic leaf.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EcmaSemanticArtifact {
    pub locale: String,
    pub kind: EcmaSemanticSymbolKind,
    pub name: String,
    /// Consumer binding for this symbol; form consumers use a namespace import.
    pub binding: String,
    pub module_path: String,
    pub source_map_path: String,
    pub output_file_name: String,
    pub shared_import_path: String,
    pub runtime_module_path: String,
    pub runtime_import_path: String,
    pub source_ids: Vec<SourceId>,
    pub imports: Vec<EcmaSemanticImport>,
}

/// Rendered semantic module with independently selectable form attribute exports.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompiledEcmaSemanticModule {
    pub artifact: EcmaSemanticArtifact,
    pub code: String,
    pub source_map: String,
}

type FormConsumers = BTreeMap<String, BTreeMap<String, Vec<String>>>;

#[derive(Debug)]
pub(super) struct SemanticPlan {
    artifacts: Vec<EcmaSemanticArtifact>,
    form_aliases: BTreeMap<(String, String), BTreeMap<String, String>>,
    form_tables: FormConsumers,
}

impl ValidatedEcmaProject<'_> {
    /// Physical form modules with independently selectable tables, keyed by output path.
    /// Each export lists the message roots that transitively use that table in its locale.
    pub fn form_table_consumers(&self) -> Result<&FormConsumers, EcmaCodegenError> {
        Ok(&plan(self)?.form_tables)
    }
}

fn plan<'a>(project: &'a ValidatedEcmaProject<'_>) -> Result<&'a SemanticPlan, EcmaCodegenError> {
    project
        .semantic_plan
        .get_or_init(|| build_plan(project))
        .as_ref()
        .map_err(Clone::clone)
}

pub(super) fn semantic_artifacts<'a>(
    project: &'a ValidatedEcmaProject<'_>,
) -> Result<&'a [EcmaSemanticArtifact], EcmaCodegenError> {
    Ok(&plan(project)?.artifacts)
}

fn build_plan(project: &ValidatedEcmaProject<'_>) -> Result<SemanticPlan, EcmaCodegenError> {
    let selected_messages =
        if project.options.tree_shaking && !project.options.included_messages.is_empty() {
            super::visible_schema(
                project.schema,
                &super::EcmaOptions {
                    included_messages: project.options.included_messages.clone(),
                    ..super::EcmaOptions::default()
                },
            )
        } else {
            project.schema.as_module().clone()
        };
    let mut message_names = selected_messages
        .messages()
        .iter()
        .map(|message| message.name.as_str())
        .collect::<Vec<_>>();
    message_names.sort_unstable();
    let mut required = BTreeSet::new();
    let mut form_aliases = BTreeMap::new();
    let mut form_tables = BTreeMap::new();
    for locale in &project.locales {
        let mut demands = BTreeMap::new();
        for (root, message) in message_names.iter().enumerate() {
            let closure = project.message_dependency_closure(&locale.locale, message)?;
            for item in closure.locale_module().enums() {
                required.insert((
                    locale.locale.clone(),
                    EcmaSemanticSymbolKind::LocaleEnum,
                    item.name.clone(),
                ));
            }
            for item in closure.locale_module().variables() {
                required.insert((
                    locale.locale.clone(),
                    EcmaSemanticSymbolKind::LocaleVariable,
                    item.name.clone(),
                ));
            }
            for item in closure.locale_module().forms() {
                demands
                    .entry(item.name.clone())
                    .or_insert_with(linguini_codegen::FormAttributeDemand::default)
                    .record(root, item);
                required.insert((
                    locale.locale.clone(),
                    EcmaSemanticSymbolKind::LocaleForm,
                    item.name.clone(),
                ));
            }
            for item in closure.locale_module().functions() {
                required.insert((
                    locale.locale.clone(),
                    EcmaSemanticSymbolKind::LocaleFunction,
                    item.name.clone(),
                ));
            }
        }
        for (form, demand) in demands {
            let linguini_codegen::FormTablePlan {
                aliases,
                consumers: groups,
            } = demand.tables();
            if groups.len() > 1 {
                let path = semantic_module_path(
                    &locale.locale,
                    EcmaSemanticSymbolKind::LocaleForm,
                    &form,
                )?;
                let tables = groups
                    .into_iter()
                    .map(|(owner, roots)| {
                        let consumers = roots
                            .iter()
                            .map(|&index| message_names[index].to_owned())
                            .collect();
                        (form_attribute_binding_name(&owner), consumers)
                    })
                    .collect();
                form_tables.insert(path, tables);
            }
            if !aliases.is_empty() {
                form_aliases.insert((locale.locale.clone(), form), aliases);
            }
        }
    }

    let mut base = BTreeMap::new();
    for (locale, kind, name) in &required {
        let module_path = semantic_module_path(locale, *kind, name)?;
        let binding = semantic_binding(*kind, name);
        base.insert(
            (locale.clone(), *kind, name.clone()),
            (module_path, binding),
        );
    }
    validate_paths(&base)?;

    let mut artifacts = Vec::with_capacity(base.len());
    for ((locale, kind, name), (module_path, binding)) in &base {
        let locale_module = &project
            .locales
            .iter()
            .find(|entry| entry.locale == *locale)
            .expect("semantic locale comes from validated project")
            .module;
        let dependencies = direct_dependencies(project.schema, locale_module, *kind, name);
        let mut imports = Vec::new();
        for (dependency_kind, dependency_name) in dependencies {
            let key = (locale.clone(), dependency_kind, dependency_name.clone());
            let Some((dependency_path, dependency_binding)) = base.get(&key) else {
                continue;
            };
            imports.push(EcmaSemanticImport {
                kind: dependency_kind,
                name: dependency_name.clone(),
                binding: dependency_binding.clone(),
                module_path: dependency_path.clone(),
                import_path: relative_import(module_path, dependency_path),
                source_ids: symbol_source_ids(locale_module, dependency_kind, &dependency_name),
                type_only: dependency_kind == EcmaSemanticSymbolKind::LocaleEnum,
            });
        }
        imports.sort();
        let parent_depth = module_path.matches('/').count();
        let runtime_module_path = format!("locales/{locale}/_runtime.js");
        artifacts.push(EcmaSemanticArtifact {
            locale: locale.clone(),
            kind: *kind,
            name: name.clone(),
            binding: binding.clone(),
            source_map_path: format!("{module_path}.map"),
            output_file_name: module_path
                .rsplit('/')
                .next()
                .expect("file name")
                .to_owned(),
            shared_import_path: format!("{}shared", "../".repeat(parent_depth)),
            runtime_import_path: relative_import(module_path, &runtime_module_path),
            runtime_module_path,
            source_ids: symbol_source_ids(locale_module, *kind, name),
            imports,
            module_path: module_path.clone(),
        });
    }
    validate_cycles(&artifacts)?;
    Ok(SemanticPlan {
        artifacts,
        form_aliases,
        form_tables,
    })
}

/// Compiles one semantic artifact into a source-mapped JavaScript ESM bundler leaf.
pub fn compile_bundler_semantic_module(
    project: &ValidatedEcmaProject<'_>,
    artifact: &EcmaSemanticArtifact,
    sources: &[EcmaSource],
) -> Result<CompiledEcmaSemanticModule, EcmaCodegenError> {
    let locale = &project
        .locales
        .iter()
        .find(|entry| entry.locale == artifact.locale)
        .ok_or_else(|| EcmaCodegenError::UnknownLocale {
            locale: artifact.locale.clone(),
        })?
        .module;
    let options = project_locale_options(&artifact.locale, &project.options);
    let one = one_symbol_module(locale, artifact.kind, &artifact.name);
    if !module_has_symbol(&one, artifact.kind) {
        return Err(EcmaCodegenError::UnknownSemanticArtifact {
            locale: artifact.locale.clone(),
            kind: artifact.kind.as_str().to_owned(),
            name: artifact.name.clone(),
        });
    }
    let mut facts = super::facts::ExpressionFacts::for_bundler_module(
        project.schema,
        locale,
        (artifact.kind == EcmaSemanticSymbolKind::LocaleForm).then_some(artifact.name.as_str()),
    );
    if artifact.kind == EcmaSemanticSymbolKind::LocaleForm {
        if let Some(aliases) = plan(project)?
            .form_aliases
            .get(&(artifact.locale.clone(), artifact.name.clone()))
        {
            facts.local_aliases.clone_from(aliases);
        }
    }
    let mut imports = artifact
        .imports
        .iter()
        .filter(|dependency| !dependency.type_only)
        .map(|dependency| EcmaImport {
            specifier: javascript_import_path(&dependency.import_path),
            bindings: dependency.ecmascript_bindings(),
        })
        .collect::<Vec<_>>();

    let type_names = schema_types_for_symbol(project.schema, &one);
    let mut output = String::new();
    match artifact.kind {
        EcmaSemanticSymbolKind::LocaleEnum => {
            emit::emit_locale_enum_jsdoc_types(project.schema, &one, &mut output);
            output.push_str(&crate::templates::render(
                "module/exports",
                minijinja::context! { names => Vec::<String>::new(), blank_line => false },
            ));
        }
        EcmaSemanticSymbolKind::LocaleVariable => {
            emit_variables(&one, &options, true, &mut output, &facts);
        }
        EcmaSemanticSymbolKind::LocaleForm => {
            emit_forms(project.schema, &one, &options, true, &mut output, &facts);
        }
        EcmaSemanticSymbolKind::LocaleFunction => {
            emit_local_functions(project.schema, &one, &options, true, &mut output, &facts);
        }
    }

    {
        let locale_enum_names = artifact
            .imports
            .iter()
            .filter(|dependency| {
                dependency.type_only && dependency.kind == EcmaSemanticSymbolKind::LocaleEnum
            })
            .map(|dependency| dependency.name.as_str())
            .collect::<BTreeSet<_>>();
        let locale_enums = IrModuleBuilder::seeded(locale)
            .retain_symbols(|kind, name| {
                kind == IrSymbolKind::Enum && locale_enum_names.contains(name)
            })
            .build()
            .expect("locale enum dependency projection preserves unique names");
        let mut typedefs = String::new();
        emit::emit_locale_enum_jsdoc_types(project.schema, &locale_enums, &mut typedefs);
        let schema_typedefs = crate::templates::render(
            "module/import_typedefs",
            minijinja::context! { names => type_names, module => javascript_import_path(&artifact.shared_import_path) },
        );
        if !schema_typedefs.is_empty() {
            typedefs.push_str(&schema_typedefs);
            typedefs.push('\n');
        }
        if !typedefs.is_empty() {
            output = format!("{typedefs}{output}");
        }
    }

    let mut helpers = formatter_helper_names(&IrModule::default(), &one);
    if plural_required(&IrModule::default(), &one) {
        helpers.push(options.plural_function.clone());
    }
    if !helpers.is_empty() {
        imports.push(EcmaImport::named(
            javascript_import_path(&artifact.runtime_import_path),
            helpers
                .into_iter()
                .map(|name| EcmaNamedImport::new(&name, &name))
                .collect(),
        ));
    }
    imports.sort_by(|left, right| left.specifier.cmp(&right.specifier));

    let span = symbol_span(locale, artifact.kind, &artifact.name);
    let statement = match span {
        Some(span) => EcmaStatement::mapped(output, span),
        None => EcmaStatement::generated(output),
    };
    let mut module = EcmaModule::new(EcmaModuleOutput::new(
        EcmaModuleKind::JavaScript,
        &artifact.output_file_name,
        None,
    ));
    module.extend_imports(imports);
    module.push_statement(statement);
    let source_records = ordered_sources(&artifact.source_ids, sources)?;
    let rendered = module.render(&source_records);
    Ok(CompiledEcmaSemanticModule {
        artifact: artifact.clone(),
        code: rendered.code,
        source_map: rendered.source_map,
    })
}

pub(super) fn message_imports_from_shared(
    project: &ValidatedEcmaProject<'_>,
    locale: &str,
    message: &str,
    shared_import_path: &str,
) -> Result<Vec<EcmaSemanticImport>, EcmaCodegenError> {
    let artifacts = semantic_artifacts(project)?;
    let javascript =
        shared_import_path.ends_with("/shared.js") || shared_import_path == "shared.js";
    let root = shared_import_path
        .strip_suffix("/shared")
        .or_else(|| shared_import_path.strip_suffix("/shared.js"))
        .or_else(|| (shared_import_path == "shared").then_some("."))
        .or_else(|| (shared_import_path == "shared.js").then_some("."))
        .unwrap_or(shared_import_path);
    message_imports_with_artifacts(project, locale, message, artifacts, |artifact| {
        let path = format!(
            "{}/{}",
            root.trim_end_matches('/'),
            artifact.module_path.trim_end_matches(".js")
        );
        if javascript {
            format!("{path}.js")
        } else {
            path
        }
    })
}

pub(super) fn message_imports_with_artifacts(
    project: &ValidatedEcmaProject<'_>,
    locale: &str,
    message: &str,
    artifacts: &[EcmaSemanticArtifact],
    import_path: impl Fn(&EcmaSemanticArtifact) -> String,
) -> Result<Vec<EcmaSemanticImport>, EcmaCodegenError> {
    let locale_module = &project
        .locales
        .iter()
        .find(|entry| entry.locale == locale)
        .ok_or_else(|| EcmaCodegenError::UnknownLocale {
            locale: locale.to_owned(),
        })?
        .module;
    let signature = project
        .schema
        .messages()
        .iter()
        .find(|item| item.name == message)
        .ok_or_else(|| EcmaCodegenError::UnknownMessage {
            message: message.to_owned(),
        })?;
    let implementation = locale_module
        .messages()
        .iter()
        .find(|item| item.name == message)
        .ok_or_else(|| EcmaCodegenError::MissingMessageImplementation {
            locale: locale.to_owned(),
            message: message.to_owned(),
        })?;
    Ok(linguini_codegen::direct_message_dependencies(
        project.schema,
        locale_module,
        signature,
        implementation,
    )
    .into_iter()
    .filter_map(|(kind, name)| {
        artifacts
            .iter()
            .find(|item| item.locale == locale && item.kind == kind && item.name == name)
            .map(|item| EcmaSemanticImport {
                kind,
                name,
                binding: item.binding.clone(),
                module_path: item.module_path.clone(),
                import_path: import_path(item),
                source_ids: item.source_ids.clone(),
                type_only: kind == EcmaSemanticSymbolKind::LocaleEnum,
            })
    })
    .collect())
}

pub(super) fn semantic_binding(kind: EcmaSemanticSymbolKind, name: &str) -> String {
    match kind {
        EcmaSemanticSymbolKind::LocaleForm => form_binding_name(name),
        EcmaSemanticSymbolKind::LocaleFunction | EcmaSemanticSymbolKind::LocaleVariable => {
            private_value_name(name)
        }
        EcmaSemanticSymbolKind::LocaleEnum => safe_type_identifier(name),
    }
}

fn semantic_module_path(
    locale: &str,
    kind: EcmaSemanticSymbolKind,
    name: &str,
) -> Result<String, EcmaCodegenError> {
    let encoded = encoded_path(name.as_bytes());
    let path = format!("bundler/semantic/{locale}/{}/{encoded}.js", kind.as_str());
    if path.len() > MAX_PORTABLE_PATH_BYTES {
        return Err(EcmaCodegenError::InvalidSemanticArtifactPath {
            locale: locale.to_owned(),
            kind: kind.as_str().to_owned(),
            name: name.to_owned(),
            reason: "encoded path exceeds 240 bytes",
        });
    }
    Ok(path)
}

fn encoded_path(value: &[u8]) -> String {
    let mut encoded = String::from("x");
    for byte in value {
        use std::fmt::Write;
        write!(encoded, "{byte:02x}").expect("String write");
    }
    if encoded.len() <= MAX_ENCODED_NAME_BYTES {
        return encoded;
    }
    let hash = fnv1a(value);
    format!("{}-h{hash:016x}", &encoded[..MAX_ENCODED_NAME_BYTES - 18])
}

fn fnv1a(value: &[u8]) -> u64 {
    value.iter().fold(0xcbf29ce484222325_u64, |hash, byte| {
        (hash ^ u64::from(*byte)).wrapping_mul(0x100000001b3)
    })
}

pub(super) fn relative_import(from: &str, to: &str) -> String {
    let from_parts = from.split('/').collect::<Vec<_>>();
    let mut to_parts = to.trim_end_matches(".js").split('/').collect::<Vec<_>>();
    let from_dirs = &from_parts[..from_parts.len() - 1];
    let common = from_dirs
        .iter()
        .zip(&to_parts)
        .take_while(|(a, b)| a == b)
        .count();
    let mut result = "../".repeat(from_dirs.len() - common);
    if result.is_empty() {
        result.push_str("./");
    }
    result.push_str(&to_parts.drain(common..).collect::<Vec<_>>().join("/"));
    result
}

fn validate_paths(
    base: &BTreeMap<(String, EcmaSemanticSymbolKind, String), (String, String)>,
) -> Result<(), EcmaCodegenError> {
    let mut paths = BTreeMap::new();
    for ((locale, kind, name), (path, _)) in base {
        if let Some(conflict) = paths.insert(path.to_ascii_lowercase(), (locale, kind, name)) {
            return Err(EcmaCodegenError::OutputPathCollision {
                path: path.clone(),
                conflicts_with: format!(
                    "semantic {} `{}` for locale `{}`",
                    conflict.1.as_str(),
                    conflict.2,
                    conflict.0
                ),
            });
        }
    }
    Ok(())
}

fn validate_cycles(artifacts: &[EcmaSemanticArtifact]) -> Result<(), EcmaCodegenError> {
    let by_path = artifacts
        .iter()
        .map(|item| (item.module_path.as_str(), item))
        .collect::<BTreeMap<_, _>>();
    fn visit<'a>(
        path: &'a str,
        by_path: &BTreeMap<&'a str, &'a EcmaSemanticArtifact>,
        active: &mut Vec<&'a str>,
        done: &mut BTreeSet<&'a str>,
    ) -> Option<Vec<String>> {
        if let Some(index) = active.iter().position(|item| *item == path) {
            return Some(
                active[index..]
                    .iter()
                    .map(|item| (*item).to_owned())
                    .chain(std::iter::once(path.to_owned()))
                    .collect(),
            );
        }
        if done.contains(path) {
            return None;
        }
        active.push(path);
        if let Some(item) = by_path.get(path) {
            for dependency in &item.imports {
                if dependency.type_only {
                    continue;
                }
                if let Some(cycle) = visit(&dependency.module_path, by_path, active, done) {
                    return Some(cycle);
                }
            }
        }
        active.pop();
        done.insert(path);
        None
    }
    let mut done = BTreeSet::new();
    for artifact in artifacts {
        if let Some(cycle) = visit(&artifact.module_path, &by_path, &mut Vec::new(), &mut done) {
            return Err(EcmaCodegenError::SemanticDependencyCycle {
                locale: artifact.locale.clone(),
                cycle,
            });
        }
    }
    Ok(())
}

fn one_symbol_module(locale: &IrModule, kind: EcmaSemanticSymbolKind, name: &str) -> IrModule {
    let selected = kind.ir_kind();
    IrModuleBuilder::seeded(locale)
        .retain_symbols(|item_kind, item_name| item_kind == selected && item_name == name)
        .build()
        .expect("single-symbol projection preserves unique declaration names")
}

fn module_has_symbol(module: &IrModule, kind: EcmaSemanticSymbolKind) -> bool {
    match kind {
        EcmaSemanticSymbolKind::LocaleEnum => !module.enums().is_empty(),
        EcmaSemanticSymbolKind::LocaleVariable => !module.variables().is_empty(),
        EcmaSemanticSymbolKind::LocaleForm => !module.forms().is_empty(),
        EcmaSemanticSymbolKind::LocaleFunction => !module.functions().is_empty(),
    }
}

fn ordered_sources(
    ids: &[SourceId],
    sources: &[EcmaSource],
) -> Result<Vec<EcmaSource>, EcmaCodegenError> {
    let mut records = BTreeMap::new();
    for source in sources {
        if records.insert(source.id, source).is_some() {
            return Err(EcmaCodegenError::DuplicateMessageSource {
                source_id: source.id,
            });
        }
    }
    ids.iter()
        .map(|id| {
            records
                .get(id)
                .map(|item| (*item).clone())
                .ok_or(EcmaCodegenError::MissingMessageSource { source_id: *id })
        })
        .collect()
}

fn schema_types_for_symbol(schema: &IrModule, locale: &IrModule) -> Vec<String> {
    let mut names = BTreeSet::new();
    for function in locale.functions() {
        for parameter in &function.parameters {
            collect_schema_type(schema, &parameter.ty, &mut names);
        }
    }
    for form in locale.forms() {
        for variant in &form.variants {
            collect_form_types(schema, &variant.entries, &mut names);
        }
    }
    names
        .into_iter()
        .map(|name| safe_type_identifier(&name))
        .collect()
}

fn collect_schema_type(schema: &IrModule, ty: &str, names: &mut BTreeSet<String>) {
    if let Some(alias) = schema.type_aliases().iter().find(|item| item.name == ty) {
        if names.insert(alias.name.clone()) {
            collect_schema_type(schema, &alias.target, names);
        }
    } else if schema.enums().iter().any(|item| item.name == ty) {
        names.insert(ty.to_owned());
    }
}
fn collect_form_types(schema: &IrModule, entries: &[IrFormEntry], names: &mut BTreeSet<String>) {
    for entry in entries {
        if let IrFormEntry::Attribute {
            parameters, value, ..
        } = entry
        {
            for parameter in parameters {
                collect_schema_type(schema, &parameter.ty, names);
            }
            if let IrValue::Object(children) = value {
                collect_form_types(schema, children, names);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        compile_bundler_message_artifact_module, compile_bundler_message_module,
        compile_bundler_semantic_module, EcmaLocaleModule, EcmaProjectOptions, EcmaSource,
    };
    use linguini_ir::{lower_locale_typed as lower_locale, lower_schema_typed as lower_schema};
    use linguini_syntax::{parse_locale_in, parse_schema_in};

    fn project(schema: &str, locale: &str) -> ValidatedEcmaProject<'static> {
        let schema = Box::leak(Box::new(lower_schema(
            &parse_schema_in(schema, SourceId(11)).expect("schema"),
        )));
        let locales = Box::leak(Box::new(vec![EcmaLocaleModule {
            locale: "en".to_owned(),
            module: lower_locale(&parse_locale_in(locale, SourceId(12)).expect("locale")),
        }]));
        ValidatedEcmaProject::try_new(
            schema,
            locales,
            &EcmaProjectOptions {
                base_locale: Some("en".to_owned()),
                ..EcmaProjectOptions::default()
            },
        )
        .expect("project")
    }

    fn sources(schema: &str, locale: &str) -> Vec<EcmaSource> {
        vec![
            EcmaSource::new(SourceId(11), "schema.lgs", schema),
            EcmaSource::new(SourceId(12), "en.lgl", locale),
        ]
    }

    #[test]
    fn shared_symbol_has_one_deterministic_artifact_and_physical_leaves_import_it() {
        let schema = "first\nsecond\n";
        let locale = "let shared = Common\nfirst = {shared}\nsecond = {shared}\n";
        let project = project(schema, locale);
        let artifacts = project.semantic_artifacts().expect("artifacts");
        assert_eq!(artifacts.len(), 1);
        let artifact = &artifacts[0];
        assert_eq!(artifact.kind, EcmaSemanticSymbolKind::LocaleVariable);
        assert_eq!(artifact.name, "shared");
        assert!(artifact
            .module_path
            .starts_with("bundler/semantic/en/variable/x"));
        assert_eq!(artifacts, project.semantic_artifacts().expect("repeat"));

        let message_artifacts = project.message_artifacts().expect("messages");
        assert!(message_artifacts
            .iter()
            .all(|message| message.semantic_imports
                == vec![EcmaSemanticImport {
                    kind: artifact.kind,
                    name: artifact.name.clone(),
                    binding: artifact.binding.clone(),
                    module_path: artifact.module_path.clone(),
                    import_path: relative_import(&message.module_path, &artifact.module_path),
                    source_ids: artifact.source_ids.clone(),
                    type_only: false,
                }]));

        let first = message_artifacts
            .iter()
            .find(|item| item.message == "first")
            .unwrap();
        let compiled =
            compile_bundler_message_artifact_module(&project, first, &sources(schema, locale))
                .expect("message");
        assert!(compiled.code.contains(&format!(
            "import {{ shared }} from \"{}.js\";",
            first.semantic_imports[0].import_path
        )));
        assert!(!compiled.code.contains("const shared ="));

        let semantic =
            compile_bundler_semantic_module(&project, artifact, &sources(schema, locale))
                .expect("semantic");
        assert!(semantic.code.contains("export const shared = \"Common\";"));
        assert_eq!(semantic.code.matches("export ").count(), 1);
        assert!(semantic.source_map.contains("en.lgl"));
        assert!(semantic.source_map.contains("\"mappings\":\"AAAA\""));

        let relocated = compile_bundler_message_module(
            &project,
            "en",
            "first",
            "leaf.js",
            "../../shared",
            "../../locales/en/_runtime",
            &sources(schema, locale),
        )
        .expect("relocated legacy caller");
        assert!(relocated
            .code
            .contains("from \"../../bundler/semantic/en/variable/"));
    }

    #[test]
    fn javascript_semantic_leaf_reuses_target_aware_symbol_emission() {
        let schema = "root(value: Number)\n";
        let locale = "fn Render(value: Number) { _ => {value @number} }\nroot = {Render(value)}\n";
        let project = project(schema, locale);
        let artifact = project
            .semantic_artifacts()
            .expect("artifacts")
            .into_iter()
            .find(|artifact| artifact.name == "Render")
            .expect("Render artifact");

        let compiled =
            compile_bundler_semantic_module(&project, &artifact, &sources(schema, locale))
                .expect("JavaScript semantic module");

        assert!(compiled.code.contains("export function Render(value)"));
        assert!(compiled.code.contains("formatNumber(value)"));
        assert!(compiled
            .code
            .contains("from \"../../../../locales/en/_runtime.js\""));
        assert!(!compiled.code.contains(": number"));
        assert!(!compiled.code.contains(": string"));
        assert!(!compiled.code.contains("import type"));
        assert!(!compiled.code.contains(" as const"));
        assert!(compiled.code.ends_with(&format!(
            "//# sourceMappingURL={}\n",
            artifact.output_file_name.replace(".js", ".js.map")
        )));
    }

    #[test]
    fn semantic_modules_use_direct_edges_and_exact_runtime_helpers() {
        let schema = "root(value: Number)\n";
        let locale = "let prefix = Total\nfn Render(value: Number) { _ => {prefix}: {value @number} }\nroot = {Render(value)}\n";
        let project = project(schema, locale);
        let artifacts = project.semantic_artifacts().expect("artifacts");
        let function = artifacts
            .iter()
            .find(|item| item.kind == EcmaSemanticSymbolKind::LocaleFunction)
            .unwrap();
        assert_eq!(function.imports.len(), 1);
        assert_eq!(function.imports[0].name, "prefix");
        let compiled =
            compile_bundler_semantic_module(&project, function, &sources(schema, locale))
                .expect("function");
        assert!(compiled.code.contains("import { prefix }"));
        assert!(compiled.code.contains("import { formatNumber }"));
        assert!(!compiled.code.contains("formatCurrency"));
        assert!(!compiled.code.contains("const prefix ="));
        assert_eq!(compiled.code.matches("export ").count(), 1);

        let message = project.message_artifacts().expect("messages").remove(0);
        let physical = compile_bundler_message_module(
            &project,
            "en",
            "root",
            &message.output_file_name,
            &message.shared_import_path,
            &message.runtime_import_path,
            &sources(schema, locale),
        )
        .expect("physical message");
        assert!(physical.code.contains("import { Render }"));
        assert!(!physical.code.contains("function Render("));
        assert!(!physical.code.contains("const prefix ="));
    }

    #[test]
    fn physical_form_is_imported_and_locale_enum_dependency_is_type_only() {
        let schema = "enum Fruit { apple }\nroot(fruit: Fruit)\n";
        let locale = "enum Gender { male, other }\nimpl Fruit { apple { Gender = male } }\nfn choose(Gender) {\n  male => Male\n  other => Other\n}\nroot = {choose(fruit.Gender)}\n";
        let project = project(schema, locale);
        let artifacts = project.semantic_artifacts().expect("artifacts");
        let form = artifacts
            .iter()
            .find(|item| item.kind == EcmaSemanticSymbolKind::LocaleForm)
            .expect("form");
        let locale_enum = artifacts
            .iter()
            .find(|item| item.kind == EcmaSemanticSymbolKind::LocaleEnum)
            .expect("locale enum");
        let function = artifacts
            .iter()
            .find(|item| item.kind == EcmaSemanticSymbolKind::LocaleFunction)
            .expect("function");
        assert!(function
            .imports
            .iter()
            .any(|dependency| { dependency.name == locale_enum.name && dependency.type_only }));
        let message = project.message_artifacts().expect("messages").remove(0);
        let physical = compile_bundler_message_module(
            &project,
            "en",
            "root",
            &message.output_file_name,
            &message.shared_import_path,
            &message.runtime_import_path,
            &sources(schema, locale),
        )
        .expect("physical");
        assert!(physical
            .code
            .contains(&format!("import * as {} from", form.binding)));
        assert!(!physical.code.contains(&format!("const {} =", form.binding)));
        let enum_module =
            compile_bundler_semantic_module(&project, locale_enum, &sources(schema, locale))
                .expect("enum module");
        assert!(enum_module
            .code
            .contains("@typedef {\"male\" | \"other\"} Gender"));
        assert_eq!(enum_module.code.matches("export ").count(), 1);

        let javascript_enum =
            compile_bundler_semantic_module(&project, locale_enum, &sources(schema, locale))
                .expect("JavaScript enum module");
        assert!(javascript_enum
            .code
            .contains("/** @typedef {\"male\" | \"other\"} Gender */"));
        let javascript_function =
            compile_bundler_semantic_module(&project, function, &sources(schema, locale))
                .expect("JavaScript function module");
        assert!(javascript_function
            .code
            .contains("/** @typedef {\"male\" | \"other\"} Gender */"));
        assert!(!javascript_function.code.contains("import type"));
    }

    #[test]
    fn inline_binding_preserves_parameter_type_for_form_dependencies() {
        let schema = "enum Fruit { apple }\nroot(fruit: Fruit)\n";
        let locale = "impl Fruit { apple { label = Apple } }\nroot = {fn(alias: fruit) { _ => {alias.label} }}\n";
        let project = project(schema, locale);
        let form = project
            .semantic_artifacts()
            .expect("artifacts")
            .into_iter()
            .find(|item| item.kind == EcmaSemanticSymbolKind::LocaleForm)
            .expect("form");
        let message = project.message_artifacts().expect("messages").remove(0);

        let helper = project
            .semantic_artifacts()
            .expect("artifacts")
            .into_iter()
            .find(|artifact| artifact.name == "root_inline")
            .expect("lifted inline function");
        assert!(message
            .semantic_imports
            .iter()
            .any(|dependency| dependency.module_path == helper.module_path));
        assert!(!message
            .semantic_imports
            .iter()
            .any(|dependency| dependency.module_path == form.module_path));
        assert!(helper
            .imports
            .iter()
            .any(|dependency| dependency.module_path == form.module_path));
        let compiled = compile_bundler_semantic_module(&project, &helper, &sources(schema, locale))
            .expect("inline helper");
        assert!(compiled
            .code
            .contains(&format!("import * as {} from", form.binding)));
        assert!(!compiled.code.contains(&format!("const {} =", form.binding)));
        let message =
            compile_bundler_message_artifact_module(&project, &message, &sources(schema, locale))
                .expect("message");
        assert!(message.code.contains("root_inline(fruit)"));
    }

    #[test]
    fn literal_symbol_names_do_not_create_false_dependencies() {
        let schema = "root\n";
        let locale = "let unused = ignored\nroot = unused selectBranch formatNumber\n";
        let project = project(schema, locale);
        assert!(project.semantic_artifacts().expect("artifacts").is_empty());
        assert!(project.message_artifacts().expect("messages")[0]
            .semantic_imports
            .is_empty());
    }

    #[test]
    fn long_names_are_portable_and_semantic_cycles_are_rejected() {
        let long_name = "a".repeat(400);
        let path = semantic_module_path("en", EcmaSemanticSymbolKind::LocaleVariable, &long_name)
            .expect("portable path");
        assert!(path.len() <= MAX_PORTABLE_PATH_BYTES);
        assert!(path.is_ascii());
        assert_eq!(
            path,
            semantic_module_path("en", EcmaSemanticSymbolKind::LocaleVariable, &long_name).unwrap()
        );

        let make = |name: &str, dependency: &str| EcmaSemanticArtifact {
            locale: "en".into(),
            kind: EcmaSemanticSymbolKind::LocaleVariable,
            name: name.into(),
            binding: name.into(),
            module_path: format!("{name}.js"),
            source_map_path: format!("{name}.js.map"),
            output_file_name: format!("{name}.js"),
            shared_import_path: "./shared".into(),
            runtime_module_path: "locales/en/_runtime.js".into(),
            runtime_import_path: "./runtime".into(),
            source_ids: vec![],
            imports: vec![EcmaSemanticImport {
                kind: EcmaSemanticSymbolKind::LocaleVariable,
                name: dependency.into(),
                binding: dependency.into(),
                module_path: format!("{dependency}.js"),
                import_path: format!("./{dependency}"),
                source_ids: vec![],
                type_only: false,
            }],
        };
        assert!(matches!(
            validate_cycles(&[make("a", "b"), make("b", "a")]),
            Err(EcmaCodegenError::SemanticDependencyCycle { .. })
        ));
    }

    #[test]
    fn semantic_source_ids_include_nested_values_from_other_sources() {
        let locale = lower_locale(
            &parse_locale_in("impl Fruit { apple { label = Apple } }\n", SourceId(20))
                .expect("locale"),
        );
        let locale = IrModuleBuilder::seeded(&locale)
            .update_forms(|form| {
                for variant in &mut form.variants {
                    for entry in &mut variant.entries {
                        if let IrFormEntry::Attribute {
                            value: IrValue::Text(text),
                            ..
                        } = entry
                        {
                            text.span.source = SourceId(21);
                        }
                    }
                }
            })
            .build()
            .expect("cross-source fixture preserves unique declaration names");

        assert_eq!(
            symbol_source_ids(&locale, EcmaSemanticSymbolKind::LocaleForm, "Fruit"),
            vec![SourceId(20), SourceId(21)]
        );
    }
}

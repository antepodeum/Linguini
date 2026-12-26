use crate::{Diagnostic, NamedSpan};
use linguini_syntax::{LocaleDeclaration, LocaleFile, SchemaFile, Span};
use std::collections::{btree_map::Entry, BTreeMap};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReferenceNode {
    pub name: String,
    pub references: Vec<NamedSpan>,
    pub span: Span,
}

impl ReferenceNode {
    pub fn new(name: impl Into<String>, references: Vec<NamedSpan>, span: Span) -> Self {
        Self {
            name: name.into(),
            references,
            span,
        }
    }
}

pub(crate) fn global_reference_errors(
    schemas: &[SchemaFile],
    locale: &LocaleFile,
    inherited: &[&LocaleDeclaration],
) -> Vec<Diagnostic> {
    let declarations = locale
        .declarations()
        .iter()
        .chain(inherited.iter().copied());
    let local = locale.span().source;
    linguini_ir::global_reference_errors(schemas, declarations)
        .into_iter()
        .filter_map(|error| {
            if error.code == "IR040" {
                let span = error.span.filter(|span| span.source == local)?;
                return Some(
                    Diagnostic::error(error.message, span)
                        .with_code("linguini.unknown_enum_variant"),
                );
            }
            let cycle = error;
            // Report a mixed cycle on a local edge even when its first member is
            // inherited. A wholly inherited cycle belongs to its original locale.
            let span = cycle.span.filter(|span| span.source == local).or_else(|| {
                cycle
                    .related
                    .iter()
                    .find(|edge| edge.span.source == local)
                    .map(|edge| edge.span)
            })?;
            let mut diagnostic =
                Diagnostic::error(cycle.message, span).with_code("linguini.reference_cycle");
            for edge in cycle.related {
                diagnostic = diagnostic.with_related(edge.span, edge.message);
            }
            Some(diagnostic)
        })
        .collect()
}

pub fn detect_reference_cycles(nodes: &[ReferenceNode]) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    let mut graph = BTreeMap::<&str, &ReferenceNode>::new();
    for node in nodes {
        match graph.entry(node.name.as_str()) {
            Entry::Vacant(entry) => {
                entry.insert(node);
            }
            Entry::Occupied(first) => diagnostics.push(
                Diagnostic::error(
                    format!("duplicate reference graph node `{}`", node.name),
                    node.span,
                )
                .with_code("linguini.duplicate_reference_node")
                .with_related(first.get().span, "first graph node is here"),
            ),
        }
    }

    let adjacency = graph
        .iter()
        .map(|(&source, node)| {
            (
                source,
                node.references
                    .iter()
                    .map(|target| target.name.as_str())
                    .collect(),
            )
        })
        .collect();
    for component in linguini_core::reference_cycles(&adjacency) {
        let first = *component.first().expect("cycle has at least one node");
        let message = if component.len() == 1 {
            format!("cyclic reference `{first} -> {first}`")
        } else {
            let names = component.iter().copied().collect::<Vec<_>>().join(", ");
            format!("cyclic reference component `{names}`")
        };
        let mut diagnostic =
            Diagnostic::error(message, graph[first].span).with_code("linguini.reference_cycle");
        for source in &component {
            for reference in &graph[source].references {
                if component.contains(reference.name.as_str()) {
                    diagnostic = diagnostic.with_related(
                        reference.span,
                        format!("`{source}` references `{}`", reference.name),
                    );
                }
            }
        }
        diagnostics.push(diagnostic);
    }
    diagnostics
}

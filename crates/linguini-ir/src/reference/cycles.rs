//! Record resolved references during type checking, including individual form properties.

use super::{origin_span, IrModule, IrReferenceError, Span};
use std::collections::BTreeMap;

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(super) enum Symbol {
    Variable(String),
    Function(String),
    Form(FormPath),
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(super) struct FormPath {
    pub owner: String,
    path: Vec<String>,
}

impl FormPath {
    pub fn new(owner: &str, path: &[String]) -> Self {
        Self {
            owner: owner.to_owned(),
            path: path.to_vec(),
        }
    }

    pub fn child(&self, name: &str) -> Self {
        let mut next = self.clone();
        next.path.push(name.to_owned());
        next
    }
}

impl Symbol {
    fn owner(&self) -> &str {
        match self {
            Self::Variable(name) | Self::Function(name) => name,
            Self::Form(form) => &form.owner,
        }
    }

    fn label(&self) -> String {
        match self {
            Self::Variable(name) => name.clone(),
            Self::Function(name) => format!("{name}()"),
            Self::Form(form) if form.path.is_empty() => format!("{}()", form.owner),
            Self::Form(form) => format!("{}.{}", form.owner, form.path.join(".")),
        }
    }
}

#[derive(Default)]
pub(super) struct References {
    // Message bodies cannot be referenced by another declaration.
    source: Option<Symbol>,
    edges: BTreeMap<Symbol, Vec<(Symbol, Span)>>,
}

impl References {
    pub fn begin(&mut self, source: Symbol) {
        self.source = Some(source);
    }

    pub fn record(&mut self, target: Symbol, span: Span) {
        if let Some(source) = &self.source {
            self.edges
                .entry(source.clone())
                .or_default()
                .push((target, span));
        }
    }

    pub fn validate(&self, locale: &IrModule, errors: &mut Vec<IrReferenceError>) {
        let graph = self
            .edges
            .iter()
            .map(|(source, edges)| (source, edges.iter().map(|(target, _)| target).collect()))
            .collect();
        for members in linguini_core::reference_cycles(&graph) {
            let names = members.iter().map(|node| node.label()).collect::<Vec<_>>();
            let primary = members
                .first()
                .and_then(|node| origin_span(locale, node.owner()));
            let mut error = IrReferenceError::new(
                "IR033",
                format!("cyclic reference component `{}`", names.join(", ")),
                primary,
            );
            for &source in &members {
                for (target, span) in &self.edges[source] {
                    if members.contains(target) {
                        error = error.related(
                            *span,
                            format!("`{}` references `{}`", source.label(), target.label()),
                        );
                    }
                }
            }
            errors.push(error);
        }
    }
}

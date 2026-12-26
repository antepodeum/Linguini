//! Plan one insertion per existing parent. Never redeclare an existing message group.
use super::context::declaration_name;
use crate::Replacement;
use linguini_syntax::{LocaleDeclaration, LocaleFile, MessageImplementationGroup, Span};
use std::collections::{BTreeMap, BTreeSet};

/// Insert missing canonical message paths in an existing locale or a new file.
/// Edits use original source offsets and are ordered from the end of the file.
pub fn locale_message_stub_edits(
    file: Option<&LocaleFile>,
    names: &[&str],
) -> Result<Vec<Replacement>, String> {
    let span = file.map_or(Span::new(0, 0), LocaleFile::span);
    Ok(plan(file, span, names)?
        .iter()
        .rev()
        .map(Insertion::replacement)
        .collect())
}

pub(super) struct Insertion<'a> {
    span: Span,
    prefix: &'a str,
    names: Vec<&'a str>,
}

impl<'a> Insertion<'a> {
    pub(super) fn scope(&self) -> &str {
        if self.prefix.is_empty() {
            "file"
        } else {
            self.prefix.trim_end_matches('.')
        }
    }

    fn edit(&self, names: &[&str]) -> Replacement {
        let relative = names.iter().map(|name| &name[self.prefix.len()..]);
        Replacement {
            span: self.span,
            text: stub_text(relative, !self.prefix.is_empty()),
        }
    }

    pub(super) fn replacement(&self) -> Replacement {
        self.edit(&self.names)
    }

    pub(super) fn individual(&self) -> impl Iterator<Item = (&'a str, Replacement)> + '_ {
        self.names.iter().map(|&name| (name, self.edit(&[name])))
    }
}

pub(super) fn plan<'a>(
    file: Option<&LocaleFile>,
    span: Span,
    names: &[&'a str],
) -> Result<Vec<Insertion<'a>>, String> {
    let mut scopes = BTreeMap::new();
    if let Some(file) = file {
        for declaration in file.declarations() {
            let item = match declaration {
                LocaleDeclaration::Override(inner) => inner.as_ref(),
                item => item,
            };
            if let LocaleDeclaration::Group(group) = item {
                collect_group(&mut scopes, "", group);
            } else {
                scopes.insert(declaration_name(item).to_owned(), None);
            }
        }
    }
    let mut edits = BTreeMap::new();
    let requested = names.iter().copied().collect::<BTreeSet<_>>();
    if requested.len() != names.len() {
        return Err("duplicate message in stub request".to_owned());
    }
    for &name in names {
        if name.split('.').any(str::is_empty) {
            return Err(format!("invalid message path `{name}`"));
        }
        let mut prefix = "";
        let mut offset = span.end;
        for (index, _) in name.match_indices('.') {
            if requested.contains(&name[..index]) {
                return Err(format!(
                    "cannot use `{}` as both message and group",
                    &name[..index]
                ));
            }
            match scopes.get(&name[..index]) {
                None => break,
                Some(None) => {
                    return Err(format!(
                        "cannot create group `{}`: name already in use",
                        &name[..index]
                    ))
                }
                Some(Some(end)) => {
                    prefix = &name[..=index];
                    offset = *end;
                }
            }
        }
        if scopes.contains_key(name) {
            return Err(format!("cannot add message `{name}`: name already in use"));
        }
        edits
            .entry(offset)
            .or_insert_with(|| Insertion {
                span: Span::in_source(span.source, offset, offset),
                prefix,
                names: Vec::new(),
            })
            .names
            .push(name);
    }
    Ok(edits.into_values().collect())
}

fn collect_group(
    scopes: &mut BTreeMap<String, Option<usize>>,
    parent: &str,
    group: &MessageImplementationGroup,
) {
    let path = format!("{parent}{}", group.name.value);
    let close = group.span.end.saturating_sub(1);
    scopes.insert(path.clone(), Some(close));
    for message in &group.messages {
        scopes.insert(format!("{path}.{}", message.name.value), None);
    }
    for child in &group.groups {
        collect_group(scopes, &format!("{path}."), child);
    }
}

fn stub_text<'a>(names: impl Iterator<Item = &'a str>, nested: bool) -> String {
    let mut root = StubNode::default();
    for name in names {
        let mut node = &mut root;
        for segment in name.split('.') {
            node = node.children.entry(segment).or_default();
        }
        node.message = true;
    }

    let mut output = String::new();
    if !root.children.is_empty() {
        output.push('\n');
        render_stub_children(&root, usize::from(nested), &mut output);
    }
    output
}

#[derive(Default)]
struct StubNode<'a> {
    message: bool,
    children: BTreeMap<&'a str, StubNode<'a>>,
}

fn render_stub_children(node: &StubNode<'_>, indent: usize, output: &mut String) {
    let prefix = "  ".repeat(indent);
    for (name, child) in &node.children {
        if child.message {
            output.push_str(&format!("{prefix}{name} = TODO\n"));
        }
        if !child.children.is_empty() {
            output.push_str(&format!("{prefix}{name} {{\n"));
            render_stub_children(child, indent + 1, output);
            output.push_str(&format!("{prefix}}}\n"));
        }
    }
}

use super::{parsed_locale, parsed_schema, LinguiniDocument, Symbol};
use linguini_core::{PrimitiveExample, TypeKind};
use linguini_format::SourceKind;
use linguini_syntax::{
    DocComment, LocaleDeclaration, MessageSignature, Name, Parameter, SchemaDeclaration,
    SchemaFile, TextPart, TextPattern,
};
use std::borrow::Cow;
use std::collections::BTreeMap;

type SampleMap<'a> = BTreeMap<&'a str, Cow<'a, str>>;

pub(super) fn symbols(document: &LinguiniDocument) -> Vec<Symbol> {
    match document.kind {
        SourceKind::Schema => parsed_schema(document)
            .and_then(|parsed| parsed.ast.as_ref())
            .map(|file| {
                let samples = schema_sample_values(file);
                file.declarations()
                    .iter()
                    .flat_map(|declaration| schema_declaration_symbols(declaration, &samples))
                    .collect()
            })
            .unwrap_or_default(),
        SourceKind::Locale => parsed_locale(document)
            .and_then(|parsed| parsed.ast.as_ref())
            .map(|file| {
                file.declarations()
                    .iter()
                    .flat_map(|declaration| locale_declaration_symbols(declaration, &document.text))
                    .collect()
            })
            .unwrap_or_default(),
    }
}

fn schema_declaration_symbols(
    declaration: &SchemaDeclaration,
    samples: &SampleMap<'_>,
) -> Vec<Symbol> {
    match declaration {
        SchemaDeclaration::Enum(item) => vec![symbol(&item.name, "enum", &item.docs)],
        SchemaDeclaration::TypeAlias(item) => vec![symbol(&item.name, "type", &item.docs)],
        SchemaDeclaration::Message(item) => {
            vec![schema_message_symbol(item, None, samples)]
        }
        SchemaDeclaration::Group(item) => schema_group_symbols(item, None, samples),
    }
}

fn schema_group_symbols(
    group: &linguini_syntax::MessageGroup,
    parent: Option<&str>,
    samples: &SampleMap<'_>,
) -> Vec<Symbol> {
    let path = qualified_name(parent, &group.name.value);
    let mut output = vec![symbol(&group.name, "message group", &group.docs)];
    output.extend(
        group
            .messages
            .iter()
            .map(|message| schema_message_symbol(message, Some(&path), samples)),
    );
    for child in &group.groups {
        output.extend(schema_group_symbols(child, Some(&path), samples));
    }
    output
}

fn locale_declaration_symbols(declaration: &LocaleDeclaration, source: &str) -> Vec<Symbol> {
    match declaration {
        LocaleDeclaration::Enum(item) => vec![symbol(&item.name, "enum", &item.docs)],
        LocaleDeclaration::Variable(item) => vec![symbol(&item.name, "variable", &item.docs)],
        LocaleDeclaration::Form(item) => vec![symbol(&item.name, "impl", &item.docs)],
        LocaleDeclaration::Function(item) => vec![symbol(&item.name, "function", &item.docs)],
        LocaleDeclaration::Message(item) => vec![locale_message_symbol(
            &item.name,
            None,
            &item.docs,
            &item.value,
            source,
        )],
        LocaleDeclaration::Group(item) => locale_group_symbols(item, None, source),
        LocaleDeclaration::Override(inner) => locale_declaration_symbols(inner, source),
    }
}

fn locale_group_symbols(
    group: &linguini_syntax::MessageImplementationGroup,
    parent: Option<&str>,
    source: &str,
) -> Vec<Symbol> {
    let path = qualified_name(parent, &group.name.value);
    let mut output = vec![symbol(&group.name, "message group", &group.docs)];
    output.extend(group.messages.iter().map(|message| {
        locale_message_symbol(
            &message.name,
            Some(&path),
            &message.docs,
            &message.value,
            source,
        )
    }));
    for child in &group.groups {
        output.extend(locale_group_symbols(child, Some(&path), source));
    }
    output
}

fn symbol(name: &Name, detail: &str, docs: &[DocComment]) -> Symbol {
    Symbol {
        name: name.value.clone(),
        detail: detail.to_owned(),
        span: name.span,
        docs: docs.iter().map(|doc| doc.text.trim().to_owned()).collect(),
        preview: None,
    }
}

fn schema_message_symbol(
    message: &MessageSignature,
    group: Option<&str>,
    samples: &SampleMap<'_>,
) -> Symbol {
    let mut symbol = symbol(&message.name, "message", &message.docs);
    let display_name = qualified_name(group, &message.name.value);
    symbol.preview = Some(schema_message_preview(
        &display_name,
        &message.parameters,
        samples,
    ));
    symbol
}

fn locale_message_symbol(
    name: &Name,
    group: Option<&str>,
    docs: &[DocComment],
    value: &TextPattern,
    source: &str,
) -> Symbol {
    let mut symbol = symbol(name, "message", docs);
    let display_name = qualified_name(group, &name.value);
    symbol.preview = Some(format!("{display_name} -> {}", text_preview(value, source)));
    symbol
}

fn schema_message_preview(name: &str, parameters: &[Parameter], samples: &SampleMap<'_>) -> String {
    let arguments = parameters
        .iter()
        .map(|parameter| {
            format!(
                "{}: {}",
                parameter.name.value,
                samples
                    .get(parameter.ty.value.as_str())
                    .map(Cow::as_ref)
                    .unwrap_or("sample")
            )
        })
        .collect::<Vec<_>>()
        .join(", ");
    format!("{name}({arguments})")
}

fn schema_sample_values(file: &SchemaFile) -> SampleMap<'_> {
    let mut samples: BTreeMap<_, _> = TypeKind::all()
        .iter()
        .map(|kind| {
            let value = match kind.examples()[0] {
                PrimitiveExample::Text(text) => Cow::Owned(format!("{text:?}")),
                PrimitiveExample::Number(number) => Cow::Borrowed(number),
                PrimitiveExample::Boolean(value) => {
                    Cow::Borrowed(if value { "true" } else { "false" })
                }
            };
            (kind.as_str(), value)
        })
        .collect();
    let mut aliases = BTreeMap::new();
    for declaration in file.declarations() {
        match declaration {
            SchemaDeclaration::Enum(item) => {
                if let Some(first) = item.variants.first() {
                    samples
                        .entry(&item.name.value)
                        .or_insert(Cow::Borrowed(&first.value));
                }
            }
            SchemaDeclaration::TypeAlias(item) => {
                if TypeKind::from_name(&item.name.value).is_none() {
                    aliases.insert(item.name.value.as_str(), item.target.value.as_str());
                }
            }
            SchemaDeclaration::Message(_) | SchemaDeclaration::Group(_) => {}
        }
    }

    // Consume each alias once, including cycles in an unfinished document.
    while let Some((name, mut target)) = aliases.pop_first() {
        let mut path = vec![name];
        while let Some(next) = aliases.remove(target) {
            path.push(target);
            target = next;
        }
        let sample = samples
            .get(target)
            .cloned()
            .unwrap_or(Cow::Borrowed("sample"));
        samples.extend(path.into_iter().map(|name| (name, sample.clone())));
    }
    samples
}

fn text_preview(value: &TextPattern, source: &str) -> String {
    value
        .parts
        .iter()
        .map(|part| match part {
            TextPart::Text(text) => text.value.as_str(),
            TextPart::Placeholder(placeholder) => {
                &source[placeholder.span.start..placeholder.span.end]
            }
        })
        .collect()
}

fn qualified_name(group: Option<&str>, name: &str) -> String {
    match group {
        Some(group) => format!("{group}.{name}"),
        None => name.to_owned(),
    }
}

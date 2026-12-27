use super::*;

fn complete(source: &str) -> Vec<crate::CompletionCandidate> {
    let schema = LinguiniDocument::new(
        "file:///schema/shop.lgs",
        "lgs",
        "title(artist: String)\nouter { inner { title(customer: String, count: Number)\ndesc(day: Date) } }",
    ).with_source_identity("shop", None);
    let offset = source.find('|').unwrap();
    let locale =
        LinguiniDocument::new("file:///locale/shop/en.lgl", "lgl", source.replace('|', ""))
            .with_source_identity("shop", Some("en".to_owned()));
    completion_candidates_with_workspace(&locale, offset, [schema])
}

#[test]
fn nested_message_parameters_are_available_while_typing() {
    for body in [
        "{|}",
        "{|",
        "{cu|",
        "{cu|}",
        "{c|ustomer}",
        "{count} {c|",
        "🙂{\n c|ustomer\n}",
        "🙂{{{c|",
        "\"\"\"\n {|\n\"\"\"",
        "raw\"\"\"\n 🙂{cu|stomer}\n\"\"\"",
        "{fn(Plural(count)) {\n one => {c|ustomer}\n _ => text\n}}",
        "{fn(Plural(count)) {\n one => {|",
        "\"\"\"\n{fn(Plural(count)) {\n one => {cu|\n _ => text\n}}\n\"\"\"",
        "raw\"\"\"\n{fn(Plural(count)) {\n one => {|}\n _ => text\n}}\n\"\"\"",
        "{fn(Plural(count)) {\n one => \"\"\"\n {cu|\n\"\"\"\n _ => text\n}}",
    ] {
        let source = format!(
            "title = {{artist}}\nouter {{\n inner {{\n title = {body}\n desc = {{day}}\n }}\n}}\n"
        );
        let items = complete(&source);
        for (name, detail) in [
            ("customer", "parameter: String"),
            ("count", "parameter: Number"),
        ] {
            assert!(
                items
                    .iter()
                    .any(|item| item.label == name && item.detail.as_deref() == Some(detail)),
                "{source}: {items:?}"
            );
        }
        assert!(
            !items
                .iter()
                .any(|item| matches!(item.label.as_str(), "day" | "artist" | "cu" | "x" | "impl")),
            "{source}: {items:?}"
        );
    }
}

#[test]
fn literal_braces_and_closed_placeholders_do_not_request_parameters() {
    for source in [
        "title = {{|",
        "title = {{escaped|",
        "title = {artist} {{|",
        "title = {artist}|",
        "title = \"brace {|\"",
        "title = {some(\"open {|",
        "title = {some(\"open {|\")}",
        "title = raw\"\"\"\n {{|\n\"\"\"",
        "// {|\ntitle = {artist}",
    ] {
        let items = complete(source);
        assert!(
            !items.iter().any(|item| item.label == "artist"),
            "{source}: {items:?}"
        );
    }
}

#[test]
fn named_and_inline_parameters_belong_only_to_their_bodies() {
    for body in [
        "fn Show(local: String) {\n _ => {loc|al}\n}",
        "fn Show(local: String) {\n _ => {|",
        "title = {fn(local: artist) { _ => {loc|al} }}",
        "title = {fn(local: artist) { _ => {|",
    ] {
        let source = format!("fn Other(unrelated: String) {{\n _ => {{unrelated}}\n}}\n{body}");
        let items = complete(&source);
        assert!(
            items.iter().any(|item| item.label == "local"),
            "{source}: {items:?}"
        );
        assert!(
            !items.iter().any(|item| item.label == "unrelated"),
            "{source}: {items:?}"
        );
    }
}

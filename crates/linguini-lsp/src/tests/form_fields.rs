use super::*;

fn schema() -> LinguiniDocument {
    LinguiniDocument::new(
        "file:///schema/shop.lgs",
        "linguini-schema",
        "enum Fruit { apple }\nenum Tone { formal, casual }\ntype Voice = Tone\ntype Style = Voice\n",
    )
    .with_source_identity("shop", None)
}

fn locale(tag: &str, text: &str) -> LinguiniDocument {
    LinguiniDocument::new(format!("file:///shop/{tag}.lgl"), "linguini-locale", text)
        .with_source_identity("shop", Some(tag.into()))
}

fn check(source: &str, field: &str, expected: &[&str], replacement: &str) {
    let offset = source.find('|').unwrap();
    let document = locale("fr", &source.replace('|', "")).with_locale_fallbacks(["en".to_owned()]);
    let workspace = [
        schema(),
        locale("en", "enum Mood { happy, sad }\n"),
        locale("es", "enum Mood { unrelated }\n"),
        LinguiniDocument::new(
            "file:///schema/other.lgs",
            "linguini-schema",
            "enum Other { unrelated }\n",
        )
        .with_source_identity("other", None),
    ];
    let items = completion_candidates_with_workspace(&document, offset, workspace);
    assert_eq!(
        items
            .iter()
            .map(|item| item.label.as_str())
            .collect::<Vec<_>>(),
        expected,
        "{source}"
    );
    for item in items {
        assert_eq!(item.kind, CompletionKind::EnumMember);
        assert!(item.detail.unwrap().contains(field));
        let edit = item.edit.unwrap();
        assert_eq!(&document.text[edit.span.start..edit.span.end], replacement);
        assert_eq!(edit.new_text, item.label);
        assert!((edit.span.start..=edit.span.end).contains(&offset));
    }
}

#[test]
fn assignments_use_the_declared_enum_and_replace_the_whole_member() {
    for name in ["Tone", "Voice", "Style"] {
        for (input, replaced) in [
            ("|", ""),
            ("  |", ""),
            (" ca|", "ca"),
            (" for|ml  ", "forml"),
            (" \"ca|sl\"", "casl"),
        ] {
            let source = format!("// 🍏\r\nimpl Fruit {{ apple {{ {name} ={input}\r\n}}\r\n}}");
            check(&source, name, &["formal", "casual"], replaced);
        }
    }
}

#[test]
fn local_and_inherited_domains_follow_the_active_locale() {
    check(
        "override impl Fruit { apple { display { Mood = ha|\n}\n}\n}",
        "Mood",
        &["happy", "sad"],
        "ha",
    );
    check(
        "override enum Mood { quiet }\nimpl Fruit { apple { Mood = |\n}\n}",
        "Mood",
        &["quiet"],
        "",
    );
    check(
        "enum Mood { quiet }\nimpl Fruit { apple { Mood = qu|",
        "Mood",
        &["quiet"],
        "qu",
    );
    check(
        "impl Fruit { apple { Tone = 🍏|\n}\n}",
        "Tone",
        &["formal", "casual"],
        "🍏",
    );
}

#[test]
fn foreign_enums_and_invalid_cursor_boundaries_cannot_produce_field_edits() {
    let doc = locale("fr", "impl Fruit { apple { Tone = 🍏\n}\n}");
    let other = schema().with_source_identity("other", None);
    let start = doc.text.find('🍏').unwrap();
    for (offset, source) in [
        (start, other),
        (start + 1, schema()),
        (usize::MAX, schema()),
    ] {
        let items = completion_candidates_with_workspace(&doc, offset, [source]);
        assert!(items.iter().all(|item| item.edit.is_none()));
    }
}

#[test]
fn a_similar_name_outside_a_form_field_is_not_an_enum_assignment() {
    for source in [
        "Tone = fo|\n",
        "let Tone = fo|\n",
        "greeting = Tone = fo|\n",
        "impl Fruit { apple { label = Tone = fo|\n}\n}",
        "impl Fruit { apple { Tone = {fo|}\n}\n}",
        "impl Fruit { apple { Tone = fo|{name}\n}\n}",
        "impl Fruit { apple { Tone = |raw\"\"\"foo\"\"\"\n}\n}",
        "impl Fruit { apple { Tone = raw\"\"\"fo|\"\"\"\n}\n}",
    ] {
        let doc = locale("fr", &source.replace('|', ""));
        let items =
            completion_candidates_with_workspace(&doc, source.find('|').unwrap(), [schema()]);
        assert!(items.iter().all(|item| item.label != "formal"), "{source}");
    }
}

#[test]
fn completing_an_open_quote_closes_only_the_member_on_this_line() {
    for value in ["\"", "\"cas"] {
        let source = format!("impl Fruit {{ apple {{ Tone = {value}\n label = 🍏\n}}\n}}");
        let offset = source.find('\n').unwrap();
        let doc = locale("fr", &source);
        let items = completion_candidates_with_workspace(&doc, offset, [schema()]);
        let edit = items
            .into_iter()
            .find(|item| item.label == "casual")
            .unwrap()
            .edit
            .unwrap();
        let mut applied = source.clone();
        applied.replace_range(edit.span.start..edit.span.end, &edit.new_text);
        assert_eq!(applied, source.replacen(value, "\"casual\"", 1));
    }
}

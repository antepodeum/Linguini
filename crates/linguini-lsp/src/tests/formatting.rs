use super::*;
use linguini_core::{
    formatting::{FormatterOption, NumberStyle},
    FormatterKind,
};

fn complete(source: &str, language: &str) -> Vec<super::super::CompletionCandidate> {
    let offset = source.find('|').expect("cursor");
    let document = LinguiniDocument::new("file:///shop.lgl", language, source.replace('|', ""));
    completion_candidates_with_workspace(&document, offset, [])
}

#[test]
fn malformed_escapes_leave_the_next_formatter_editable() {
    for (language, source) in [
        (
            "linguini-locale",
            "bad = \"🍎\\u{41\"\r\nnext = {amount @currency(code = |)}\r\n",
        ),
        (
            "linguini-schema",
            concat!(
                "type Bad = Date @date(skeleton = \"\\u{41\")\n",
                "type Money = Number @currency(code = |)\n",
            ),
        ),
    ] {
        let items = complete(source, language);
        assert!(items.iter().any(|item| item.label == "EUR"), "{source}");
        let document = LinguiniDocument::new("linguini:error", language, source.replace('|', ""));
        let errors = diagnostics(&document);
        let error = errors
            .iter()
            .find(|d| d.message.contains("unterminated Unicode escape"))
            .expect("escape diagnostic");
        let span = error.source_span.unwrap();
        assert_eq!(&source[span.start..span.end], "\\u{41");
        let (line, start) = document.position(source.find("currency").unwrap());
        assert!(semantic_tokens(&document)
            .iter()
            .any(|token| token.line == line && token.start == start && token.length == 8));
    }
}

#[test]
fn formatter_completion_uses_shared_domains_in_schema_and_locale_sources() {
    for source in ["root = {value @|}\n", "root = {value @nu|}\n"] {
        let labels = complete(source, "linguini-locale")
            .into_iter()
            .map(|item| item.label)
            .collect::<Vec<_>>();
        assert_eq!(
            labels,
            FormatterKind::all()
                .iter()
                .map(|kind| kind.as_str().to_owned())
                .collect::<Vec<_>>()
        );
    }
    for (language, source) in [
        ("linguini-locale", "root = {value @number(style = \"|\")}\n"),
        (
            "linguini-schema",
            "type Amount = Number @number(style = \"|\")\n",
        ),
        (
            "linguini-locale",
            "root = {value @number(style = \"per|\")}\n",
        ),
        ("linguini-locale", "root = {value @number(style = per|)}\n"),
        ("linguini-schema", "type Rate = Number @number(style = |)\n"),
    ] {
        let items = complete(source, language);
        assert_eq!(
            items
                .iter()
                .map(|item| item.label.as_str())
                .collect::<Vec<_>>(),
            NumberStyle::spellings()
        );
        assert!(items
            .iter()
            .all(|item| item.kind == CompletionKind::EnumMember
                && item.detail.as_deref() == Some(FormatterOption::NumberStyle.expected())));
    }
    for (name, values) in [
        ("display", FormatterOption::CurrencyDisplay.values()),
        ("usage", FormatterOption::CurrencyUsage.values()),
        ("style", FormatterOption::CurrencyStyle.values()),
        ("accounting", FormatterOption::Accounting.values()),
    ] {
        let items = complete(
            &format!("root = {{value @currency(code = \"EUR\", {name} = \"|\")}}\n"),
            "linguini-locale",
        );
        assert_eq!(
            items
                .iter()
                .map(|item| item.label.as_str())
                .collect::<Vec<_>>(),
            values
        );
    }
    for option in FormatterOption::for_kind(&FormatterKind::Date) {
        if option.values().is_empty() {
            continue;
        }
        let items = complete(
            &format!("root = {{date @date({} = |)}}\n", option.name()),
            "linguini-locale",
        );
        assert_eq!(
            items
                .iter()
                .map(|item| item.label.as_str())
                .collect::<Vec<_>>(),
            option.values()
        );
    }
}

#[test]
fn named_zone_completion_inserts_a_valid_formatter_value() {
    for (source, previous, replacement) in [
        (
            "root = {date @date(time_zone = |)}\n",
            "",
            "\"America/New_York\"",
        ),
        (
            "root = {date @date(time_zone = Amer|)}\n",
            "Amer",
            "\"America/New_York\"",
        ),
        (
            "root = {date @date(time_zone = \"America/N|\")}\n",
            "America/N",
            "America/New_York",
        ),
    ] {
        let candidate = complete(source, "linguini-locale")
            .into_iter()
            .find(|candidate| candidate.label == "America/New_York")
            .unwrap();
        let edit = candidate.edit.unwrap();
        let mut text = source.replace('|', "");
        assert_eq!(&text[edit.span.start..edit.span.end], previous);
        assert_eq!(edit.new_text, replacement);
        text.replace_range(edit.span.start..edit.span.end, &edit.new_text);
        assert_eq!(
            text,
            "root = {date @date(time_zone = \"America/New_York\")}\n"
        );
    }
}

#[test]
fn formatter_completion_respects_selected_fields_and_opaque_text() {
    let items = complete("root = {value @number(style = |)}\n", "linguini-locale");
    assert_eq!(
        items
            .iter()
            .map(|item| item.label.as_str())
            .collect::<Vec<_>>(),
        NumberStyle::spellings()
    );
    let items = complete(
        "root = {date @date(skeleton = \"yMd\", |)}\n",
        "linguini-locale",
    );
    assert_eq!(
        items
            .iter()
            .map(|item| item.label.as_str())
            .collect::<Vec<_>>(),
        ["calendar", "time_zone"]
    );
    let items = complete(
        "type Day = Date @date(\n style = \"long\", |)\n",
        "linguini-schema",
    );
    assert_eq!(
        items
            .iter()
            .map(|item| item.label.as_str())
            .collect::<Vec<_>>(),
        ["time_style", "calendar", "time_zone"]
    );
    for source in [
        "root = {value @currency(code = |)}\n",
        "root = {value @currency(code = EU|)}\n",
        "root = {value @currency(code = \"|\")}\n",
    ] {
        let values = complete(source, "linguini-locale");
        assert_eq!(
            values
                .iter()
                .map(|item| item.label.as_str())
                .collect::<Vec<_>>(),
            linguini_cldr::compiled_currency_codes().collect::<Vec<_>>()
        );
        for code in ["EUR", "USD", "RUB"] {
            assert!(values.iter().any(|item| item.label == code));
        }
    }
    for source in [
        "root = email@|\n",
        "root = \"@number(style = \\\"|\\\")\"\n",
        "root = {value @number} |\n",
    ] {
        assert!(
            complete(source, "linguini-locale")
                .iter()
                .all(|item| item.detail.as_deref() != Some("formatter")),
            "{source}"
        );
    }
}

#[test]
fn skeleton_completion_uses_the_annotations_calendar_and_source_locale() {
    fn labels(uri: &str, language: &str, source: &str, locale: Option<&str>) -> Vec<String> {
        let offset = source.find('|').unwrap();
        let document = LinguiniDocument::new(uri, language, source.replace('|', ""))
            .with_source_identity("shop", locale.map(str::to_owned));
        completion_candidates_with_workspace(&document, offset, [])
            .into_iter()
            .map(|item| item.label)
            .collect()
    }
    let finnish = |source| labels("file:///ja.lgl", "lgl", source, Some("fi"));
    assert!(finnish("day = {d @date(calendar = in|)}")
        .iter()
        .any(|name| name == "indian"));
    assert!(finnish("day = {d @date(calendar = indian, skeleton = |)}")
        .iter()
        .any(|name| name == "yyyyMd"));
    let gregory = finnish("day = {d @date(skeleton = |)}");
    assert!(gregory.iter().any(|name| name == "yMMMMccccd"));
    assert!(gregory.iter().any(|name| name == "yw"));
    for skeleton in [
        "F", "DDD", "XXX", "OOOO", "ZZZZ", "xxxxx", "V", "VV", "VVV", "VVVV", "jm", "Jm", "Cm",
        "z", "zz", "zzz", "zzzz", "v", "vvvv", "m", "s", "e", "ee", "eeee", "cccc", "cccccc",
        "EEEE", "S", "SS", "SSS", "Y", "YY", "YYYY", "G", "GGGG", "GGGGG", "a", "aaaa", "aaaaa",
        "b", "bbbb", "bbbbb", "B", "BBBB", "BBBBB",
    ] {
        assert!(gregory.iter().any(|name| name == skeleton), "{skeleton}");
    }
    assert!(gregory.windows(2).all(|pair| pair[0] < pair[1]));
    assert!(gregory
        .iter()
        .all(|name| name.bytes().all(|byte| byte.is_ascii_alphabetic())));
    assert_eq!(
        finnish("day = {d @date(skeleton = y|, calendar = iso8601)}"),
        gregory
    );
    assert_eq!(
        finnish("day = {d @date(skeleton = |)} {d @date(calendar = japanese)}"),
        gregory
    );
    let japanese = finnish("day = {d @date(calendar = japanese, skeleton = |)}");
    assert!(japanese.iter().any(|name| name == "yyyyMMMMccccd"));
    assert!(!japanese.contains(&"yMMMMccccd".to_owned()));
    assert_eq!(
        finnish(r#"day = {d @date(skeleton = "y|", calendar = "japanese")}"#),
        japanese
    );
    assert!(finnish("day = {d @date(skeleton = |, calendar = unknown)}").is_empty());
    let by_filename = labels(
        "file:///ja.lgl",
        "lgl",
        "day = {d @date(skeleton = |)}",
        None,
    );
    assert!(by_filename.iter().any(|name| name == "yMEEEEd"));
    let schema = labels(
        "file:///shop.lgs",
        "lgs",
        "type Day = Date @date(skeleton = |)",
        None,
    );
    assert!(schema.iter().any(|name| name == "yMd"));
    assert!(!schema.iter().any(|name| name == "yMEEEEd"));
    assert!(labels(
        "file:///zz.lgl",
        "lgl",
        "day = {d @date(skeleton = |)}",
        None
    )
    .is_empty());
}

#[test]
fn option_diagnostics_agree_in_schema_and_locale_documents() {
    for (source, language) in [
        ("type Money = Decimal @currency\n", "linguini-schema"),
        ("root = {value @currency}\n", "linguini-locale"),
    ] {
        let document = LinguiniDocument::new("file:///shop.lgl", language, source);
        let schema = LinguiniDocument::new(
            "file:///shop.lgs",
            "linguini-schema",
            "root(value: Number)\n",
        );
        let errors = diagnostics_with_workspace(&document, [schema]);
        assert!(
            errors
                .iter()
                .any(|error| error.message == "currency formatter requires option `code`"),
            "{source}: {errors:#?}"
        );
    }
}

#[test]
fn invalid_formatter_values_keep_precise_source_spans() {
    for (source, language) in [
        (
            "type Rate = Number @number(style = unknown)\n",
            "linguini-schema",
        ),
        (
            "root = {value @number(style = unknown)}\n",
            "linguini-locale",
        ),
    ] {
        let document = LinguiniDocument::new("file:///shop.lgl", language, source);
        let schema = LinguiniDocument::new(
            "file:///shop.lgs",
            "linguini-schema",
            "root(value: Number)\n",
        );
        let diagnostics = diagnostics_with_workspace(&document, [schema]);
        let error = diagnostics
            .iter()
            .find(|error| error.message.contains("option `style` must be"))
            .expect("invalid style");
        let span = error.source_span.expect("source diagnostic");
        assert_eq!(&source[span.start..span.end], "unknown");
    }
}

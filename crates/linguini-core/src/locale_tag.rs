use std::collections::BTreeSet;

/// Validate a BCP 47 language tag and normalize its subtag casing.
///
/// Returns `None` on malformed input. Registry aliases and CLDR fallback
/// are resolved separately during locale lookup.
pub fn normalize_locale_tag(tag: &str) -> Option<String> {
    if tag.is_empty() || !tag.is_ascii() || tag.contains('_') {
        return None;
    }

    if is_grandfathered(tag) {
        return Some(tag.to_ascii_lowercase());
    }

    let subtags = tag.split('-').collect::<Vec<_>>();
    if subtags.iter().any(|part| part.is_empty()) {
        return None;
    }
    if subtags[0].eq_ignore_ascii_case("x") {
        if subtags.len() < 2
            || !subtags[1..]
                .iter()
                .all(|part| valid_alphanumeric(part, 1, 8))
        {
            return None;
        }
        return Some(tag.to_ascii_lowercase());
    }

    let language = subtags[0];
    if !valid_alpha(language, 2, 8) {
        return None;
    }

    let mut canonical = vec![language.to_ascii_lowercase()];
    let mut index = 1;
    if language.len() <= 3 {
        let mut extlang_count = 0;
        while index < subtags.len() && extlang_count < 3 && valid_alpha(subtags[index], 3, 3) {
            canonical.push(subtags[index].to_ascii_lowercase());
            index += 1;
            extlang_count += 1;
        }
    }
    if index < subtags.len() && valid_alpha(subtags[index], 4, 4) {
        let script = subtags[index].to_ascii_lowercase();
        canonical.push(format!(
            "{}{}",
            script[..1].to_ascii_uppercase(),
            &script[1..]
        ));
        index += 1;
    }
    if index < subtags.len()
        && (valid_alpha(subtags[index], 2, 2) || valid_numeric(subtags[index], 3, 3))
    {
        canonical.push(subtags[index].to_ascii_uppercase());
        index += 1;
    }

    let mut variants = BTreeSet::new();
    while index < subtags.len() && valid_variant(subtags[index]) {
        let variant = subtags[index].to_ascii_lowercase();
        if !variants.insert(variant.clone()) {
            return None;
        }
        canonical.push(variant);
        index += 1;
    }

    let mut extensions = BTreeSet::new();
    while index < subtags.len()
        && subtags[index].len() == 1
        && subtags[index]
            .chars()
            .all(|character| character.is_ascii_alphanumeric())
        && !subtags[index].eq_ignore_ascii_case("x")
    {
        let singleton = subtags[index].to_ascii_lowercase();
        if !extensions.insert(singleton.clone()) {
            return None;
        }
        canonical.push(singleton);
        index += 1;
        let start = index;
        while index < subtags.len() && valid_alphanumeric(subtags[index], 2, 8) {
            canonical.push(subtags[index].to_ascii_lowercase());
            index += 1;
        }
        if start == index {
            return None;
        }
    }

    if index < subtags.len() && subtags[index].eq_ignore_ascii_case("x") {
        canonical.push("x".to_owned());
        index += 1;
        let start = index;
        while index < subtags.len() && valid_alphanumeric(subtags[index], 1, 8) {
            canonical.push(subtags[index].to_ascii_lowercase());
            index += 1;
        }
        if start == index {
            return None;
        }
    }

    if index != subtags.len() {
        return None;
    }
    Some(canonical.join("-"))
}

fn valid_alpha(value: &str, min: usize, max: usize) -> bool {
    (min..=max).contains(&value.len())
        && value
            .chars()
            .all(|character| character.is_ascii_alphabetic())
}

fn valid_numeric(value: &str, min: usize, max: usize) -> bool {
    (min..=max).contains(&value.len()) && value.chars().all(|character| character.is_ascii_digit())
}

fn valid_alphanumeric(value: &str, min: usize, max: usize) -> bool {
    (min..=max).contains(&value.len())
        && value
            .chars()
            .all(|character| character.is_ascii_alphanumeric())
}

fn valid_variant(value: &str) -> bool {
    valid_alphanumeric(value, 5, 8)
        || (value.len() == 4
            && value
                .chars()
                .next()
                .is_some_and(|character| character.is_ascii_digit())
            && value
                .chars()
                .all(|character| character.is_ascii_alphanumeric()))
}

fn is_grandfathered(tag: &str) -> bool {
    const TAGS: &[&str] = &[
        "art-lojban",
        "cel-gaulish",
        "en-gb-oed",
        "i-ami",
        "i-bnn",
        "i-default",
        "i-enochian",
        "i-hak",
        "i-klingon",
        "i-lux",
        "i-mingo",
        "i-navajo",
        "i-pwn",
        "i-tao",
        "i-tay",
        "i-tsu",
        "no-bok",
        "no-nyn",
        "sgn-be-fr",
        "sgn-be-nl",
        "sgn-ch-de",
        "zh-guoyu",
        "zh-hakka",
        "zh-min",
        "zh-min-nan",
        "zh-xiang",
    ];
    TAGS.iter().any(|known| tag.eq_ignore_ascii_case(known))
}

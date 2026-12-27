use crate::TextPart;

// The multiline lexer emits each CR, LF or CRLF as a separate text token.
// A placeholder is one piece of content even if its expression spans lines.
fn newline(part: &TextPart) -> bool {
    matches!(part, TextPart::Text(text) if matches!(text.value.as_str(), "\n" | "\r" | "\r\n"))
}

fn blank(line: &[TextPart]) -> bool {
    line.iter()
        .all(|part| matches!(part, TextPart::Text(text) if text.value.trim().is_empty()))
}

fn shared_prefix<'a>(left: &'a str, right: &str) -> &'a str {
    let len = left
        .chars()
        .zip(right.chars())
        .take_while(|(a, b)| a == b)
        .map(|(ch, _)| ch.len_utf8())
        .sum::<usize>();
    &left[..len]
}

fn indentation(parts: &[TextPart]) -> &str {
    parts
        .split(newline)
        .filter(|line| !blank(line))
        .map(|line| match &line[0] {
            TextPart::Placeholder(_) => "",
            TextPart::Text(text) => {
                let value = &text.value;
                &value[..value.len() - value.trim_start().len()]
            }
        })
        .reduce(shared_prefix)
        .unwrap_or_default()
}

pub(super) fn dedent_block(mut parts: Vec<TextPart>) -> Vec<TextPart> {
    let start = parts
        .iter()
        .position(newline)
        .filter(|&i| blank(&parts[..i]))
        .map_or(0, |i| i + 1);
    if let Some(i) = parts.iter().rposition(newline) {
        if i >= start && blank(&parts[i + 1..]) {
            parts.truncate(i);
        }
    }

    let prefix = indentation(&parts[start..]).to_owned();
    let mut at_start = true;
    let mut output = Vec::new();
    for part in parts.into_iter().skip(start) {
        let line_break = newline(&part);
        let TextPart::Text(mut text) = part else {
            output.push(part);
            at_start = false;
            continue;
        };
        if line_break {
            text.value.clear();
            text.value.push('\n');
        } else if at_start && !prefix.is_empty() {
            // Blank lines may share only part of the indent. Adjust the byte
            // span before merging, keeping escaped braces and CRLF spans intact.
            let removed = shared_prefix(&prefix, &text.value).len();
            text.span.start += removed;
            text.value.drain(..removed);
        }
        at_start = line_break;
        if text.value.is_empty() {
            continue;
        }
        if let Some(TextPart::Text(previous)) = output.last_mut() {
            previous.value.push_str(&text.value);
            previous.span = previous.span.union(text.span);
        } else {
            output.push(TextPart::Text(text));
        }
    }
    output
}

// SPDX-License-Identifier: GPL-3.0-or-later

use super::Evaluation;

pub(super) fn parse_response(lines: &[String]) -> Result<Evaluation, String> {
    let mut result = Vec::new();
    let mut warnings = Vec::new();
    for line in lines
        .iter()
        .map(|line| line.trim())
        .filter(|line| !line.is_empty())
    {
        if let Some(error) = line.strip_prefix("error: ") {
            return Err(error.to_owned());
        }
        if let Some(warning) = line.strip_prefix("warning: ") {
            warnings.push(warning);
        } else {
            result.push(line);
        }
    }

    let Some((&first, rest)) = result.split_first() else {
        return Err(warnings
            .first()
            .copied()
            .unwrap_or("Qalculate did not return a result.")
            .into());
    };

    let (parsed, answer) = if rest.is_empty() {
        match relation(first) {
            Some((offset, separator, approximate)) => (
                first[..offset].to_owned(),
                format_answer(&first[offset + separator..], approximate),
            ),
            None => (String::new(), first.to_owned()),
        }
    } else {
        // qalc emits the parsed equation on its own line before a symbolic result.
        let answer = rest.join("\n");
        let answer = answer.strip_prefix("= approx. ").map_or_else(
            || answer.strip_prefix("= ").unwrap_or(&answer).to_owned(),
            |text| format!("≈ {text}"),
        );
        (first.to_owned(), answer)
    };

    Ok(Evaluation {
        parsed,
        answer,
        warning: warnings.join("\n"),
    })
}

fn format_answer(text: &str, approximate: bool) -> String {
    let mut answer = if approximate {
        "≈ ".to_owned()
    } else {
        String::new()
    };
    if let Some((offset, separator, true)) = relation(text) {
        answer.push_str(&text[..offset]);
        answer.push_str(" ≈ ");
        answer.push_str(&text[offset + separator..]);
    } else {
        answer.push_str(text);
    }
    answer
}

fn relation(line: &str) -> Option<(usize, usize, bool)> {
    let mut depth = 0usize;
    let mut quote = None;
    let mut escaped = false;
    for (offset, character) in line.char_indices() {
        if let Some(delimiter) = quote {
            if escaped {
                escaped = false;
            } else if character == '\\' {
                escaped = true;
            } else if character == delimiter {
                quote = None;
            }
            continue;
        }
        if depth == 0 {
            let remainder = &line[offset..];
            for (separator, approximate) in [(" = approx. ", true), (" = ", false)] {
                if remainder.starts_with(separator) {
                    return Some((offset, separator.len(), approximate));
                }
            }
        }
        if character == '"' || character == '\'' {
            quote = Some(character);
        } else if matches!(character, '(' | '[' | '{') {
            depth += 1;
        } else if matches!(character, ')' | ']' | '}') {
            depth = depth.saturating_sub(1);
        }
    }
    None
}

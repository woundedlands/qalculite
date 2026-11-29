// SPDX-License-Identifier: GPL-3.0-or-later

use super::{Engine, Evaluation, Options};
use std::time::Duration;

const PREVIEW_START_TIMEOUT: Duration = Duration::from_secs(2);
const PREVIEW_TIMEOUT: Duration = Duration::from_millis(700);

impl Engine {
    pub(crate) fn literal_preview(expression: &str, options: Options) -> Option<&str> {
        // Short canonical decimal integers display unchanged in the default mode.
        (options == Options::default()
            && (expression == "0"
                || (!expression.is_empty()
                    && expression.len() <= 9
                    && !expression.starts_with('0')
                    && expression.bytes().all(|byte| byte.is_ascii_digit()))))
        .then_some(expression)
    }

    pub(crate) fn warm_preview(&mut self, options: Options) {
        if self.session.is_none() {
            let _ = self.preview("0", options);
        }
    }

    pub(crate) fn isolated_preview() -> Self {
        Self {
            isolated: true,
            ..Self::default()
        }
    }

    // Use a separate Engine for previews so native ans and variables remain private
    // to the committed session. Skip operations that require that session or can
    // read, write, or launch anything outside the calculator.
    pub(crate) fn preview(&mut self, expression: &str, options: Options) -> Option<Evaluation> {
        if !can_preview(expression) {
            return None;
        }
        let timeout = if self.session.is_none() {
            PREVIEW_START_TIMEOUT
        } else {
            PREVIEW_TIMEOUT
        };
        self.evaluate_with_timeout(expression, options, timeout)
            .ok()
            .filter(|result| result.warning.is_empty())
    }
}

fn can_preview(expression: &str) -> bool {
    let normalized = expression.to_ascii_lowercase();
    let excluded = [
        "save", "load", "export", "plot", "command", "process", "rand",
    ];
    let dynamic_text = normalized.contains(['\'', '"', '\\']);
    let writes_variable = normalized.contains(":=")
        || normalized.split_once('=').is_some_and(|(left, right)| {
            let left = left.trim();
            !right.starts_with('=')
                && left.starts_with(char::is_alphabetic)
                && left
                    .chars()
                    .all(|character| character.is_alphanumeric() || character == '_')
        });
    let uses_answer = normalized
        .split(|character: char| !character.is_alphanumeric() && character != '_')
        .any(|word| {
            word == "answer"
                || word
                    .strip_prefix("ans")
                    .is_some_and(|suffix| suffix.bytes().all(|byte| byte.is_ascii_digit()))
        });
    !dynamic_text
        && !writes_variable
        && !uses_answer
        && !excluded.iter().any(|name| normalized.contains(name))
}

// SPDX-License-Identifier: GPL-3.0-or-later

mod preview;
mod response;
mod session;

use response::parse_response;
use session::{Session, prepare_expression};
use std::time::Duration;

const RESPONSE_TIMEOUT: Duration = Duration::from_secs(4);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Options {
    pub exact: bool,
    pub fraction: bool,
    pub angle: Angle,
    pub notation: Notation,
    pub base: Base,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Angle {
    #[default]
    Radians,
    Degrees,
    Gradians,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Notation {
    #[default]
    Normal,
    Scientific,
    Engineering,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Base {
    #[default]
    Decimal,
    Hexadecimal,
    Binary,
    Octal,
}

impl Options {
    fn settings(self) -> [&'static str; 5] {
        [
            if self.exact {
                "approximation exact"
            } else {
                "approximation try exact"
            },
            if self.fraction {
                "fractions on"
            } else {
                "fractions auto"
            },
            match self.angle {
                Angle::Radians => "angle radians",
                Angle::Degrees => "angle degrees",
                Angle::Gradians => "angle gradians",
            },
            match self.notation {
                Notation::Normal => "exp auto",
                Notation::Scientific => "exp scientific",
                Notation::Engineering => "exp engineering",
            },
            match self.base {
                Base::Decimal => "base 10",
                Base::Hexadecimal => "base 16",
                Base::Binary => "base 2",
                Base::Octal => "base 8",
            },
        ]
    }
}

#[derive(Debug)]
pub(crate) struct Evaluation {
    pub parsed: String,
    pub answer: String,
    pub warning: String,
}

#[derive(Default)]
pub(crate) struct Engine {
    session: Option<Session>,
    isolated: bool,
}

impl Engine {
    pub(crate) fn evaluate(
        &mut self,
        expression: &str,
        options: Options,
    ) -> Result<Evaluation, String> {
        self.evaluate_with_timeout(expression, options, RESPONSE_TIMEOUT)
    }

    fn evaluate_with_timeout(
        &mut self,
        expression: &str,
        options: Options,
        timeout: Duration,
    ) -> Result<Evaluation, String> {
        let expression = prepare_expression(expression)?;
        if self.session.is_none() {
            self.session = Some(Session::start(options, self.isolated)?);
        }

        let session = self.session.as_mut().unwrap();
        match session.calculate(&expression, options, timeout) {
            Ok(lines) => parse_response(&lines),
            Err(message) => {
                self.session = None;
                Err(message)
            }
        }
    }
}

#[cfg(test)]
mod tests;

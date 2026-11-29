// SPDX-License-Identifier: GPL-3.0-or-later

use super::{CalculatorWindow, HISTORY_LIMIT, HistoryEntry};
use crate::core::engine::{Angle, Base, Engine, Notation, Options};
use slint::{ComponentHandle, Model, VecModel};
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::mpsc;
use std::thread;

pub(super) fn with_worker<T>(
    window: &CalculatorWindow,
    run: impl FnOnce(&CalculatorWindow) -> T,
) -> T {
    let worker = Rc::new(RefCell::new(None::<Worker>));
    let active_worker = worker.clone();
    let weak_window = window.as_weak();
    window.on_evaluate(move || {
        let Some(window) = weak_window.upgrade() else {
            return;
        };
        let input = window.get_input();
        let expression = input.trim();
        if expression.is_empty() || window.get_busy() {
            return;
        }
        window.invoke_input_edited();
        window.invoke_cancel_preview();
        let mut worker = active_worker.borrow_mut();
        if worker.is_none() {
            match Worker::start(weak_window.clone()) {
                Ok(created) => *worker = Some(created),
                Err(error) => {
                    window.set_status(error.to_string().into());
                    return;
                }
            }
        }
        if worker
            .as_ref()
            .unwrap()
            .requests
            .send(Request {
                expression: expression.into(),
                options: selected_options(&window),
            })
            .is_err()
        {
            *worker = None;
            window.set_status("Calculator worker exited. Try again.".into());
            return;
        }
        window.set_busy(true);
        window.set_status("Calculating…".into());
    });
    let result = run(window);
    if let Some(worker) = worker.borrow_mut().take() {
        worker.stop();
    }
    result
}

struct Request {
    expression: slint::SharedString,
    options: Options,
}

struct Worker {
    requests: mpsc::Sender<Request>,
    thread: thread::JoinHandle<()>,
}

impl Worker {
    fn start(window: slint::Weak<CalculatorWindow>) -> std::io::Result<Self> {
        let (requests, receiver) = mpsc::channel::<Request>();
        let thread = thread::Builder::new()
            .name("qalculite-engine".into())
            .spawn(move || {
                let mut engine = Engine::default();
                while let Ok(Request {
                    expression,
                    options,
                }) = receiver.recv()
                {
                    let result = engine.evaluate(&expression, options);
                    if window
                        .upgrade_in_event_loop(move |window| {
                            window.set_busy(false);
                            match result {
                                Ok(result) => {
                                    let history = window.get_history();
                                    if let Some(history) =
                                        history.as_any().downcast_ref::<VecModel<HistoryEntry>>()
                                    {
                                        if history.row_count() == HISTORY_LIMIT {
                                            history.remove(HISTORY_LIMIT - 1);
                                        }
                                        history.insert(
                                            0,
                                            HistoryEntry {
                                                expression: expression.clone(),
                                                answer: result.answer.as_str().into(),
                                            },
                                        );
                                    }
                                    let parsed = if result.parsed.is_empty() {
                                        expression
                                    } else {
                                        result.parsed.into()
                                    };
                                    window.set_parsed(parsed);
                                    window.set_answer(result.answer.into());
                                    window.set_status(result.warning.into());
                                }
                                Err(error) => window.set_status(error.into()),
                            }
                        })
                        .is_err()
                    {
                        break;
                    }
                }
            })?;
        Ok(Self { requests, thread })
    }

    fn stop(self) {
        drop(self.requests);
        let _ = self.thread.join();
    }
}

pub(super) fn selected_options(window: &CalculatorWindow) -> Options {
    Options {
        exact: window.get_exact(),
        fraction: window.get_fraction(),
        angle: match window.get_angle() {
            1 => Angle::Degrees,
            2 => Angle::Gradians,
            _ => Angle::Radians,
        },
        notation: match window.get_notation() {
            1 => Notation::Scientific,
            2 => Notation::Engineering,
            _ => Notation::Normal,
        },
        base: match window.get_base() {
            1 => Base::Hexadecimal,
            2 => Base::Binary,
            3 => Base::Octal,
            _ => Base::Decimal,
        },
    }
}

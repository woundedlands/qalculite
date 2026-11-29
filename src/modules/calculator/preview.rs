// SPDX-License-Identifier: GPL-3.0-or-later

use super::{CalculatorWindow, evaluation::selected_options};
use crate::core::engine::{Engine, Options};
use slint::{ComponentHandle, SharedString};
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::{Arc, mpsc};
use std::thread;

pub(super) struct Preview {
    worker: Rc<RefCell<Option<Worker>>>,
    generation: Arc<AtomicU64>,
}

impl Preview {
    pub(super) fn attach(window: &CalculatorWindow) -> Self {
        let worker = Rc::new(RefCell::new(None::<Worker>));
        let generation = Arc::new(AtomicU64::new(0));
        let active_worker = worker.clone();
        let current = generation.clone();
        let weak = window.as_weak();
        window.on_schedule_preview(move || {
            let Some(window) = weak.upgrade() else { return };
            let generation = current.fetch_add(1, Relaxed) + 1;
            let input = window.get_input();
            let expression = input.trim();
            if expression.is_empty() {
                clear(&window);
                return;
            }

            let options = selected_options(&window);
            let literal = Engine::literal_preview(expression, options);
            if let Some(value) = literal {
                window.set_preview_parsed(value.into());
                window.set_preview_answer(value.into());
                window.set_preview_pending(false);
            }

            let mut worker = active_worker.borrow_mut();
            if worker.is_none() {
                *worker = Worker::start(weak.clone(), current.clone()).ok();
            }
            let queued = worker.as_ref().is_some_and(|worker| {
                worker
                    .requests
                    .send(Request {
                        generation,
                        expression: expression.into(),
                        options,
                    })
                    .is_ok()
            });

            if queued {
                window.set_preview_pending(literal.is_none());
            } else {
                *worker = None;
                if literal.is_none() {
                    clear(&window);
                }
            }
        });

        let current = generation.clone();
        let weak = window.as_weak();
        window.on_cancel_preview(move || {
            current.fetch_add(1, Relaxed);
            if let Some(window) = weak.upgrade() {
                clear(&window);
            }
        });

        Self { worker, generation }
    }
}

impl Drop for Preview {
    fn drop(&mut self) {
        self.generation.fetch_add(1, Relaxed);
        if let Some(Worker { requests, thread }) = self.worker.borrow_mut().take() {
            drop(requests);
            let _ = thread.join();
        }
    }
}

struct Request {
    generation: u64,
    expression: SharedString,
    options: Options,
}

struct Worker {
    requests: mpsc::Sender<Request>,
    thread: thread::JoinHandle<()>,
}

impl Worker {
    fn start(
        window: slint::Weak<CalculatorWindow>,
        current: Arc<AtomicU64>,
    ) -> std::io::Result<Self> {
        let (requests, receiver) = mpsc::channel::<Request>();
        let thread = thread::Builder::new()
            .name("qalculite-preview".into())
            .spawn(move || {
                let mut engine = Engine::isolated_preview();
                while let Ok(mut request) = receiver.recv() {
                    for newer in receiver.try_iter() {
                        request = newer;
                    }
                    if request.generation != current.load(Relaxed) {
                        continue;
                    }

                    if Engine::literal_preview(&request.expression, request.options).is_some() {
                        engine.warm_preview(request.options);
                        continue;
                    }
                    let result = engine.preview(&request.expression, request.options);
                    let current = current.clone();
                    if window
                        .upgrade_in_event_loop(move |window| {
                            if request.generation != current.load(Relaxed) {
                                return;
                            }
                            if let Some(result) = result {
                                let parsed = if result.parsed.is_empty() {
                                    request.expression
                                } else {
                                    result.parsed.into()
                                };
                                window.set_preview_parsed(parsed);
                                window.set_preview_answer(result.answer.into());
                                window.set_preview_pending(false);
                            } else {
                                clear(&window);
                            }
                        })
                        .is_err()
                    {
                        return;
                    }
                }
            })?;
        Ok(Self { requests, thread })
    }
}

fn clear(window: &CalculatorWindow) {
    window.set_preview_pending(false);
    window.set_preview_answer("".into());
    window.set_preview_parsed("".into());
}

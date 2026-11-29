// SPDX-License-Identifier: GPL-3.0-or-later

mod editor;
mod evaluation;
mod preview;
#[cfg(debug_assertions)]
pub(crate) mod ui_script;
mod window_state;
#[cfg(windows)]
mod windows_window;

use slint::{ComponentHandle, VecModel};
use std::rc::Rc;

slint::include_modules!();

const HISTORY_LIMIT: usize = 100;

pub(crate) fn run() -> Result<(), slint::PlatformError> {
    let window = new_window()?;
    #[cfg(windows)]
    windows_window::attach(&window);
    window.show()?;
    let state = window_state::WindowState::attach(&window);
    let result = run_with_workers(&window, |_| slint::run_event_loop());
    if let Some(state) = state {
        state.save_on_exit();
    }
    result.and(window.hide())
}

fn new_window() -> Result<CalculatorWindow, slint::PlatformError> {
    let window = CalculatorWindow::new()?;
    let history = Rc::new(VecModel::<HistoryEntry>::default());
    window.set_history(history.clone().into());
    editor::connect(&window, history);
    Ok(window)
}

fn run_with_workers<T>(window: &CalculatorWindow, run: impl FnOnce(&CalculatorWindow) -> T) -> T {
    let _preview = preview::Preview::attach(window);
    evaluation::with_worker(window, run)
}

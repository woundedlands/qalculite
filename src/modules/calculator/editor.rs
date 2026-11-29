// SPDX-License-Identifier: GPL-3.0-or-later

use super::{CalculatorWindow, HistoryEntry};
use slint::{ComponentHandle, Model, VecModel, platform::WindowEvent};
use std::cell::RefCell;
use std::rc::Rc;

#[derive(Default)]
struct HistoryCursor {
    position: Option<usize>,
    draft: slint::SharedString,
}

pub(super) fn connect(window: &CalculatorWindow, history: Rc<VecModel<HistoryEntry>>) {
    let cursor = Rc::new(RefCell::new(HistoryCursor::default()));
    let browse_cursor = cursor.clone();
    let browse_history = history.clone();
    let weak_window = window.as_weak();
    window.on_browse_history(move |previous| {
        let Some(window) = weak_window.upgrade() else {
            return;
        };
        let mut cursor = browse_cursor.borrow_mut();
        let count = browse_history.row_count();
        if count == 0 {
            return;
        }

        if previous {
            let next = match cursor.position {
                Some(position) => (position + 1).min(count - 1),
                None => {
                    cursor.draft = window.get_input();
                    0
                }
            };
            cursor.position = Some(next);
        } else {
            let Some(position) = cursor.position else {
                return;
            };
            cursor.position = position.checked_sub(1);
        }

        let expression = cursor
            .position
            .and_then(|position| browse_history.row_data(position))
            .map_or_else(|| cursor.draft.clone(), |entry| entry.expression);
        replace_input(&window, &expression, expression.len());
        window.invoke_schedule_preview();
    });

    let clear_cursor = cursor.clone();
    window.on_clear_history(move || {
        history.set_vec(Vec::new());
        *clear_cursor.borrow_mut() = HistoryCursor::default();
    });
    window.on_input_edited(move || {
        *cursor.borrow_mut() = HistoryCursor::default();
    });

    let weak_window = window.as_weak();
    window.on_type_key(move |text| {
        if let Some(window) = weak_window.upgrade() {
            window
                .window()
                .dispatch_event(WindowEvent::KeyPressed { text: text.clone() });
            window
                .window()
                .dispatch_event(WindowEvent::KeyReleased { text });
        }
    });

    let weak_window = window.as_weak();
    window.on_wrap(move |expression, anchor, caret| {
        let Some(window) = weak_window.upgrade() else {
            return;
        };
        let (start, end) = (anchor.min(caret) as usize, anchor.max(caret) as usize);
        let (start, end) = if start != end
            && expression.is_char_boundary(start)
            && expression.is_char_boundary(end)
        {
            (start, end)
        } else {
            (0, expression.len())
        };
        let wrapped = format!(
            "{}({}){}",
            &expression[..start],
            &expression[start..end],
            &expression[end..]
        );
        let offset = if start == end { start + 1 } else { end + 2 };
        replace_input(&window, &wrapped, offset);
        window.invoke_input_edited();
        window.invoke_schedule_preview();
    });
}

fn replace_input(window: &CalculatorWindow, expression: &str, offset: usize) {
    window.set_input(expression.into());
    window.invoke_place_caret(offset as i32);
}

// SPDX-License-Identifier: GPL-3.0-or-later

use super::{CalculatorWindow, Theme};
use crate::core::settings::{self, WindowPreferences};
use slint::{CloseRequestResponse, ComponentHandle, LogicalSize, Model, PhysicalPosition};
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};
use std::time::Duration;

pub(super) struct WindowState {
    path: PathBuf,
    pending_save: Rc<RefCell<Option<WindowPreferences>>>,
}

impl WindowState {
    pub(super) fn attach(window: &CalculatorWindow) -> Option<Self> {
        let path = settings::path()?;
        let initial = Arc::new(capture(window));
        let loaded = Arc::new(AtomicBool::new(false));
        let pending_save = Rc::new(RefCell::new(None));
        let restore_path = path.clone();
        let weak_window = window.as_weak();
        let initial_layout = initial.clone();
        let settings_loaded = loaded.clone();

        // Leave the first frame on the default layout and load preferences off the UI thread.
        slint::Timer::single_shot(Duration::from_millis(120), move || {
            let _ = std::thread::Builder::new()
                .name("qalculite-settings".into())
                .spawn(move || {
                    let Ok(saved) = settings::load(&restore_path) else {
                        return;
                    };
                    let _ = weak_window.upgrade_in_event_loop(move |window| {
                        let current = capture(&window);
                        if current.theme == initial_layout.theme {
                            apply_theme(&window, &saved);
                        }
                        if same_geometry(&current, &initial_layout) {
                            apply_geometry(&window, &saved);
                        }
                        settings_loaded.store(true, Ordering::Relaxed);
                    });
                });
        });

        let weak_window = window.as_weak();
        let to_save = pending_save.clone();
        window.window().on_close_requested(move || {
            if let Some(window) = weak_window.upgrade() {
                let mut current = capture(&window);
                if loaded.load(Ordering::Relaxed) || current != *initial {
                    if current.maximized == Some(true) {
                        current.x = None;
                        current.y = None;
                        current.width = None;
                        current.height = None;
                    }
                    *to_save.borrow_mut() = Some(current);
                }
            }
            CloseRequestResponse::HideWindow
        });

        Some(Self { path, pending_save })
    }

    pub(super) fn save_on_exit(self) {
        if let Some(settings) = self.pending_save.borrow_mut().take()
            && let Err(error) = settings::save(&self.path, &settings)
        {
            eprintln!("Could not save Qalculite settings: {error}");
        }
    }
}

fn capture(window: &CalculatorWindow) -> WindowPreferences {
    let ui = window.window();
    let position = ui.position();
    let size = ui.size().to_logical(ui.scale_factor());
    WindowPreferences {
        x: Some(position.x),
        y: Some(position.y),
        width: Some(size.width.round() as u32),
        height: Some(size.height.round() as u32),
        maximized: Some(ui.is_maximized()),
        theme: Some(window.global::<Theme>().get_colors().name.to_string()),
    }
}

fn same_geometry(first: &WindowPreferences, second: &WindowPreferences) -> bool {
    first.x == second.x
        && first.y == second.y
        && first.width == second.width
        && first.height == second.height
        && first.maximized == second.maximized
}

pub(super) fn apply_theme(window: &CalculatorWindow, saved: &WindowPreferences) {
    if let Some(name) = &saved.theme {
        let themes = window.global::<Theme>();
        if let Some(index) = themes
            .get_palettes()
            .iter()
            .position(|palette| palette.name.as_str() == name)
        {
            themes.set_index(index as i32);
        }
    }
}

pub(super) fn apply_geometry(window: &CalculatorWindow, saved: &WindowPreferences) {
    let ui = window.window();
    if saved.width.is_some() || saved.height.is_some() {
        let size = ui.size().to_logical(ui.scale_factor());
        ui.set_size(LogicalSize::new(
            saved.width.map_or(size.width, |width| width as f32),
            saved.height.map_or(size.height, |height| height as f32),
        ));
    }
    if saved.x.is_some() || saved.y.is_some() {
        let current = ui.position();
        let position =
            PhysicalPosition::new(saved.x.unwrap_or(current.x), saved.y.unwrap_or(current.y));
        if title_bar_is_visible(position) {
            ui.set_position(position);
        }
    }
    if let Some(maximized) = saved.maximized {
        ui.set_maximized(maximized);
    }
}

#[cfg(windows)]
fn title_bar_is_visible(position: PhysicalPosition) -> bool {
    #[repr(C)]
    struct Point {
        x: i32,
        y: i32,
    }

    #[link(name = "user32")]
    unsafe extern "system" {
        fn MonitorFromPoint(point: Point, flags: u32) -> *mut std::ffi::c_void;
    }

    let title_bar = Point {
        x: position.x.saturating_add(32),
        y: position.y.saturating_add(16),
    };
    // The call only reads the virtual desktop for this point and returns a borrowed handle.
    !unsafe { MonitorFromPoint(title_bar, 0) }.is_null()
}

#[cfg(not(windows))]
fn title_bar_is_visible(_position: PhysicalPosition) -> bool {
    true
}

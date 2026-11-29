// SPDX-License-Identifier: GPL-3.0-or-later

use super::CalculatorWindow;
use slint::ComponentHandle;
use slint::winit_030::{EventResult, WinitWindowAccessor, winit::event::WindowEvent};

pub(super) fn attach(window: &CalculatorWindow) {
    let weak = window.as_weak();
    #[cfg(target_env = "msvc")]
    let mut icon_applied = false;
    window.window().on_winit_window_event(move |native, event| {
        if let WindowEvent::Resized(size) = event
            && size.width != 0
            && size.height != 0
            && let Some(window) = weak.upgrade()
        {
            // Windows delivers these events inside its interactive sizing loop.
            // Update before the next paint rather than waiting for Slint's deferred handlers.
            let logical = size.to_logical::<f32>(f64::from(native.scale_factor()));
            window.invoke_update_viewport(logical.width, logical.height);
            native.request_redraw();
        }
        #[cfg(target_env = "msvc")]
        if !icon_applied && matches!(event, WindowEvent::RedrawRequested) {
            icon_applied = native.with_winit_window(set_window_icons).is_some();
        }
        EventResult::Propagate
    });
}

#[cfg(target_env = "msvc")]
fn set_window_icons(window: &slint::winit_030::winit::window::Window) {
    use slint::winit_030::winit::{
        dpi::LogicalSize,
        platform::windows::{IconExtWindows, WindowExtWindows},
        window::Icon,
    };

    // Resource ID 1 is the same multi-size icon Windows Explorer extracts.
    let load_icon = |size| {
        let physical = LogicalSize::new(size, size).to_physical(window.scale_factor());
        Icon::from_resource(1, Some(physical)).ok()
    };

    if let Some(icon) = load_icon(16.0) {
        window.set_window_icon(Some(icon));
    }
    if let Some(icon) = load_icon(32.0) {
        window.set_taskbar_icon(Some(icon));
    }
}

// SPDX-License-Identifier: GPL-3.0-or-later

use super::{CalculatorWindow, Theme, new_window, run_with_workers, window_state};
use crate::core::settings;
use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
use slint::platform::{
    EventLoopProxy, Key, Platform, PointerEventButton, WindowAdapter, WindowEvent,
};
use slint::{
    ComponentHandle, EventLoopError, LogicalPosition, LogicalSize, PlatformError, Rgba8Pixel,
    SharedPixelBuffer,
};
use std::cell::Cell;
use std::error::Error;
use std::fs::{self, File};
use std::io::{self, BufWriter, Write};
use std::path::Path;
use std::rc::Rc;
use std::sync::mpsc;
use std::time::{Duration, Instant};

type UiCallback = Box<dyn FnOnce() + Send>;

struct ScriptPlatform {
    window: Rc<MinimalSoftwareWindow>,
    dispatcher: Dispatcher,
    time: Rc<Cell<Duration>>,
}

#[derive(Clone)]
struct Dispatcher(mpsc::Sender<UiCallback>);

impl Platform for ScriptPlatform {
    fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, PlatformError> {
        Ok(self.window.clone())
    }

    fn new_event_loop_proxy(&self) -> Option<Box<dyn EventLoopProxy>> {
        Some(Box::new(self.dispatcher.clone()))
    }

    fn duration_since_start(&self) -> Duration {
        self.time.get()
    }

    fn cursor_flash_cycle(&self) -> Duration {
        Duration::ZERO
    }
}

impl EventLoopProxy for Dispatcher {
    fn quit_event_loop(&self) -> Result<(), EventLoopError> {
        Err(EventLoopError::EventLoopTerminated)
    }

    fn invoke_from_event_loop(&self, callback: UiCallback) -> Result<(), EventLoopError> {
        self.0
            .send(callback)
            .map_err(|_| EventLoopError::EventLoopTerminated)
    }
}

pub(crate) fn run(path: &Path) -> Result<(), Box<dyn Error>> {
    let script = fs::read_to_string(path)?;
    let started = Instant::now();
    let (sender, callbacks) = mpsc::channel();
    let time = Rc::new(Cell::new(Duration::ZERO));
    slint::platform::set_platform(Box::new(ScriptPlatform {
        window: MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer),
        dispatcher: Dispatcher(sender),
        time: time.clone(),
    }))?;

    let window = new_window()?;
    window.window().set_size(LogicalSize::new(500.0, 432.0));
    window.show()?;
    window
        .window()
        .dispatch_event(WindowEvent::WindowActiveChanged(true));
    window.window().take_snapshot()?;
    println!(
        "First headless frame: {:.1} ms",
        started.elapsed().as_secs_f64() * 1000.0
    );

    let result = run_with_workers(&window, |window| {
        let mut submitted = None;
        for (index, line) in script.trim_start_matches('\u{feff}').lines().enumerate() {
            let line = line.trim_start();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let (command, argument) = line.split_once(' ').unwrap_or((line, ""));
            let was_busy = window.get_busy();
            let started = Instant::now();
            if let Err(error) = step(window, &callbacks, &time, command, argument) {
                return Err(format!("{}:{}: {error}", path.display(), index + 1));
            }
            slint::platform::update_timers_and_animations();
            if !was_busy && window.get_busy() {
                submitted = Some(started);
            } else if was_busy
                && !window.get_busy()
                && let Some(started) = submitted.take()
            {
                println!(
                    "Calculation: {:.1} ms",
                    started.elapsed().as_secs_f64() * 1000.0
                );
            }
        }
        if window.get_busy() {
            return Err("The scenario ended during a calculation. Add a wait step.".into());
        }
        Ok(())
    });

    window.hide()?;
    result.map_err(Into::into)
}

fn step(
    window: &CalculatorWindow,
    callbacks: &mpsc::Receiver<UiCallback>,
    time: &Cell<Duration>,
    command: &str,
    argument: &str,
) -> Result<(), Box<dyn Error>> {
    match command {
        "type" if !argument.is_empty() => window.invoke_type_key(argument.into()),
        "press" => {
            let key = match argument.trim() {
                "Enter" => Key::Return,
                "Escape" => Key::Escape,
                "Backspace" => Key::Backspace,
                "Left" => Key::LeftArrow,
                "Right" => Key::RightArrow,
                "Up" => Key::UpArrow,
                "Down" => Key::DownArrow,
                "Tab" => Key::Tab,
                other => return Err(format!("Unknown key {other:?}").into()),
            };
            window.invoke_type_key(key.into());
        }
        "move" | "click" => {
            let mut parts = argument.split_whitespace();
            let x = parts.next().ok_or("Expected click x y")?.parse::<f32>()?;
            let y = parts.next().ok_or("Expected click x y")?.parse::<f32>()?;
            if parts.next().is_some() || !x.is_finite() || !y.is_finite() {
                return Err("Expected click x y".into());
            }
            let position = LogicalPosition::new(x, y);
            if command == "move" {
                window
                    .window()
                    .try_dispatch_event(WindowEvent::PointerMoved { position })?;
                return Ok(());
            }
            let button = PointerEventButton::Left;
            window
                .window()
                .try_dispatch_event(WindowEvent::PointerPressed { position, button })?;
            window
                .window()
                .try_dispatch_event(WindowEvent::PointerReleased { position, button })?;
            window
                .window()
                .try_dispatch_event(WindowEvent::PointerExited)?;
        }
        "resize" => {
            let (width, height) = argument
                .trim()
                .split_once(' ')
                .ok_or("Expected resize width height")?;
            let width = width.parse::<u32>()?;
            let height = height.trim().parse::<u32>()?;
            if !(1..=8192).contains(&width) || !(1..=8192).contains(&height) {
                return Err("Scenario dimensions must be between 1 and 8192.".into());
            }
            window
                .window()
                .set_size(LogicalSize::new(width as f32, height as f32));
        }
        "load-settings" => {
            let preferences = settings::load(Path::new(argument.trim()))?;
            window_state::apply_geometry(window, &preferences);
            window_state::apply_theme(window, &preferences);
        }
        "expect-layout" => {
            expect(
                "layout",
                if window.get_compact() {
                    "compact"
                } else {
                    "wide"
                },
                argument,
            )?;
        }
        "expect-scale" | "expect-text-scale" => {
            let expected = argument.trim().parse::<f32>()?;
            let actual = if command == "expect-scale" {
                window.get_content_scale()
            } else {
                window.get_text_scale()
            };
            if !expected.is_finite() || (actual - expected).abs() > 0.001 {
                return Err(format!("Expected scale {expected}, got {actual}").into());
            }
        }
        "expect-theme" => {
            expect(
                "theme",
                window.global::<Theme>().get_colors().name.as_str(),
                argument,
            )?;
        }
        "advance" => {
            let elapsed = Duration::from_millis(argument.trim().parse()?);
            time.set(
                time.get()
                    .checked_add(elapsed)
                    .ok_or("Animation clock overflowed")?,
            );
            slint::platform::update_timers_and_animations();
        }
        "wait" | "wait-preview" if argument.trim().is_empty() => {
            let deadline = Instant::now() + Duration::from_secs(10);
            while if command == "wait" {
                window.get_busy()
            } else {
                window.get_preview_pending()
            } {
                callbacks.recv_timeout(deadline.saturating_duration_since(Instant::now()))?();
            }
        }
        "expect" => expect("result", window.get_answer().as_str(), argument)?,
        "expect-shown" => expect(
            "visible result",
            window.get_shown_answer().as_str(),
            argument,
        )?,
        "expect-input" => expect("input", window.get_input().as_str(), argument)?,
        "expect-status" => expect("status", window.get_status().as_str(), argument)?,
        "screenshot" if !argument.trim().is_empty() => {
            let path = Path::new(argument.trim());
            if path.extension().and_then(|extension| extension.to_str()) != Some("bmp") {
                return Err("Expected a .bmp screenshot path.".into());
            }
            write_bitmap(path, &window.window().take_snapshot()?)?;
            println!("Screenshot: {}", path.display());
        }
        _ => return Err(format!("Unknown or incomplete step {command:?}").into()),
    }
    Ok(())
}

fn expect(field: &str, actual: &str, expected: &str) -> Result<(), String> {
    if actual == expected {
        Ok(())
    } else {
        Err(format!("Expected {field} {expected:?}, got {actual:?}"))
    }
}

fn write_bitmap(path: &Path, pixels: &SharedPixelBuffer<Rgba8Pixel>) -> io::Result<()> {
    if let Some(parent) = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        fs::create_dir_all(parent)?;
    }
    let width = pixels.width();
    let height = pixels.height();
    let stride = (width * 3).next_multiple_of(4);
    let pixel_bytes = stride * height;
    let mut file = BufWriter::new(File::create(path)?);
    file.write_all(b"BM")?;
    file.write_all(&(54 + pixel_bytes).to_le_bytes())?;
    file.write_all(&[0; 4])?;
    file.write_all(&54u32.to_le_bytes())?;
    file.write_all(&40u32.to_le_bytes())?;
    file.write_all(&width.to_le_bytes())?;
    // A negative height stores rows in top-down order, matching the Slint buffer.
    file.write_all(&(-(height as i32)).to_le_bytes())?;
    file.write_all(&1u16.to_le_bytes())?;
    file.write_all(&24u16.to_le_bytes())?;
    file.write_all(&0u32.to_le_bytes())?;
    file.write_all(&pixel_bytes.to_le_bytes())?;
    file.write_all(&[0; 16])?;

    for row in pixels.as_slice().chunks_exact(width as usize) {
        for pixel in row {
            file.write_all(&[pixel.b, pixel.g, pixel.r])?;
        }
        file.write_all(&[0; 3][..(stride - width * 3) as usize])?;
    }
    file.flush()
}

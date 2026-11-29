// SPDX-License-Identifier: GPL-3.0-or-later
#![cfg_attr(all(windows, not(test)), windows_subsystem = "windows")]

mod core;
mod modules;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    #[cfg(debug_assertions)]
    {
        let mut args = std::env::args_os().skip(1);
        if args.next().as_deref() == Some(std::ffi::OsStr::new("--ui-script")) {
            let script = args
                .next()
                .ok_or("Usage: qalculite --ui-script <scenario>")?;
            if args.next().is_some() {
                return Err("Usage: qalculite --ui-script <scenario>".into());
            }
            return modules::calculator::ui_script::run(script.as_ref());
        }
    }
    Ok(modules::calculator::run()?)
}

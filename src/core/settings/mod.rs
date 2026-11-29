// SPDX-License-Identifier: GPL-3.0-or-later

use serde_json::{Map, Value};
use std::env;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct WindowPreferences {
    pub x: Option<i32>,
    pub y: Option<i32>,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub maximized: Option<bool>,
    pub theme: Option<String>,
}

pub(crate) fn path() -> Option<PathBuf> {
    if let Some(path) = env::var_os("QALCULITE_SETTINGS_PATH").filter(|path| !path.is_empty()) {
        return Some(path.into());
    }

    let directory = if cfg!(windows) {
        env::var_os("LOCALAPPDATA").map(PathBuf::from)
    } else {
        env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))
    };
    directory.map(|directory| directory.join("Qalculite").join("settings.json"))
}

pub(crate) fn load(path: &Path) -> io::Result<WindowPreferences> {
    let values = read_values(path)?;
    let coordinate = |key| values.get(key)?.as_i64()?.try_into().ok();
    let dimension = |key| {
        let value = values.get(key)?.as_u64()?;
        (1..=16_384).contains(&value).then_some(value as u32)
    };
    Ok(WindowPreferences {
        x: coordinate("x"),
        y: coordinate("y"),
        width: dimension("width"),
        height: dimension("height"),
        maximized: values.get("maximized").and_then(Value::as_bool),
        theme: values
            .get("theme")
            .and_then(Value::as_str)
            .map(str::to_owned),
    })
}

pub(crate) fn save(path: &Path, window: &WindowPreferences) -> io::Result<()> {
    let mut values = read_values(path)?;
    for (key, value) in [
        ("x", window.x.map(Value::from)),
        ("y", window.y.map(Value::from)),
        ("width", window.width.map(Value::from)),
        ("height", window.height.map(Value::from)),
        ("maximized", window.maximized.map(Value::from)),
        ("theme", window.theme.as_deref().map(Value::from)),
    ] {
        if let Some(value) = value {
            values.insert(key.into(), value);
        }
    }

    if let Some(parent) = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        fs::create_dir_all(parent)?;
    }

    let mut data = serde_json::to_vec_pretty(&values)?;
    data.push(b'\n');
    let temp = path.with_extension(format!("{}.tmp", std::process::id()));
    let result = fs::write(&temp, data).and_then(|()| fs::rename(&temp, path));
    if result.is_err() {
        let _ = fs::remove_file(&temp);
    }
    result
}

fn read_values(path: &Path) -> io::Result<Map<String, Value>> {
    match fs::read(path) {
        Ok(bytes) => Ok(serde_json::from_slice(&bytes)?),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Map::new()),
        Err(error) => Err(error),
    }
}

#[cfg(test)]
mod tests;

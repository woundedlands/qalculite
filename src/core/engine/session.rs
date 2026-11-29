// SPDX-License-Identifier: GPL-3.0-or-later

use std::ffi::OsString;

use super::Options;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::{Duration, Instant};

const MAX_RESPONSE: usize = 256 * 1024;
const FRAME_END: &str = "No matching item found.";

pub(super) struct Session {
    child: Child,
    input: Sender<String>,
    output: Receiver<io::Result<String>>,
    options: Options,
}

impl Session {
    pub(super) fn start(options: Options, isolated: bool) -> Result<Self, String> {
        let mut command = Command::new(find_executable());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x08000000;
            command.creation_flags(CREATE_NO_WINDOW);
        }

        // Command file mode accepts UTF-8 and flushes stdout after each input line.
        // ASCII formatting avoids the Windows console code page in qalc 5.9.
        command.args([
            "-defaults",
            "-s",
            "unicode off",
            "-s",
            "ignore locale 1",
            "-s",
            "save definitions 0",
            "-s",
            "update exchange rates never",
        ]);
        for setting in options.settings() {
            command.args(["-s", setting]);
        }
        if isolated {
            let empty_dir = if cfg!(windows) { "NUL" } else { "/dev/null" };
            command.env("QALCULATE_USER_DIR", empty_dir);
        }
        let mut child = command
            .args(["-f", "-"])
            .env("LC_ALL", "C")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|error| {
                if error.kind() == io::ErrorKind::NotFound {
                    "Calculation engine is missing. Reinstall Qalculite, or set QALCULITE_QALC for a development build.".to_owned()
                } else {
                    format!("Could not start qalc: {error}")
                }
            })?;

        let mut stdin = child.stdin.take().unwrap();
        let mut reader = BufReader::new(child.stdout.take().unwrap());
        let (sender, output) = mpsc::sync_channel(32);
        let (input, requests) = mpsc::channel::<String>();
        let session = Self {
            child,
            input,
            output,
            options,
        };
        let write_errors = sender.clone();
        std::thread::Builder::new()
            .name("qalculite-qalc-input".into())
            .spawn(move || {
                while let Ok(request) = requests.recv() {
                    if let Err(error) = stdin.write_all(request.as_bytes()) {
                        let _ = write_errors.send(Err(error));
                        break;
                    }
                }
            })
            .map_err(|error| format!("Could not start the qalc input writer: {error}"))?;

        std::thread::Builder::new()
            .name("qalculite-qalc-output".into())
            .spawn(move || {
                loop {
                    let mut line = Vec::new();
                    let response = match (&mut reader)
                        .take((MAX_RESPONSE + 1) as u64)
                        .read_until(b'\n', &mut line)
                    {
                        Ok(0) => Err(io::Error::new(io::ErrorKind::UnexpectedEof, "qalc exited")),
                        Ok(size) if size <= MAX_RESPONSE => String::from_utf8(line)
                            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error)),
                        Ok(_) => Err(io::Error::other("response line is too large")),
                        Err(error) => Err(error),
                    };
                    let failed = response.is_err();
                    if sender.send(response).is_err() || failed {
                        break;
                    }
                }
            })
            .map_err(|error| format!("Could not start the qalc output reader: {error}"))?;

        Ok(session)
    }

    pub(super) fn calculate(
        &mut self,
        expression: &str,
        options: Options,
        timeout: Duration,
    ) -> Result<Vec<String>, String> {
        if self.options != options {
            let mut commands = String::new();
            for (previous, next) in self.options.settings().into_iter().zip(options.settings()) {
                if previous != next {
                    commands.push_str("/set ");
                    commands.push_str(next);
                    commands.push('\n');
                }
            }
            self.exchange(&commands, timeout)?;
            self.options = options;
        }
        self.exchange(&format!("{expression}\n"), timeout)
    }

    fn exchange(&mut self, command: &str, timeout: Duration) -> Result<Vec<String>, String> {
        let deadline = Instant::now() + timeout;
        self.input
            .send(format!("{command}/list @qalculite-frame@\n"))
            .map_err(|error| format!("Could not send a request to qalc: {error}"))?;

        let mut lines = Vec::new();
        let mut total_bytes = 0;
        loop {
            let line = self
                .output
                .recv_timeout(deadline.saturating_duration_since(Instant::now()))
                .map_err(|error| match error {
                    mpsc::RecvTimeoutError::Timeout => {
                        "Calculation timed out. The engine session was reset."
                    }
                    mpsc::RecvTimeoutError::Disconnected => {
                        "qalc exited before it returned a complete result."
                    }
                })?
                .map_err(|error| format!("Could not read qalc output: {error}"))?;
            let content = line.trim_end_matches(['\r', '\n']);
            if content == FRAME_END {
                return Ok(lines);
            }
            total_bytes += line.len();
            if total_bytes > MAX_RESPONSE {
                return Err("The calculation returned too much output.".to_owned());
            }
            lines.push(content.to_owned());
        }
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn find_executable() -> OsString {
    if let Some(path) = std::env::var_os("QALCULITE_QALC").filter(|path| !path.is_empty()) {
        return path;
    }

    if cfg!(windows) {
        if let Ok(executable) = std::env::current_exe()
            && let Some(folder) = executable.parent()
        {
            let bundled = folder.join("engine").join("qalc.exe");
            if bundled.is_file() {
                return bundled.into_os_string();
            }
        }
        for directory in ["ProgramW6432", "ProgramFiles", "ProgramFiles(x86)"] {
            if let Some(root) = std::env::var_os(directory) {
                let installed = PathBuf::from(root).join("Qalculate").join("qalc.exe");
                if installed.is_file() {
                    return installed.into_os_string();
                }
            }
        }
        return "qalc.exe".into();
    }

    "qalc".into()
}

pub(super) fn prepare_expression(expression: &str) -> Result<String, String> {
    if expression.trim().is_empty()
        || expression.contains(['\r', '\n', '\0'])
        || expression.len() > 16_384
    {
        return Err("Enter one expression of at most 16 KiB.".into());
    }
    let expression = expression.trim();
    if expression.starts_with(['/', '#', '→'])
        || expression.starts_with("->")
        || matches!(expression.chars().next(), Some('➔'..='➿'))
    {
        return Err(
            "Enter a mathematical expression. Use a value before a conversion arrow.".into(),
        );
    }

    // qalc recognizes commands before invoking libqalculate. Protect command-like
    // names while leaving the rest of the expression (including to/where) intact.
    let (head, rest) = expression.split_at(
        expression
            .find(char::is_whitespace)
            .unwrap_or(expression.len()),
    );
    let first_word_commands = [
        "args",
        "arguments",
        "assume",
        "base",
        "convert",
        "copy",
        "delete",
        "find",
        "function",
        "help",
        "info",
        "keep",
        "list",
        "move",
        "pop",
        "rotate",
        "rpn",
        "save",
        "set",
        "store",
        "swap",
        "to",
        "unkeep",
        "variable",
    ];
    let whole_line_commands = [
        "?",
        "approx",
        "approximate",
        "clear",
        "clear history",
        "clear stack",
        "exact",
        "exit",
        "expand",
        "exrates",
        "factor",
        "history",
        "mc",
        "mode",
        "ms",
        "m+",
        "m-",
        "partial fraction",
        "quit",
        "simplify",
        "stack",
    ];
    if first_word_commands.contains(&head.to_ascii_lowercase().as_str())
        || whole_line_commands.contains(&expression.to_ascii_lowercase().as_str())
    {
        return Ok(format!("({head}){rest}"));
    }
    Ok(expression.to_owned())
}

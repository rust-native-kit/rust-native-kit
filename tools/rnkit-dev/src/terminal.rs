//! Everything that a running session writes between its own results.
//! Build tools and app output share the terminal with one status line.
use std::{
    io::{IsTerminal, Write},
    path::Path,
    sync::{Mutex, OnceLock},
    time::{Duration, Instant},
};

static STATUS: Mutex<Option<String>> = Mutex::new(None);
static PROJECT: OnceLock<String> = OnceLock::new();
const CLEAR: &str = "\r\x1b[2K";

fn color() -> bool {
    std::io::stdout().is_terminal() && std::env::var_os("NO_COLOR").is_none()
}
fn paint(code: &str, text: &str) -> String {
    if color() {
        format!("\x1b[{code}m{text}\x1b[0m")
    } else {
        text.to_owned()
    }
}
pub(crate) fn dim(text: &str) -> String {
    paint("2", text)
}

/// Print whole lines above the current status.
fn lines(text: &str) {
    let status = STATUS.lock().unwrap_or_else(|e| e.into_inner());
    if status.is_some() {
        eprint!("{CLEAR}");
    }
    println!("{text}");
    if let Some(status) = &*status {
        eprint!("{status}");
        let _ = std::io::stderr().flush();
    }
}

/// Messages of a build tool, as it wrote them.
pub(crate) fn tool(line: &str) {
    lines(line);
}

/// Show source locations the way the developer knows them.
pub(crate) fn project(root: &Path) {
    let _ = PROJECT.set(format!("{}{}", root.display(), std::path::MAIN_SEPARATOR));
}

/// The native build starts the app once before the reloadable build takes
/// over. Show the first start only if the second one never reports.
const RELOADABLE: &str = "\x01rnkit-reloadable";
static HELD: Mutex<Option<(Instant, Vec<String>)>> = Mutex::new(None);

pub(crate) fn hold() {
    *HELD.lock().unwrap_or_else(|e| e.into_inner()) = Some((Instant::now(), Vec::new()));
}
pub(crate) fn release() {
    let held = HELD.lock().unwrap_or_else(|e| e.into_inner()).take();
    for line in held.into_iter().flat_map(|(_, lines)| lines) {
        app(&line);
    }
}
pub(crate) fn release_late() {
    let late = HELD
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .as_ref()
        .is_some_and(|(since, _)| since.elapsed() > Duration::from_secs(12));
    if late {
        release();
    }
}

/// Text from the application. Keep it apart from the messages of the CLI.
pub(crate) fn app(text: &str) {
    for line in text.lines() {
        {
            let mut held = HELD.lock().unwrap_or_else(|e| e.into_inner());
            if line.trim_end() == RELOADABLE {
                *held = None;
                continue;
            }
            if let Some((_, lines)) = &mut *held {
                lines.push(line.to_owned());
                continue;
            }
        }
        // The application must not move the cursor of the developer's terminal.
        let line: String = line
            .chars()
            .filter(|c| !c.is_control() || matches!(c, '\t' | '\x1b'))
            .collect();
        let line = match PROJECT.get() {
            Some(root) => line.replace(root.as_str(), ""),
            None => line,
        };
        let failed = line.contains("panicked at ") || line.contains("FATAL EXCEPTION");
        let line = if failed { paint("31", &line) } else { line };
        lines(&format!("{} {line}", dim("app |")));
    }
}

/// A step that a person waits for. It replaces itself in a terminal and
/// prints one line elsewhere.
pub(crate) struct Progress {
    label: String,
    start: Instant,
    shown: Instant,
    live: bool,
}
impl Progress {
    pub fn new(label: impl Into<String>) -> Self {
        let label = label.into();
        let live = std::io::stderr().is_terminal();
        let now = Instant::now();
        let progress = Self {
            label,
            start: now,
            shown: now,
            live,
        };
        if live {
            progress.draw("");
        } else {
            eprintln!("{}", progress.label);
        }
        progress
    }
    fn draw(&self, detail: &str) {
        let seconds = self.start.elapsed().as_secs();
        let text: String = format!("{}  {seconds}s  {detail}", self.label)
            .chars()
            .take(76)
            .collect();
        let mut status = STATUS.lock().unwrap_or_else(|e| e.into_inner());
        eprint!("{CLEAR}{text}");
        let _ = std::io::stderr().flush();
        *status = Some(text);
    }
    pub fn update(&mut self, detail: &str) {
        if self.live && self.shown.elapsed() > Duration::from_millis(80) {
            self.shown = Instant::now();
            self.draw(detail);
        }
    }
}
impl Drop for Progress {
    fn drop(&mut self) {
        if self.live {
            *STATUS.lock().unwrap_or_else(|e| e.into_inner()) = None;
            eprint!("{CLEAR}");
            let _ = std::io::stderr().flush();
        }
    }
}

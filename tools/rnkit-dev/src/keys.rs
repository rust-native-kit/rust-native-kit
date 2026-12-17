//! Single-key commands while a development session waits for edits.
//! Output processing stays on, so compiler messages keep their line breaks.
use anyhow::Result;
use std::{
    io::IsTerminal,
    sync::mpsc::{self, Receiver, SyncSender},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Key {
    Reload,
    Restart,
    DevTools,
    Help,
    Quit,
}
impl Key {
    fn parse(c: char) -> Option<Self> {
        Some(match c {
            'r' => Self::Reload,
            'R' => Self::Restart,
            'd' | 'D' => Self::DevTools,
            'h' | 'H' | '?' => Self::Help,
            'q' | 'Q' => Self::Quit,
            _ => return None,
        })
    }
}

pub(super) const SUMMARY: &str = "r reload   R restart   d DevTools   h help   q quit";
pub(super) const HELP: &str = "  r  Build the source again and reload the app, keeping its state
  R  Build the native app again and start it with fresh state
  d  Open DevTools for this app
  h  Show these keys
  q  Stop this session
Saving a file reloads the app without a key.";

pub(super) struct Keys {
    pressed: Receiver<Key>,
    _mode: mode::Guard,
}
impl Keys {
    /// None when input does not come from a person at a terminal.
    pub fn start(wake: SyncSender<()>) -> Result<Option<Self>> {
        if !std::io::stdin().is_terminal() || !std::io::stdout().is_terminal() {
            return Ok(None);
        }
        let mode = mode::Guard::enter()?;
        crate::terminal::keys_active(true);
        let (tx, pressed) = mpsc::channel();
        // A blocked terminal read cannot be cancelled. The thread ends with
        // the process, after the guard has restored the terminal.
        std::thread::Builder::new()
            .name("rnkit-keys".into())
            .spawn(move || {
                while let Some(c) = mode::read() {
                    if let Some(key) = Key::parse(c) {
                        if tx.send(key).is_err() {
                            return;
                        }
                        let _ = wake.try_send(());
                    }
                }
            })?;
        Ok(Some(Self {
            pressed,
            _mode: mode,
        }))
    }
    pub fn next(&self) -> Option<Key> {
        self.pressed.try_recv().ok()
    }
}
impl Drop for Keys {
    fn drop(&mut self) {
        crate::terminal::keys_active(false);
    }
}

/// For an exit that skips the guard.
pub(super) fn restore_terminal() {
    mode::restore();
}

#[cfg(unix)]
mod mode {
    use rustix::termios::{LocalModes, OptionalActions, Termios, tcgetattr, tcsetattr};
    use std::{io::Read, sync::Mutex};

    static BEFORE: Mutex<Option<Termios>> = Mutex::new(None);
    pub fn restore() {
        let before = BEFORE.lock().unwrap_or_else(|e| e.into_inner()).take();
        if let Some(before) = before {
            let _ = tcsetattr(std::io::stdin(), OptionalActions::Now, &before);
        }
    }

    pub struct Guard;
    impl Guard {
        pub fn enter() -> anyhow::Result<Self> {
            let input = std::io::stdin();
            let before = tcgetattr(&input)?;
            let mut keys = before.clone();
            // Keep ISIG. Ctrl+C still stops the session and its build tools.
            keys.local_modes
                .remove(LocalModes::ICANON | LocalModes::ECHO);
            tcsetattr(&input, OptionalActions::Now, &keys)?;
            *BEFORE.lock().unwrap_or_else(|e| e.into_inner()) = Some(before);
            Ok(Self)
        }
    }
    impl Drop for Guard {
        fn drop(&mut self) {
            restore();
        }
    }
    pub fn read() -> Option<char> {
        let mut byte = [0];
        std::io::stdin().read_exact(&mut byte).ok()?;
        Some(char::from(byte[0]))
    }
}

#[cfg(windows)]
mod mode {
    use crossterm::{
        event::{Event, KeyCode, KeyEventKind, KeyModifiers, read as event},
        terminal,
    };
    pub fn restore() {
        let _ = terminal::disable_raw_mode();
    }
    pub struct Guard;
    impl Guard {
        pub fn enter() -> anyhow::Result<Self> {
            // Only console input changes here. Output keeps its line breaks.
            terminal::enable_raw_mode()?;
            Ok(Self)
        }
    }
    impl Drop for Guard {
        fn drop(&mut self) {
            restore();
        }
    }
    pub fn read() -> Option<char> {
        loop {
            if let Event::Key(key) = event().ok()?
                && key.kind == KeyEventKind::Press
                && let KeyCode::Char(c) = key.code
            {
                // Raw console input delivers Ctrl+C as a key.
                if key.modifiers.contains(KeyModifiers::CONTROL) {
                    if c == 'c' {
                        return Some('q');
                    }
                    continue;
                }
                return Some(c);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reload_and_restart_differ_by_case_only() {
        assert_eq!(Key::parse('r'), Some(Key::Reload));
        assert_eq!(Key::parse('R'), Some(Key::Restart));
        assert_eq!(Key::parse('q'), Some(Key::Quit));
        assert_eq!(Key::parse('x'), None);
    }
}

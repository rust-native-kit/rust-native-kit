//! Follow what a launched application prints. Each source belongs to one
//! launch and stops with it.
use crate::terminal;
use anyhow::Result;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::File,
    io::{BufRead, BufReader, Read},
    path::Path,
    process::{Child, Command, Stdio},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::Duration,
};

/// Forward every line of a process until it closes the stream.
pub(super) fn forward(stream: impl Read + Send + 'static) {
    let _ = thread::Builder::new()
        .name("rnkit-output".into())
        .spawn(move || {
            let mut reader = BufReader::new(stream);
            let mut line = Vec::new();
            while reader.read_until(b'\n', &mut line).is_ok_and(|n| n > 0) {
                terminal::app(&String::from_utf8_lossy(&line));
                line.clear();
            }
        });
}

/// The system log of one Android app: its own text and the report of a
/// crash. Start before the launch, so that an early crash is not lost.
pub(super) struct Logcat(Child);
impl Logcat {
    pub fn follow(adb: &Path, device: &str, package: &str, since: &str) -> Result<Self> {
        let mut child = Command::new(adb)
            .args(["-s", device, "logcat", "-v", "threadtime", "-T", since])
            .args(["rnkit:V", "AndroidRuntime:E", "libc:F", "*:S"])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()?;
        if let Some(out) = child.stdout.take() {
            let mut entries = Entries::new(package);
            let _ = thread::Builder::new()
                .name("rnkit-logcat".into())
                .spawn(move || {
                    for line in BufReader::new(out).split(b'\n').map_while(Result::ok) {
                        for text in entries.read(&String::from_utf8_lossy(&line)) {
                            terminal::app(&text);
                        }
                    }
                });
        }
        Ok(Self(child))
    }
}

/// Other apps can crash meanwhile. Hold a report until it names its process.
struct Entries {
    process: String,
    ours: BTreeSet<String>,
    held: BTreeMap<String, Vec<String>>,
}
impl Entries {
    fn new(package: &str) -> Self {
        Self {
            process: format!("Process: {package},"),
            ours: BTreeSet::new(),
            held: BTreeMap::new(),
        }
    }
    /// `12-17 20:53:06.919  1234  1250 I rnkit   : message`
    fn read(&mut self, line: &str) -> Vec<String> {
        let mut rest = line;
        let mut words = [""; 6];
        for word in &mut words {
            rest = rest.trim_start();
            let end = rest.find(char::is_whitespace).unwrap_or(rest.len());
            (*word, rest) = rest.split_at(end);
        }
        let pid = words[2];
        let Some((_, text)) = (if words[5].ends_with(':') {
            Some(("", rest))
        } else {
            rest.split_once(':')
        }) else {
            return Vec::new();
        };
        if pid.parse::<u32>().is_err() {
            return Vec::new();
        }
        let text = text.strip_prefix(' ').unwrap_or(text).to_owned();
        if words[5].trim_end_matches(':') == "rnkit" {
            self.ours.insert(pid.to_owned());
        }
        if self.ours.contains(pid) {
            return vec![text];
        }
        let ours = text.contains(&self.process);
        let held = self.held.entry(pid.to_owned()).or_default();
        held.push(text);
        if ours {
            self.ours.insert(pid.to_owned());
            return self.held.remove(pid).unwrap_or_default();
        }
        if held.len() > 64 {
            held.clear();
        }
        Vec::new()
    }
}
impl Drop for Logcat {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// A simulator writes both streams of an app to files. It looks for their
/// paths below its own data folder, not on this Mac.
pub(super) struct Files {
    dir: tempfile::TempDir,
    stop: Arc<AtomicBool>,
}
impl Files {
    pub fn new(simulator: &Path) -> Result<Self> {
        let dir = tempfile::Builder::new()
            .prefix("rnkit-app-")
            .tempdir_in(simulator.join("tmp"))?;
        let files = Self {
            dir,
            stop: Arc::default(),
        };
        for name in Self::STREAMS {
            let path = files.dir.path().join(name);
            let file = File::create(&path)?;
            drop(file);
            let mut reader = BufReader::new(File::open(path)?);
            let stop = files.stop.clone();
            thread::Builder::new()
                .name("rnkit-output".into())
                .spawn(move || {
                    let mut line = Vec::new();
                    loop {
                        match reader.read_until(b'\n', &mut line) {
                            // A partial line continues with the next read.
                            Ok(n) if n > 0 && line.ends_with(b"\n") => {
                                terminal::app(&String::from_utf8_lossy(&line));
                                line.clear();
                            }
                            Ok(_) if !stop.load(Ordering::Acquire) => {
                                thread::sleep(Duration::from_millis(80));
                            }
                            _ => return,
                        }
                    }
                })?;
        }
        Ok(files)
    }
    const STREAMS: [&'static str; 2] = ["stdout", "stderr"];
    /// The options for `simctl launch`.
    pub fn options(&self) -> impl Iterator<Item = String> + '_ {
        let folder = self.dir.path().file_name().unwrap_or_default();
        Self::STREAMS
            .into_iter()
            .map(move |name| format!("--{name}=/tmp/{}/{name}", folder.to_string_lossy()))
    }
}
impl Drop for Files {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn android_output_excludes_the_crashes_of_other_apps() {
        let mut log = Entries::new("dev.rnkit.app");
        let mut read = |line: &str| log.read(line);
        assert!(read("--------- beginning of main").is_empty());
        assert_eq!(
            read("12-17 20:53:06.919  1234  1250 I rnkit   : count: 1"),
            ["count: 1"]
        );
        assert!(
            read("12-17 20:53:07.000  99  99 E AndroidRuntime: FATAL EXCEPTION: main").is_empty()
        );
        assert!(
            read("12-17 20:53:07.000  99  99 E AndroidRuntime: Process: com.other, PID: 99")
                .is_empty()
        );
        assert!(
            read("12-17 20:53:07.000  77  77 E AndroidRuntime: FATAL EXCEPTION: main").is_empty()
        );
        assert_eq!(
            read("12-17 20:53:07.000  77  77 E AndroidRuntime: Process: dev.rnkit.app, PID: 77"),
            ["FATAL EXCEPTION: main", "Process: dev.rnkit.app, PID: 77"]
        );
    }
}

//! Coalesce editor saves without scanning source trees on a timer.
use anyhow::{Context, Result};
use notify::{Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use rnkit_build::Target;
use std::{
    collections::BTreeSet,
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver},
    },
    time::Duration,
};

// Foundation writes "name.rs.sb-<hex>-<random>" next to the source before
// renaming it. Only the destination is an input to the build.
fn atomic_save_file(name: &str) -> bool {
    let Some((_, suffix)) = name.rsplit_once(".rs.sb-") else {
        return false;
    };
    let Some((id, random)) = suffix.split_once('-') else {
        return false;
    };
    id.len() == 8
        && id.bytes().all(|c| c.is_ascii_hexdigit())
        && random.len() == 6
        && random.bytes().all(|c| c.is_ascii_alphanumeric())
}

/// Names that editors use next to a source while they save it: hidden swap
/// and rsync files, Emacs backups, the write test of Vim and JetBrains copies.
fn editor_file(name: &str) -> bool {
    (name.starts_with('.') && name != ".cargo")
        || name.starts_with('#')
        || name == "4913"
        || name.contains("___jb_")
}

fn relevant(path: &Path, root: &Path, target: Target) -> bool {
    let relative = path.strip_prefix(root).unwrap_or(path);
    if relative
        .file_name()
        .is_some_and(|n| n == "Cargo.toml" || n == "Cargo.lock" || n == "build.rs")
        && relative.components().count() == 1
    {
        return true;
    }
    if let Ok(host) = relative.strip_prefix("hosts")
        && !host.starts_with(target.name())
    {
        return false;
    }
    // Build products are especially noisy on Android and Windows.
    !relative.components().any(|part| {
        let Some(part) = part.as_os_str().to_str() else {
            return false;
        };
        matches!(
            part,
            "target"
                | ".git"
                | ".gradle"
                | ".kotlin"
                | "xcuserdata"
                | "project.xcworkspace"
                | ".DS_Store"
                | ".idea"
                | ".vscode"
        ) || editor_file(part)
            || (part.starts_with("sed")
                && part.len() == 9
                && part[3..].bytes().all(|c| c.is_ascii_alphanumeric()))
            || atomic_save_file(part)
            || part.ends_with('~')
            || part.ends_with(".swp")
            || part.ends_with(".tmp")
    }) && !relative.starts_with("hosts/android/build")
        && !relative.starts_with("hosts/windows/obj")
        && !relative.starts_with("hosts/windows/bin")
        && relative.components().count() > 1
}
#[derive(Default)]
struct Pending {
    full: bool,
    lock: bool,
    files: BTreeSet<PathBuf>,
}

const BATCH_WAIT: Duration = Duration::from_millis(35);
const SOURCE_WAIT: Duration = Duration::from_millis(8);

impl Pending {
    // Most VM edits touch one existing Rust file. Keep the wider window
    // for a project change, a batch of files or a save still in progress.
    fn quiet_period(&self, vm_root: Option<&Path>) -> Duration {
        if !self.full
            && !self.lock
            && self.files.len() == 1
            && let (Some(root), Some(path)) = (vm_root, self.files.first())
            && root
                .join(path)
                .symlink_metadata()
                .is_ok_and(|m| m.is_file() && m.len() != 0)
        {
            return SOURCE_WAIT;
        }
        BATCH_WAIT
    }

    fn add(&mut self, event: &Event, root: &Path, target: Target, extra: &[PathBuf]) -> bool {
        if matches!(event.kind, EventKind::Access(_)) {
            return false;
        }
        if event.need_rescan() {
            self.full = true;
            return true;
        }
        let mut changed = false;
        for path in &event.paths {
            // A build that creates its output folder also changes the parent.
            // Every source inside reports its own event.
            if matches!(event.kind, EventKind::Modify(_)) && path.is_dir() {
                continue;
            }
            let extra_path = extra.iter().any(|base| {
                path.strip_prefix(base)
                    .is_ok_and(|p| !p.starts_with("target"))
            });
            if !extra_path && !relevant(path, root, target) {
                continue;
            }
            changed = true;
            if path.strip_prefix(root) == Ok(Path::new("Cargo.lock")) {
                self.lock = true;
            } else if let Ok(local) = path.strip_prefix(root)
                && local.starts_with("src")
                && path.extension().is_some_and(|e| e == "rs")
                && self.files.len() < 1024
            {
                self.files.insert(local.to_owned());
            } else {
                self.full = true;
            }
        }
        changed
    }
    fn finish(self) -> EventReason {
        if self.full || self.lock {
            EventReason::Rebuild
        } else if self.files.is_empty() {
            EventReason::Idle
        } else {
            EventReason::Sources(self.files)
        }
    }
}
pub(super) enum EventReason {
    Sources(BTreeSet<PathBuf>),
    Rebuild,
    Retry,
    Idle,
    Stop,
}
struct NativeInputs {
    files: BTreeSet<PathBuf>,
    _watch: RecommendedWatcher,
}
impl NativeInputs {
    fn changed(files: &BTreeSet<PathBuf>, event: &Event) -> bool {
        !matches!(event.kind, EventKind::Access(_))
            && (event.need_rescan() || event.paths.iter().any(|path| files.contains(path)))
    }
    fn new(
        files: BTreeSet<PathBuf>,
        pending: Arc<Mutex<Pending>>,
        notify: mpsc::SyncSender<()>,
    ) -> Result<Self> {
        let paths = files.clone();
        let mut watcher = notify::recommended_watcher(move |change: notify::Result<Event>| {
            match change {
                Ok(event) if !Self::changed(&paths, &event) => return,
                Err(err) => eprintln!("Native extension watcher: {err}"),
                _ => {}
            }
            pending.lock().unwrap_or_else(|e| e.into_inner()).full = true;
            let _ = notify.try_send(());
        })?;
        // Editors frequently replace a source with a new inode. Watch the
        // containing directory without subscribing to the whole dependency.
        for parent in files
            .iter()
            .filter_map(|p| p.parent())
            .collect::<BTreeSet<_>>()
        {
            watcher
                .watch(parent, RecursiveMode::NonRecursive)
                .with_context(|| format!("watch native inputs in {}", parent.display()))?;
        }
        Ok(Self {
            files,
            _watch: watcher,
        })
    }
}
// The terminal has one Ctrl+C handler for the lifetime of this CLI.
static INTERRUPTED: AtomicBool = AtomicBool::new(false);
/// End the session as Ctrl+C does.
pub(super) fn interrupt() {
    INTERRUPTED.store(true, Ordering::Release);
}
pub(super) fn interrupted() -> bool {
    INTERRUPTED.load(Ordering::Acquire)
}

pub(super) struct Events {
    built_lock: std::cell::RefCell<Option<(PathBuf, Vec<u8>)>>,
    native: std::cell::RefCell<Option<NativeInputs>>,
    wake: mpsc::SyncSender<()>,
    _watcher: Option<RecommendedWatcher>,
    notices: Receiver<()>,
    pending: Arc<Mutex<Pending>>,
}
impl Events {
    pub fn new(root: &Path, target: Target, dev: bool, extras: &[PathBuf]) -> Result<Self> {
        let (notify, notices) = mpsc::sync_channel(1);
        let wake = notify.clone();
        ctrlc::set_handler(move || {
            INTERRUPTED.store(true, Ordering::Release);
            let _ = wake.try_send(());
        })
        .context("cannot install terminal interrupt handler")?;
        let pending = Arc::new(Mutex::new(Pending::default()));
        let wake = notify.clone();
        let watcher = if dev {
            let queue = pending.clone();
            let root = root.canonicalize()?;
            let source = root.clone();
            let extra = extras
                .iter()
                .map(|path| {
                    path.canonicalize()
                        .with_context(|| format!("watch {}", path.display()))
                })
                .collect::<Result<Vec<_>>>()?;
            let more = extra.clone();
            let trace = std::env::var_os("RNKIT_TRACE_WATCH").is_some();
            let mut watcher = notify::recommended_watcher(move |change: notify::Result<Event>| {
                let mut batch = queue.lock().unwrap_or_else(|e| e.into_inner());
                match change {
                    Ok(event) => {
                        if !batch.add(&event, &source, target, &more) {
                            return;
                        }
                        if trace {
                            eprintln!(
                                "Watch {:?} full={} {:?}",
                                event.kind, batch.full, event.paths
                            );
                        }
                    }
                    Err(err) => {
                        eprintln!("File watcher: {err}");
                        batch.full = true;
                    }
                }
                let _ = notify.try_send(());
            })?;
            watcher.watch(&root, RecursiveMode::NonRecursive)?;
            for path in [
                root.join("src"),
                root.join("assets"),
                root.join("resources"),
                root.join("locales"),
                root.join("hosts").join(target.name()),
            ]
            .into_iter()
            .chain(extra)
            {
                if path.exists() {
                    watcher.watch(&path, RecursiveMode::Recursive)?;
                }
            }
            Some(watcher)
        } else {
            None
        };
        Ok(Self {
            built_lock: Default::default(),
            native: Default::default(),
            wake,
            _watcher: watcher,
            notices,
            pending,
        })
    }
    // Cargo metadata may create *or refresh* the lockfile. Record exactly
    // what the build plan consumed. Later edits must still rebuild the host.
    pub fn remember_lock(&self, root: &Path) {
        let path = root.join("Cargo.lock");
        *self.built_lock.borrow_mut() = std::fs::read(&path).ok().map(|contents| (path, contents));
    }
    pub fn track_extensions(&self, plan: &rnkit_build::Plan) -> Result<()> {
        let files = plan.local_inputs()?;
        let mut current = self.native.borrow_mut();
        if files.is_empty() {
            *current = None;
        } else if current.as_ref().is_none_or(|watch| watch.files != files) {
            *current = Some(NativeInputs::new(
                files,
                self.pending.clone(),
                self.wake.clone(),
            )?);
        }
        Ok(())
    }
    pub fn notifier(&self) -> mpsc::SyncSender<()> {
        self.wake.clone()
    }
    pub fn stopping(&self) -> bool {
        interrupted()
    }
    // Only a probable native rebuild waits for formatter / multi-file saves.
    // Leave host and lock events queued, and never starve continuous edits.
    pub fn merge_sources(&self, saved: &mut BTreeSet<PathBuf>) {
        for _ in 0..5 {
            if self.stopping()
                || self
                    .notices
                    .recv_timeout(Duration::from_millis(95))
                    .is_err()
            {
                break;
            }
            let mut pending = self.pending.lock().unwrap_or_else(|e| e.into_inner());
            if pending.full || pending.lock {
                let _ = self.wake.try_send(());
                break;
            }
            saved.append(&mut pending.files);
        }
    }
    pub fn next(&self, waiting: bool, vm_root: Option<&Path>) -> EventReason {
        if self.stopping() {
            return EventReason::Stop;
        }
        let changed = self
            .notices
            .recv_timeout(Duration::from_millis(300))
            .is_ok();
        if changed {
            // Re-evaluate the delay when another file joins the batch.
            // Never hold the queue lock while waiting for a notification.
            loop {
                let delay = {
                    let batch = self.pending.lock().unwrap_or_else(|e| e.into_inner());
                    if !batch.full && !batch.lock && batch.files.is_empty() {
                        return EventReason::Idle;
                    }
                    batch.quiet_period(vm_root)
                };
                if self.stopping() || self.notices.recv_timeout(delay).is_err() {
                    break;
                }
            }
        }
        if self.stopping() {
            EventReason::Stop
        } else if changed {
            let mut batch = self.pending.lock().unwrap_or_else(|e| e.into_inner());
            if batch.lock
                && self
                    .built_lock
                    .borrow()
                    .as_ref()
                    .is_some_and(|(path, contents)| {
                        std::fs::read(path).is_ok_and(|bytes| bytes == *contents)
                    })
            {
                batch.lock = false;
            }
            std::mem::take(&mut *batch).finish()
        } else if waiting {
            // Inspecting or pressing a control also wakes the watcher. Let
            // those requests finish before replacing their view IDs.
            EventReason::Retry
        } else {
            EventReason::Idle
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_one_populated_source_in_a_vm_preview_uses_the_short_wait() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        std::fs::create_dir(root.join("src")).unwrap();
        let file = root.join("src/main.rs");
        let mut batch = Pending::default();
        let event = |path| Event::new(EventKind::Any).add_path(path);
        let source = event(file.clone());
        batch.add(&source, root, Target::Macos, &[]);
        assert_eq!(batch.quiet_period(Some(root)), BATCH_WAIT);
        std::fs::write(&file, "").unwrap();
        assert_eq!(batch.quiet_period(Some(root)), BATCH_WAIT);
        std::fs::write(&file, "fn main() {}").unwrap();
        batch.add(&source, root, Target::Macos, &[]);
        assert_eq!(batch.quiet_period(None), BATCH_WAIT);
        assert_eq!(batch.quiet_period(Some(root)), SOURCE_WAIT);
        for path in ["Cargo.lock", "assets/image.png", "src/other.rs"] {
            let mut mixed = Pending::default();
            mixed.add(&source, root, Target::Macos, &[]);
            mixed.add(&event(root.join(path)), root, Target::Macos, &[]);
            assert_eq!(mixed.quiet_period(Some(root)), BATCH_WAIT);
        }
    }

    #[test]
    fn batch_keeps_every_unique_source_and_defers_to_host_changes() {
        let root = Path::new("app");
        let mut pending = Pending::default();
        let event = |file: &str| Event::new(EventKind::Any).add_path(root.join(file));
        for name in ["src/a.rs", "src/a.rs", "src/sub/b.rs"] {
            assert!(pending.add(&event(name), root, Target::Web, &[]));
        }
        assert!(!pending.add(&event("src/.tmp.swp"), root, Target::Web, &[]));
        assert_eq!(pending.files.len(), 2);
        assert!(!pending.full);
        pending.add(&event("hosts/web/entry.rs"), root, Target::Web, &[]);
        assert!(matches!(pending.finish(), EventReason::Rebuild));
    }

    #[test]
    fn atomic_source_rename_keeps_the_vm_alive() {
        let root = Path::new("app");
        let mut pending = Pending::default();
        let temp = root.join("src/story.rs.sb-d285bb7b-M288ku");
        let event = Event::new(EventKind::Any).add_path(temp);
        assert!(!pending.add(&event, root, Target::Web, &[]));
        let source = Path::new("src/story.rs");
        assert!(pending.add(&event.add_path(root.join(source)), root, Target::Web, &[]));
        assert!(matches!(pending.finish(), EventReason::Sources(files)
            if files == BTreeSet::from([source.to_owned()])));
        assert!(!atomic_save_file("story.rs.sb-other"));
        assert!(!atomic_save_file("story.rs.sb-d285bb7b-M288ku.png"));
    }

    #[test]
    fn files_of_an_editor_never_build_the_app() {
        for name in [
            "4913",
            ".app.rs.swp",
            ".app.rs.aB12cd",
            "#app.rs#",
            "app.rs~",
            "app.rs___jb_tmp___",
        ] {
            assert!(
                !relevant(
                    &Path::new("/app/src").join(name),
                    Path::new("/app"),
                    Target::Web
                ),
                "{name}"
            );
        }
        assert!(relevant(
            Path::new("/app/src/app.rs"),
            Path::new("/app"),
            Target::Web
        ));
    }
    #[test]
    fn source_build_and_other_platform_events_are_distinct() {
        let path = Path::new("workspace");
        let android = |name: &str| relevant(&path.join(name), path, Target::Android);
        for file in [
            "Cargo.toml",
            "src/screens/home.rs",
            "assets/a.png",
            "hosts/android/src/main/AndroidManifest.xml",
            "src/bin/demo.rs",
        ] {
            assert!(android(file), "{file}");
        }
        for file in [
            "target/debug/build.rs",
            "src/.scratch.swp",
            "src/sed01xcAB",
            "hosts/web/index.html",
            "hosts/android/build/output.apk",
            "hosts/android/.gradle/cache",
            "hosts/windows/obj/stamp",
            ".git/index",
        ] {
            assert!(!android(file), "{file}");
        }
    }
}

//! A baseline belongs to one successful build, never to an intermediate edit.
//! Compare every file to that baseline so a later successful edit can also
//! recover from an invalid one. Only changed files need parsing.
use anyhow::{Context, Result};
use rnkit_live_protocol::{
    Change, Patch, Receipt,
    restore::{Capture, RESTORE_LIMIT, Snapshot},
};
use rnkit_live_syntax::{Source, analyze};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::Write,
    path::{Path, PathBuf},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

type Files = BTreeMap<PathBuf, String>;
pub(super) type Parsed = BTreeMap<PathBuf, Source>;

pub(super) fn stamp() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    format!("{}-{nanos}", std::process::id())
}

fn collect(root: &Path, dir: &Path, files: &mut Files) -> Option<()> {
    for entry in fs::read_dir(dir).ok()? {
        let entry = entry.ok()?;
        let kind = entry.file_type().ok()?;
        let path = entry.path();
        if kind.is_symlink() {
            return None;
        }
        if kind.is_dir() {
            collect(root, &path, files)?;
        } else if kind.is_file() && path.extension().is_some_and(|ext| ext == "rs") {
            let name = path.strip_prefix(root).ok()?.to_owned();
            files.insert(name, fs::read_to_string(path).ok()?);
        }
    }
    Some(())
}
fn sources(root: &Path) -> Option<Files> {
    let mut files = Files::new();
    collect(root, &root.join("src"), &mut files)?;
    Some(files)
}

pub(super) struct Baseline {
    build: String,
    files: Files,
    parsed: Parsed,
    sent: BTreeMap<PathBuf, Vec<Change>>,
    dirty: BTreeSet<PathBuf>,
    sequence: u64,
}
impl Baseline {
    pub fn read(root: &Path, build: &str) -> Option<Self> {
        Some(Self {
            build: build.into(),
            files: sources(root)?,
            parsed: BTreeMap::new(),
            sent: BTreeMap::new(),
            dirty: BTreeSet::new(),
            sequence: 0,
        })
    }
    pub fn for_guest(mut self, stamp: String) -> Self {
        self.build = stamp;
        self
    }
    pub fn unchanged(&self, root: &Path) -> bool {
        sources(root).as_ref() == Some(&self.files)
    }
    pub fn defer(&mut self, paths: BTreeSet<PathBuf>) {
        self.dirty.extend(paths);
    }
    /// The OS already reports the edited paths. Only reopen those files,
    /// plus any unresolved edits from a failed build. Never mix a new label
    /// with an older callback because it was saved in a different file.
    pub fn update(&mut self, root: &Path, paths: BTreeSet<PathBuf>) -> Update {
        self.update_checked(root, paths, Parsed::new())
    }

    pub fn update_checked(
        &mut self,
        root: &Path,
        paths: BTreeSet<PathBuf>,
        parsed: Parsed,
    ) -> Update {
        let recovering = !self.dirty.is_empty();
        self.dirty.extend(paths);
        let Some(next) = self.changes(root, parsed) else {
            return Update::Build;
        };
        self.dirty.clear();
        if !recovering && self.sent == next {
            return Update::Idle;
        }
        let Some(sequence) = self.sequence.checked_add(1) else {
            return Update::Build;
        };
        let changes = next.values().flatten().cloned().collect();
        let Some(json) = Patch::new(&self.build, sequence, changes).encode() else {
            return Update::Build;
        };
        self.sent = next;
        self.sequence = sequence;
        Update::Publish(Edit {
            build: self.build.clone(),
            sequence,
            json,
        })
    }

    fn changes(
        &mut self,
        root: &Path,
        mut parsed: Parsed,
    ) -> Option<BTreeMap<PathBuf, Vec<Change>>> {
        let mut next = self.sent.clone();
        for path in &self.dirty {
            let before = self.files.get(path)?;
            let full = root.join(path);
            if !full.symlink_metadata().ok()?.is_file() {
                return None;
            }
            let name = path.to_str()?;
            // Previously unresolved edits and saves outside a VM preview
            // have no analysis for this event. Read those from disk as usual.
            let after = match parsed.remove(path) {
                Some(screen) => Some(screen),
                None => {
                    let text = fs::read_to_string(&full).ok()?;
                    if &text == before {
                        next.remove(path);
                        continue;
                    }
                    analyze(name, &text).ok()
                }
            };
            // Keep the mounted file's coordinates even if an unresolved
            // edit still fails to parse and has to be revisited.
            let from = match self.parsed.entry(path.clone()) {
                std::collections::btree_map::Entry::Occupied(e) => e.into_mut(),
                std::collections::btree_map::Entry::Vacant(e) => {
                    e.insert(analyze(name, before).ok()?)
                }
            };
            let edits = from.changes(&after?)?;
            if edits.is_empty() {
                next.remove(path);
            } else {
                next.insert(path.clone(), edits);
            }
        }
        Some(next)
    }
}
pub(super) enum Update {
    Build,
    Idle,
    Publish(Edit),
}

/// The client can observe either the last snapshot or the next one.
pub(super) fn publish(path: &Path, body: &str) -> Result<()> {
    let parent = path.parent().context("live cache directory")?;
    let mut next = tempfile::NamedTempFile::new_in(parent)?;
    next.write_all(body.as_bytes())?;
    next.persist(path)?;
    Ok(())
}

pub(super) struct Edit {
    pub(super) build: String,
    pub(super) sequence: u64,
    pub json: String,
}
impl Edit {
    pub fn is_module(&self) -> bool {
        self.json.starts_with("RNKVM1:")
    }
    pub fn verify(&self, bytes: &[u8]) -> Option<Result<usize>> {
        let receipt = Receipt::decode(bytes)?;
        if receipt.build != self.build || receipt.sequence != self.sequence {
            return None;
        }
        Some(if receipt.accepted {
            Ok(receipt.mounted)
        } else if receipt.deferred && self.is_module() {
            Err(Deferred.into())
        } else if receipt.stopped {
            Err(Stopped.into())
        } else if !receipt.api.is_empty() {
            Err(ApiChanged(receipt.api).into())
        } else {
            Err(anyhow::anyhow!("host rejected the development update"))
        })
    }
}

#[derive(Debug)]
pub(super) struct Deferred;
impl std::fmt::Display for Deferred {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Waiting for the native interaction to finish")
    }
}
impl std::error::Error for Deferred {}

/// The new screens call `#[api]` functions that the running app does not have:
/// one was added or changed since the app was built.
#[derive(Debug)]
pub(super) struct ApiChanged(pub String);
impl std::fmt::Display for ApiChanged {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "API code changed ({})", self.0)
    }
}
impl std::error::Error for ApiChanged {}

/// The new screen failed on startup or produced an invalid view tree.
#[derive(Debug)]
pub(super) struct Stopped;
impl std::fmt::Display for Stopped {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("The new screen could not start")
    }
}
impl std::error::Error for Stopped {}

/// A delayed host may still accept the update. It has not rejected the
/// guest or requested a native rebuild.
#[derive(Debug)]
pub(super) struct NoReply;
impl std::fmt::Display for NoReply {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("no reply from running host")
    }
}
impl std::error::Error for NoReply {}

pub(super) fn read_reply<T>(
    file: &Path,
    limit: usize,
    decode: impl Fn(&[u8]) -> Option<T>,
) -> Result<T> {
    read_reply_until(file, limit, decode, Duration::from_millis(1100))
}
pub(super) fn read_reply_until<T>(
    file: &Path,
    limit: usize,
    decode: impl Fn(&[u8]) -> Option<T>,
    timeout: Duration,
) -> Result<T> {
    let until = Instant::now() + timeout;
    while Instant::now() < until {
        if let Ok(meta) = file.symlink_metadata()
            && meta.is_file()
            && meta.len() <= limit as u64
            && let Ok(bytes) = fs::read(file)
            && let Some(value) = decode(&bytes)
        {
            return Ok(value);
        }
        std::thread::sleep(Duration::from_millis(4));
    }
    Err(NoReply.into())
}
pub(super) fn apply(path: &Path, edit: &Edit) -> Result<usize> {
    publish(path, &edit.json)?;
    let timeout = if edit.is_module() {
        Duration::from_secs(8)
    } else {
        Duration::from_millis(1100)
    };
    read_reply_until(
        &path.with_file_name(Receipt::FILE),
        512,
        |bytes| edit.verify(bytes),
        timeout,
    )?
}

pub(super) struct Handoff {
    file: String,
    data: String,
}
impl Handoff {
    pub fn prepare(self, cache: &Path) -> Result<()> {
        publish(&cache.join(self.file), &self.data)
    }
}
fn request_snapshot(path: &Path, request: &Capture) -> Result<Option<Handoff>> {
    let file = Capture::file(&request.next).context("invalid build ID")?;
    let response = path.with_file_name(&file);
    publish(path, &request.encode())?;
    let snapshot = read_reply(&response, RESTORE_LIMIT, |bytes| {
        Snapshot::decode(bytes, &request.next)
    })?;
    let _ = fs::remove_file(response);
    if snapshot.values.is_empty() {
        return Ok(None);
    }
    Ok(Some(Handoff {
        file,
        data: snapshot.encode().context("invalid dev state")?,
    }))
}
pub(super) fn handoff(path: &Path, request: Option<&Capture>) -> Option<Handoff> {
    match request_snapshot(path, request?) {
        Ok(data) => data,
        Err(err) => {
            eprintln!("Previous screen unavailable ({err:#}). Starting with fresh state.");
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn delayed_preview_is_distinct_from_native_incompatibility() {
        let tmp = tempfile::tempdir().unwrap();
        let error =
            read_reply_until::<usize>(&tmp.path().join("missing"), 16, |_| None, Duration::ZERO)
                .unwrap_err();
        assert!(error.is::<NoReply>());
    }

    #[test]
    fn only_a_matching_module_receipt_can_defer_a_screen() {
        let mut edit = Edit {
            build: "kit".into(),
            sequence: 3,
            json: rnkit_live_protocol::module::Retry {
                build: "kit".into(),
                sequence: 3,
                previous: 2,
            }
            .encode(),
        };
        let mut receipt = Receipt {
            build: "kit".into(),
            sequence: 2,
            accepted: false,
            mounted: 0,
            api: String::new(),
            stopped: true,
            deferred: true,
        };
        assert!(edit.verify(receipt.encode().as_bytes()).is_none());
        receipt.sequence = 3;
        let encoded = receipt.encode();
        assert!(
            edit.verify(encoded.as_bytes())
                .unwrap()
                .unwrap_err()
                .is::<Deferred>()
        );
        edit.json = "{}".into();
        assert!(
            edit.verify(encoded.as_bytes())
                .unwrap()
                .unwrap_err()
                .is::<Stopped>()
        );
        let old = br#"{"build":"kit","sequence":3,"mounted":1,"accepted":true}"#;
        assert_eq!(edit.verify(old).unwrap().unwrap(), 1);
    }

    fn write(root: &Path, name: &str, label: &str) {
        fs::write(
            root.join("src").join(name),
            format!(r#"#[screen] fn demo() -> impl View {{ text("{label}") }}"#),
        )
        .unwrap();
    }
    fn all(base: &mut Baseline, root: &Path) -> Update {
        let paths = base.files.keys().cloned().collect();
        base.update(root, paths)
    }
    fn snapshot(base: &mut Baseline, root: &Path) -> Patch {
        let Update::Publish(edit) = all(base, root) else {
            panic!("expected an update")
        };
        Patch::decode(edit.json.as_bytes()).unwrap()
    }
    #[test]
    fn partial_saves_revisit_failed_files_without_parsing_the_rest() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fs::create_dir_all(root.join("src")).unwrap();
        for i in 0..48 {
            write(root, &format!("p{i}.rs"), "original");
        }
        let mut base = Baseline::read(root, "kit").unwrap();
        let edit = |file: &str| BTreeSet::from([PathBuf::from(format!("src/{file}.rs"))]);
        assert!(matches!(base.update(root, edit("p1")), Update::Idle));
        write(root, "p1.rs", "changed");
        assert!(matches!(base.update(root, edit("p1")), Update::Publish(_)));
        assert_eq!(base.parsed.len(), 1);
        assert!(matches!(base.update(root, edit("p1")), Update::Idle));
        fs::write(root.join("src/p2.rs"), "oops(").unwrap();
        assert!(matches!(base.update(root, edit("p2")), Update::Build));
        write(root, "p3.rs", "other");
        assert!(matches!(base.update(root, edit("p3")), Update::Build));
        write(root, "p2.rs", "original");
        let Update::Publish(edit) = base.update(root, edit("p2")) else {
            panic!("missing repair")
        };
        assert_eq!(
            Patch::decode(edit.json.as_bytes()).unwrap().changes.len(),
            2
        );
        assert_eq!(base.parsed.len(), 3);
    }
    #[test]
    fn checked_edits_only_apply_to_the_save_that_was_inspected() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fs::create_dir(root.join("src")).unwrap();
        write(root, "a.rs", "initial");
        write(root, "b.rs", "initial");
        let parts = crate::api::Parts::read(root);
        let mut base = Baseline::read(root, "app-1").unwrap();
        let paths = BTreeSet::from([PathBuf::from("src/a.rs")]);
        write(root, "a.rs", "checked");
        let checked = parts.check(root, &paths, None).unwrap();
        // A second write is already on disk. Its notification comes next.
        fs::write(root.join("src/a.rs"), "fn unfinished(").unwrap();
        let Update::Publish(edit) = base.update_checked(root, paths.clone(), checked.screens)
        else {
            panic!("lost the inspected edit")
        };
        assert!(edit.json.contains("checked"));
        assert!(parts.check(root, &paths, None).unwrap().invalid.is_some());
        base.defer(paths.clone());
        write(root, "b.rs", "pending");
        let other = BTreeSet::from([PathBuf::from("src/b.rs")]);
        let checked = parts.check(root, &other, None).unwrap();
        assert!(matches!(
            base.update_checked(root, other, checked.screens),
            Update::Build
        ));
        write(root, "a.rs", "initial");
        let checked = parts.check(root, &paths, None).unwrap();
        let Update::Publish(edit) = base.update_checked(root, paths, checked.screens) else {
            panic!("lost pending changes")
        };
        assert_eq!(
            Patch::decode(edit.json.as_bytes()).unwrap().changes.len(),
            1
        );
        assert!(edit.json.contains("pending"));
    }
    #[test]
    fn undo_after_syntax_error_republishes_the_mounted_guest_without_a_build() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fs::create_dir(root.join("src")).unwrap();
        write(root, "a.rs", "first");
        let mut base = Baseline::read(root, "app-1").unwrap();
        let paths = BTreeSet::from([PathBuf::from("src/a.rs")]);
        base.defer(paths.clone());
        let Update::Publish(edit) = base.update(root, paths.clone()) else {
            panic!("missing recovery snapshot")
        };
        let patch = Patch::decode(edit.json.as_bytes()).unwrap();
        assert_eq!(patch.build, "app-1");
        assert!(patch.changes.is_empty());
        assert!(matches!(base.update(root, paths), Update::Idle));
    }
    #[test]
    fn snapshots_remember_all_differences_across_errors_and_undos() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fs::create_dir_all(root.join("src/sub")).unwrap();
        write(root, "lib.rs", "one");
        write(root, "sub/a.rs", "two");
        let mut base = Baseline::read(root, "stamp").unwrap();
        assert!(base.unchanged(root));
        write(root, "lib.rs", "첫 번째");
        assert!(!base.unchanged(root));
        let first = snapshot(&mut base, root);
        assert_eq!(first.changes.len(), 1);
        fs::write(root.join("src/sub/a.rs"), "bad (").unwrap();
        assert!(matches!(all(&mut base, root), Update::Build));
        write(root, "sub/a.rs", "둘");
        let second = snapshot(&mut base, root);
        assert_eq!(second.changes.len(), 2);
        assert_eq!(second.changes[0], first.changes[0]);
        assert_eq!(second.changes[1].slot.file, "src/sub/a.rs");
        write(root, "lib.rs", "one");
        write(root, "sub/a.rs", "two");
        assert!(snapshot(&mut base, root).changes.is_empty());
        fs::rename(root.join("src/sub/a.rs"), root.join("src/sub/b.rs")).unwrap();
        assert!(matches!(all(&mut base, root), Update::Build));
    }
    #[test]
    fn publishing_shorter_snapshots_replaces_the_whole_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("rnkit-live.json");
        publish(&path, "123456").unwrap();
        publish(&path, "ok").unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), "ok");
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
    }
}

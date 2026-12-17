//! Cargo serializes its own target directory, but generated inputs, native
//! tool invocations and staged artifacts outlive individual Cargo commands.
use crate::Target;
use anyhow::{Context, Result};
use std::{
    fs::{self, File},
    path::Path,
};

fn open(root: &Path, name: &str) -> Result<File> {
    let dir = root.join("target/rnkit/locks");
    fs::create_dir_all(&dir)?;
    let path = dir.join(name);
    // Keep the empty file in place. Unlinking it after use could give a
    // third process a different file while another process waits on this one.
    File::options()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(&path)
        .with_context(|| format!("cannot open {}", path.display()))
}

// A concurrently spawned tool can briefly inherit the file descriptor.
// Release our lock at the scope boundary even if that copy is still open.
#[must_use]
pub(super) struct Guard(File);

impl Drop for Guard {
    fn drop(&mut self) {
        let _ = self.0.unlock();
    }
}

pub(super) fn manifest(root: &Path, editing: bool) -> Result<Guard> {
    let file = open(root, "project")?;
    if editing {
        file.lock()
    } else {
        file.lock_shared()
    }
    .context("cannot lock the project's host list")?;
    Ok(Guard(file))
}

pub(super) fn host(root: &Path, target: Target) -> Result<Guard> {
    // Native tools can share intermediate directories between profiles of
    // the same host. Unrelated platforms can still build concurrently.
    let file = open(root, target.name())?;
    file.lock()
        .with_context(|| format!("cannot lock {} build outputs", target.name()))?;
    Ok(Guard(file))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::TryLockError;

    #[test]
    fn writers_exclude_only_their_own_host() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let _read = manifest(root, false).unwrap();
        let read_again = open(root, "project").unwrap();
        read_again.try_lock_shared().unwrap();
        let writer = open(root, "project").unwrap();
        assert!(matches!(writer.try_lock(), Err(TryLockError::WouldBlock)));
        let build = host(root, Target::Web).unwrap();
        let next = open(root, "web").unwrap();
        assert!(matches!(next.try_lock(), Err(TryLockError::WouldBlock)));
        let _android = host(root, Target::Android).unwrap();
        // Model a concurrently launched child that has inherited the same
        // open file description and has not yet completed exec.
        let inherited = build.0.try_clone().unwrap();
        drop(build);
        next.try_lock().unwrap();
        drop(inherited);
    }
}

//! Two sessions on one phone install over each other and break each other's
//! connection. The operating system releases a claim when its process ends.
use crate::mobile::Device;
use anyhow::{Result, bail};
use rnkit_build::Target;
use std::{
    fs::{self, File, TryLockError},
    path::{Path, PathBuf},
};

pub(super) struct Claim {
    _lock: File,
    note: PathBuf,
}
impl Drop for Claim {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.note);
    }
}

fn folder() -> PathBuf {
    let user = std::env::var("USER")
        .or_else(|_| std::env::var("USERNAME"))
        .unwrap_or_default();
    let user: String = user.chars().filter(|c| c.is_alphanumeric()).collect();
    std::env::temp_dir().join(format!("rnkit-sessions-{user}"))
}

pub(super) fn claim(target: Target, device: &Device, project: &Path) -> Result<Option<Claim>> {
    claim_in(&folder(), target, device, project)
}
fn claim_in(dir: &Path, target: Target, device: &Device, project: &Path) -> Result<Option<Claim>> {
    let id: String = device
        .id
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect();
    let name = format!("{}-{id}", target.name());
    let note = dir.join(format!("{name}.txt"));
    // A machine without a writable temporary folder can still develop.
    let Ok(lock) = fs::create_dir_all(dir).and_then(|()| File::create(dir.join(name))) else {
        return Ok(None);
    };
    match lock.try_lock() {
        Ok(()) => {
            let _ = fs::write(
                &note,
                format!(
                    "{} (pid {})",
                    crate::terminal::shown(project),
                    std::process::id()
                ),
            );
            Ok(Some(Claim { _lock: lock, note }))
        }
        Err(TryLockError::WouldBlock) => {
            let owner = fs::read_to_string(&note).unwrap_or_else(|_| "another project".into());
            bail!(
                "rnkit is already running on {} for {owner}.\nPress q in that terminal first, or choose another device.",
                device.name
            )
        }
        Err(TryLockError::Error(_)) => Ok(None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn one_session_owns_a_device_until_it_ends() {
        let dir = tempfile::tempdir().unwrap();
        let phone = |id: &str| Device {
            id: id.into(),
            name: "Phone".into(),
        };
        let claim = |id| claim_in(dir.path(), Target::Ios, &phone(id), Path::new("/app"));
        let first = claim("A-1").unwrap().unwrap();
        let error = claim("A-1").err().unwrap().to_string();
        assert!(error.contains("Phone") && error.contains("/app"));
        assert!(claim("B-2").unwrap().is_some());
        drop(first);
        assert!(claim("A-1").unwrap().is_some());
    }
}

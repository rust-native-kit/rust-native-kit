//! Two sessions on one phone install over each other and break each other's
//! connection. The newest one takes the device and the older one ends. The
//! operating system releases a claim when its process ends.
use crate::mobile::Device;
use anyhow::{Result, bail};
use rnkit_build::Target;
use std::{
    fs::{self, File, TryLockError},
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::{Duration, Instant},
};

const POLL: Duration = Duration::from_millis(100);
/// A compiler call can keep the session from ending by itself.
const GRACE: Duration = Duration::from_secs(3);
const PATIENCE: Duration = Duration::from_secs(10);

pub(super) struct Claim {
    _lock: File,
    done: Arc<AtomicBool>,
}
impl Drop for Claim {
    fn drop(&mut self) {
        self.done.store(true, Ordering::Release);
    }
}

fn folder() -> PathBuf {
    let user = std::env::var("USER")
        .or_else(|_| std::env::var("USERNAME"))
        .unwrap_or_default();
    let user: String = user.chars().filter(|c| c.is_alphanumeric()).collect();
    std::env::temp_dir().join(format!("rnkit-sessions-{user}"))
}

pub(super) fn claim(target: Target, device: &Device) -> Result<Option<Claim>> {
    let name = device.name.clone();
    claim_in(&folder(), target, device, move |done| {
        println!("\nA newer rnkit took over {name}. This session ends.");
        crate::watch::interrupt();
        let since = Instant::now();
        while !done.load(Ordering::Acquire) {
            if since.elapsed() > GRACE {
                crate::keys::restore_terminal();
                std::process::exit(0);
            }
            thread::sleep(POLL);
        }
    })
}

fn claim_in(
    dir: &Path,
    target: Target,
    device: &Device,
    leave: impl FnOnce(&AtomicBool) + Send + 'static,
) -> Result<Option<Claim>> {
    let id: String = device
        .id
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect();
    let name = format!("{}-{id}", target.name());
    let request = dir.join(format!("{name}.next"));
    // A machine without a writable temporary folder can still develop.
    let Ok(lock) = fs::create_dir_all(dir).and_then(|()| File::create(dir.join(name))) else {
        return Ok(None);
    };
    let since = Instant::now();
    let mut asked = false;
    loop {
        match lock.try_lock() {
            Ok(()) => break,
            Err(TryLockError::Error(_)) => return Ok(None),
            Err(TryLockError::WouldBlock) => {}
        }
        if crate::watch::interrupted() || since.elapsed() > PATIENCE {
            let _ = fs::remove_file(&request);
            bail!(
                "Another rnkit keeps using {}. Stop it in its terminal and try again.",
                device.name
            );
        }
        if !asked {
            println!("Taking over {} from another rnkit session", device.name);
            asked = true;
        }
        if !request.exists() && fs::write(&request, "").is_err() {
            return Ok(None);
        }
        thread::sleep(POLL);
    }
    // This request was for the previous owner.
    let _ = fs::remove_file(&request);
    let done = Arc::new(AtomicBool::new(false));
    let ended = done.clone();
    thread::Builder::new()
        .name("rnkit-session".into())
        .spawn(move || {
            while !ended.load(Ordering::Acquire) {
                if request.exists() {
                    return leave(&ended);
                }
                thread::sleep(POLL);
            }
        })?;
    Ok(Some(Claim { _lock: lock, done }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;
    #[test]
    fn the_newest_session_takes_the_device_from_the_older_one() {
        let dir = tempfile::tempdir().unwrap();
        let phone = |id: &str| Device {
            id: id.into(),
            name: "Phone".into(),
        };
        let (tx, rx) = mpsc::channel();
        let first = claim_in(dir.path(), Target::Ios, &phone("A-1"), move |_| {
            tx.send(()).unwrap();
        })
        .unwrap()
        .unwrap();
        // Another device does not disturb it.
        let other = claim_in(dir.path(), Target::Ios, &phone("B-2"), |_| panic!()).unwrap();
        assert!(other.is_some() && rx.try_recv().is_err());
        let owner = thread::spawn(move || {
            rx.recv_timeout(PATIENCE).unwrap();
            drop(first);
        });
        let second = claim_in(dir.path(), Target::Ios, &phone("A-1"), |_| panic!()).unwrap();
        assert!(second.is_some());
        owner.join().unwrap();
        // The new owner must not answer the request that it made itself.
        thread::sleep(POLL * 3);
    }
}

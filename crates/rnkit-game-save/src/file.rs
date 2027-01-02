use std::{
    fs::{self, File, OpenOptions},
    io::{self, Read, Seek, Write},
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

fn sibling(path: &Path, suffix: &str) -> PathBuf {
    let mut result = path.as_os_str().to_owned();
    result.push(suffix);
    PathBuf::from(result)
}
pub fn backup_path(path: impl AsRef<Path>) -> PathBuf {
    sibling(path.as_ref(), ".bak")
}
fn directory(path: &Path) -> io::Result<&Path> {
    let Some(dir) = path.parent() else {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "expected file path",
        ));
    };
    Ok(if dir.as_os_str().is_empty() {
        Path::new(".")
    } else {
        dir
    })
}

/// Serialize read/modify/replace operations across cooperating processes.
/// The sidecar remains in place. The OS releases the lock even after a crash.
#[derive(Debug)]
pub struct FileGuard {
    _lock: File,
}
impl FileGuard {
    fn open(path: &Path) -> io::Result<File> {
        fs::create_dir_all(directory(path)?)?;
        OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(sibling(path, ".lock"))
    }
    /// Wait for another writer to finish. Intended for build tools and
    /// background workers. Use try_acquire on a frame or UI thread.
    pub fn acquire(path: impl AsRef<Path>) -> io::Result<Self> {
        let file = Self::open(path.as_ref())?;
        file.lock()?;
        Ok(Self { _lock: file })
    }
    pub fn try_acquire(path: impl AsRef<Path>) -> io::Result<Self> {
        let path = path.as_ref();
        let file = Self::open(path)?;
        file.try_lock().map_err(|err| match err {
            fs::TryLockError::WouldBlock => io::Error::new(
                io::ErrorKind::WouldBlock,
                format!("another writer is using {}", path.display()),
            ),
            fs::TryLockError::Error(e) => e,
        })?;
        Ok(Self { _lock: file })
    }
}

/// A limit is enforced even when the file grows between stat and read.
pub fn read_bounded(path: impl AsRef<Path>, limit: usize) -> io::Result<Vec<u8>> {
    let path = path.as_ref();
    let meta = fs::symlink_metadata(path)?;
    if !meta.file_type().is_file() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "expected a regular file",
        ));
    }
    let too_large = || {
        io::Error::new(
            io::ErrorKind::FileTooLarge,
            "file exceeds the configured limit",
        )
    };
    if meta.len() > limit as u64 {
        return Err(too_large());
    }
    let file = File::open(path)?;
    let mut bytes = Vec::with_capacity(meta.len() as usize);
    file.take((limit as u64).saturating_add(1))
        .read_to_end(&mut bytes)?;
    if bytes.len() > limit {
        return Err(too_large());
    }
    Ok(bytes)
}
struct Temporary(Option<PathBuf>);
impl Drop for Temporary {
    fn drop(&mut self) {
        if let Some(path) = self.0.take() {
            let _ = fs::remove_file(path);
        }
    }
}
fn create(dir: &Path) -> io::Result<(Temporary, File)> {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    for _ in 0..128 {
        let name = format!(
            ".rnkit-{}-{}.partial",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        );
        let path = dir.join(name);
        let mut opts = OpenOptions::new();
        opts.read(true).write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            opts.mode(0o600);
        }
        match opts.open(&path) {
            Ok(file) => return Ok((Temporary(Some(path)), file)),
            Err(err) if err.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(err) => return Err(err),
        }
    }
    Err(io::Error::new(
        io::ErrorKind::AlreadyExists,
        "cannot allocate a unique temporary file",
    ))
}

/// Temporarily write in the destination directory. Compare the readback to
/// the already validated bytes, then atomically replace the destination.
/// A directory sync error can be reported after a successful rename. Read
/// the slot before retrying a transaction after an I/O error.
pub fn atomic_write(path: impl AsRef<Path>, bytes: &[u8]) -> io::Result<()> {
    atomic_write_with(
        path,
        |file| file.write_all(bytes),
        |file| {
            let mut block = [0u8; 16 * 1024];
            for part in bytes.chunks(block.len()) {
                file.read_exact(&mut block[..part.len()])?;
                if part != &block[..part.len()] {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidData,
                        "temporary file differs from submitted data",
                    ));
                }
            }
            if file.read(&mut block[..1])? != 0 {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "unexpected trailing data",
                ));
            }
            Ok(())
        },
    )
}

/// Stream a large document to a sibling temporary, then verify the result
/// from disk before the rename. An error from either closure aborts the write.
pub fn atomic_write_with(
    path: impl AsRef<Path>,
    write: impl FnOnce(&mut File) -> io::Result<()>,
    verify: impl FnOnce(&mut File) -> io::Result<()>,
) -> io::Result<()> {
    let path = path.as_ref();
    let dir = directory(path)?;
    fs::create_dir_all(dir)?;
    let (mut temp, mut file) = create(dir)?;
    write(&mut file)?;
    file.sync_all()?;
    file.rewind()?;
    verify(&mut file)?;
    drop(file);
    fs::rename(temp.0.as_ref().unwrap(), path)?;
    temp.0 = None;
    #[cfg(unix)]
    File::open(dir)?.sync_all()?;
    Ok(())
}

/// Editor document writes validate both generations before changing either
/// name. Invalid old files require an explicit recovery decision.
pub fn checked_replace(
    path: impl AsRef<Path>,
    bytes: &[u8],
    limit: usize,
    validate: impl Fn(&[u8]) -> io::Result<()>,
) -> io::Result<()> {
    replace(path.as_ref(), bytes, limit, validate, |_| true)
}

/// Commit only if the file still contains the bytes the editor read. None
/// means create-only. Cooperating editors compare and replace under one lock.
/// On conflict both the file and its backup are left untouched.
pub fn checked_replace_if(
    path: impl AsRef<Path>,
    bytes: &[u8],
    limit: usize,
    expected: Option<&[u8]>,
    validate: impl Fn(&[u8]) -> io::Result<()>,
) -> io::Result<()> {
    replace(path.as_ref(), bytes, limit, validate, |current| {
        current == expected
    })
}
fn replace(
    path: &Path,
    bytes: &[u8],
    limit: usize,
    validate: impl Fn(&[u8]) -> io::Result<()>,
    accept: impl FnOnce(Option<&[u8]>) -> bool,
) -> io::Result<()> {
    if bytes.len() > limit {
        return Err(io::Error::from(io::ErrorKind::FileTooLarge));
    }
    validate(bytes)?;
    let _lock = FileGuard::try_acquire(path)?;
    let previous = match read_bounded(path, limit) {
        Ok(old) => Some(old),
        Err(e) if e.kind() == io::ErrorKind::NotFound => None,
        Err(e) => return Err(e),
    };
    if !accept(previous.as_deref()) {
        return Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            "changed on disk. Reopen or save a copy",
        ));
    }
    if let Some(old) = previous {
        validate(&old)?;
        if old == bytes {
            return Ok(());
        }
        atomic_write(backup_path(path), &old)?;
    }
    atomic_write(path, bytes)
}

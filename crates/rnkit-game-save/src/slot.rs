use crate::{FileGuard, atomic_write, backup_path, read_bounded};
use serde::{Serialize, de::DeserializeOwned};
use serde_json::Value;
use std::{
    fmt, io,
    marker::PhantomData,
    path::{Path, PathBuf},
};

const MAGIC: &[u8; 8] = b"RNKSAVE\0";
const FORMAT: u16 = 1;
const HEADER: usize = 28;
const FOOTER: usize = 4;
const DEFAULT_MAX: usize = 8 * 1024 * 1024;

/// Stable game identifier plus a monotonically increasing data schema.
/// Migration consumes one older JSON value and produces the next schema.
/// It must be deterministic and free of side effects. Reading never rewrites.
pub trait SaveData: Serialize + DeserializeOwned {
    const GAME: &'static str;
    const VERSION: u32 = 1;
    fn validate(&self) -> Result<(), String> {
        Ok(())
    }
    fn migrate(from: u32, _value: Value) -> Result<Value, String> {
        Err(format!("no migration from data version {from}"))
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    Primary,
    Backup,
}
/// Compare the pair, including the checksum, when guarding stale writes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Revision {
    pub generation: u64,
    pub checksum: u32,
}
#[derive(Debug)]
pub struct Loaded<T> {
    pub data: T,
    pub revision: Revision,
    pub source: Source,
    pub stored_version: u32,
}
#[derive(Debug)]
pub enum Error {
    Io(io::Error),
    InvalidConfig,
    Limit,
    Corrupt(&'static str),
    Format(u16),
    OtherGame,
    Future(u32),
    Migration { from: u32, message: String },
    Invalid(String),
    Conflict { actual: Option<Revision> },
    Exhausted,
}
impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(e) => write!(f, "save I/O failed ({e})"),
            Self::InvalidConfig => write!(f, "invalid game identifier, version or save limit"),
            Self::Limit => write!(f, "save exceeds byte budget"),
            Self::Corrupt(s) => write!(f, "damaged save ({s})"),
            Self::Format(v) => write!(f, "unsupported save container {v}"),
            Self::OtherGame => write!(f, "the save belongs to a different game"),
            Self::Future(v) => write!(f, "save requires a newer game (schema {v})"),
            Self::Migration { from, message } => {
                write!(f, "migration from schema {from} failed ({message})")
            }
            Self::Invalid(s) => write!(f, "invalid save ({s})"),
            Self::Conflict { actual } => write!(
                f,
                "save changed since loading (current revision {actual:?})"
            ),
            Self::Exhausted => write!(f, "save generation overflow"),
        }
    }
}
impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        if let Self::Io(e) = self {
            Some(e)
        } else {
            None
        }
    }
}
impl From<io::Error> for Error {
    fn from(e: io::Error) -> Self {
        if e.kind() == io::ErrorKind::FileTooLarge {
            Self::Limit
        } else {
            Self::Io(e)
        }
    }
}

#[derive(Debug)]
pub struct Slot<T> {
    path: PathBuf,
    limit: usize,
    _type: PhantomData<fn() -> T>,
}
impl<T> Clone for Slot<T> {
    fn clone(&self) -> Self {
        Self {
            path: self.path.clone(),
            limit: self.limit,
            _type: PhantomData,
        }
    }
}
impl<T: SaveData> Slot<T> {
    /// Store under an application-owned data directory. The slot also owns
    /// the adjacent .bak and .lock names. The byte limit includes the header.
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self {
            path: path.into(),
            limit: DEFAULT_MAX,
            _type: PhantomData,
        }
    }
    pub fn with_limit(mut self, bytes: usize) -> Self {
        self.limit = bytes;
        self
    }
    pub fn path(&self) -> &Path {
        &self.path
    }
    pub fn backup(&self) -> PathBuf {
        backup_path(&self.path)
    }
    fn config(&self) -> Result<(), Error> {
        if T::GAME.is_empty()
            || T::GAME.len() > 255
            || T::VERSION == 0
            || self.limit > u32::MAX as usize
            || self.limit <= HEADER + T::GAME.len() + FOOTER
        {
            return Err(Error::InvalidConfig);
        }
        Ok(())
    }
    fn decode(&self, b: &[u8], source: Source) -> Result<Loaded<T>, Error> {
        if b.len() < HEADER + FOOTER || !b.starts_with(MAGIC) {
            return Err(Error::Corrupt("header"));
        }
        let format = u16::from_le_bytes(b[8..10].try_into().unwrap());
        if format != FORMAT {
            return Err(Error::Format(format));
        }
        let end = b.len() - FOOTER;
        let checksum = u32::from_le_bytes(b[end..].try_into().unwrap());
        if crc32fast::hash(&b[..end]) != checksum {
            return Err(Error::Corrupt("checksum"));
        }
        let version = u32::from_le_bytes(b[10..14].try_into().unwrap());
        let generation = u64::from_le_bytes(b[14..22].try_into().unwrap());
        let split = HEADER + u16::from_le_bytes(b[22..24].try_into().unwrap()) as usize;
        let bytes = u32::from_le_bytes(b[24..28].try_into().unwrap()) as usize;
        if split.checked_add(bytes) != Some(end) || version == 0 || generation == 0 {
            return Err(Error::Corrupt("length or revision"));
        }
        if b[HEADER..split] != *T::GAME.as_bytes() {
            return Err(Error::OtherGame);
        }
        if version > T::VERSION {
            return Err(Error::Future(version));
        }
        if T::VERSION - version > 128 {
            return Err(Error::Migration {
                from: version,
                message: "too many migration steps".into(),
            });
        }
        let json = &b[split..end];
        let data: T = if version == T::VERSION {
            serde_json::from_slice(json).map_err(|e| Error::Invalid(e.to_string()))?
        } else {
            let mut v = serde_json::from_slice(json).map_err(|e| Error::Invalid(e.to_string()))?;
            for from in version..T::VERSION {
                v = T::migrate(from, v).map_err(|message| Error::Migration { from, message })?;
            }
            serde_json::from_value(v).map_err(|e| Error::Invalid(e.to_string()))?
        };
        data.validate().map_err(Error::Invalid)?;
        Ok(Loaded {
            data,
            revision: Revision {
                generation,
                checksum,
            },
            source,
            stored_version: version,
        })
    }
    fn encode(&self, data: &T, generation: u64) -> Result<Vec<u8>, Error> {
        data.validate().map_err(Error::Invalid)?;
        let mut bytes = Vec::new();
        bytes.extend_from_slice(MAGIC);
        bytes.extend_from_slice(&FORMAT.to_le_bytes());
        bytes.extend_from_slice(&T::VERSION.to_le_bytes());
        bytes.extend_from_slice(&generation.to_le_bytes());
        bytes.extend_from_slice(&(T::GAME.len() as u16).to_le_bytes());
        bytes.extend_from_slice(&[0; 4]);
        bytes.extend_from_slice(T::GAME.as_bytes());
        let start = bytes.len();
        let mut budget = Budget {
            bytes: &mut bytes,
            limit: self.limit - FOOTER,
        };
        serde_json::to_writer(&mut budget, data).map_err(|e| {
            if e.io_error_kind() == Some(io::ErrorKind::FileTooLarge) {
                Error::Limit
            } else {
                Error::Invalid(e.to_string())
            }
        })?;
        let length = bytes.len() - start;
        bytes[24..28].copy_from_slice(&(length as u32).to_le_bytes());
        let checksum = crc32fast::hash(&bytes);
        bytes.extend_from_slice(&checksum.to_le_bytes());
        Ok(bytes)
    }
    fn read(&self, path: &Path, source: Source) -> Result<Option<(Loaded<T>, Vec<u8>)>, Error> {
        let contents = match read_bounded(path, self.limit) {
            Ok(b) => b,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(e.into()),
        };
        let value = self.decode(&contents, source)?;
        Ok(Some((value, contents)))
    }
    fn current(&self) -> Result<Option<(Loaded<T>, Vec<u8>)>, Error> {
        self.config()?;
        match self.read(&self.path, Source::Primary) {
            Ok(Some(v)) => Ok(Some(v)),
            Ok(None) => self.read(&self.backup(), Source::Backup),
            Err(e @ Error::Corrupt(_)) => match self.read(&self.backup(), Source::Backup)? {
                Some(v) => Ok(Some(v)),
                None => Err(e),
            },
            Err(e) => Err(e),
        }
    }
    /// Missing both files is a new game. A damaged primary may recover from
    /// backup. Unsupported versions, domains and validation failures surface
    /// to the caller and never silently downgrade to an older file.
    pub fn load(&self) -> Result<Option<Loaded<T>>, Error> {
        Ok(self.current()?.map(|(v, _)| v))
    }
    pub fn write(&self, data: &T) -> Result<Revision, Error> {
        self.store(None, data)
    }
    /// Use None to require that no save exists yet.
    pub fn write_if(&self, expected: Option<Revision>, data: &T) -> Result<Revision, Error> {
        self.store(Some(expected), data)
    }
    fn store(&self, expected: Option<Option<Revision>>, data: &T) -> Result<Revision, Error> {
        self.config()?;
        let _guard = FileGuard::try_acquire(&self.path)?;
        let old = self.current()?;
        let actual = old.as_ref().map(|(v, _)| v.revision);
        if expected.is_some_and(|rev| rev != actual) {
            return Err(Error::Conflict { actual });
        }
        let generation = actual
            .map_or(0, |v| v.generation)
            .checked_add(1)
            .ok_or(Error::Exhausted)?;
        let bytes = self.encode(data, generation)?;
        let next = self.decode(&bytes, Source::Primary)?.revision;
        if let Some((record, bytes)) = old
            && record.source == Source::Primary
        {
            atomic_write(self.backup(), &bytes)?;
        }
        atomic_write(&self.path, &bytes)?;
        Ok(next)
    }
}
struct Budget<'a> {
    bytes: &'a mut Vec<u8>,
    limit: usize,
}
impl io::Write for Budget<'_> {
    fn write(&mut self, b: &[u8]) -> io::Result<usize> {
        if b.len() > self.limit.saturating_sub(self.bytes.len()) {
            return Err(io::Error::from(io::ErrorKind::FileTooLarge));
        }
        self.bytes.extend_from_slice(b);
        Ok(b.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

//! Synchronous host storage. Use on a worker when opening a database.
//! Unlike device::secrets these values are never sent to the screen VM.
use std::{fmt, path::PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum StorageError {
    InvalidName,
    Missing,
    NoAccess,
    Unavailable,
    Unsupported,
}
impl fmt::Display for StorageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::InvalidName => "invalid storage name",
            Self::Missing => "missing credential for existing data",
            Self::NoAccess => "no access to the user credential store in this session",
            Self::Unavailable => "application storage unavailable",
            Self::Unsupported => "storage unavailable on this platform",
        })
    }
}
impl std::error::Error for StorageError {}

fn directory(root: PathBuf, app_id: &str) -> Result<PathBuf, StorageError> {
    if app_id.is_empty()
        || app_id.starts_with('.')
        || app_id.ends_with('.')
        || !app_id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
    {
        return Err(StorageError::InvalidName);
    }
    if !root.is_absolute() {
        return Err(StorageError::Unavailable);
    }
    Ok(root.join(app_id))
}

/// The app-specific directory for persistent native data. Pass the same
/// stable application identifier on every build. Creates it if needed.
pub fn data_dir(app_id: &str) -> Result<PathBuf, StorageError> {
    let dir = directory(data_root()?, app_id)?;
    std::fs::create_dir_all(&dir).map_err(|_| StorageError::Unavailable)?;
    Ok(dir)
}

fn data_root() -> Result<PathBuf, StorageError> {
    #[cfg(target_os = "android")]
    return rnkit_android::storage::data_root().ok_or(StorageError::Unavailable);
    #[cfg(target_vendor = "apple")]
    return std::env::var_os("HOME")
        .map(|home| PathBuf::from(home).join("Library/Application Support"))
        .ok_or(StorageError::Unavailable);
    #[cfg(windows)]
    return std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .ok_or(StorageError::Unavailable);
    #[cfg(not(any(target_os = "android", target_vendor = "apple", windows)))]
    Err(StorageError::Unsupported)
}

/// Location of an older Android database key. The app previously stored
/// Base64 ciphertext and IV as separate entries in SharedPreferences,
/// using AES-GCM with an Android Keystore alias and a 128-bit tag.
/// Only declare this for a compatible installation.
#[derive(Clone, Copy)]
pub struct AndroidWrappedKey<'a> {
    pub preferences: &'a str,
    pub ciphertext: &'a str,
    pub iv: &'a str,
    pub alias: &'a str,
}

/// Small native credentials scoped by a stable service name. Use from
/// native service initialization or inside an #[api] function. Return
/// only the application result to the screen, never the key itself.
pub struct SecretStore<'a> {
    service: &'a str,
    #[cfg(target_os = "android")]
    legacy: Option<AndroidWrappedKey<'a>>,
}
impl<'a> SecretStore<'a> {
    pub const fn new(service: &'a str) -> Self {
        Self {
            service,
            #[cfg(target_os = "android")]
            legacy: None,
        }
    }

    /// Opt in to importing an old Android key when an existing database
    /// has no entry under its new name. All other hosts ignore this setting.
    /// Ordinary get/set calls and new databases never use the old key.
    pub const fn with_legacy_android_key(self, key: AndroidWrappedKey<'a>) -> Self {
        #[cfg(target_os = "android")]
        return Self {
            legacy: Some(key),
            ..self
        };
        #[cfg(not(target_os = "android"))]
        {
            let _ = key;
            self
        }
    }

    fn check(&self, key: &str) -> Result<(), StorageError> {
        if [self.service, key]
            .iter()
            .any(|s| s.is_empty() || s.contains('\0'))
        {
            return Err(StorageError::InvalidName);
        }
        Ok(())
    }

    /// Missing credentials return Ok(None). An inaccessible store is an error.
    pub fn get(&self, key: &str) -> Result<Option<String>, StorageError> {
        self.check(key)?;
        backend::get(self.service, key)
    }
    pub fn set(&self, key: &str, value: &str) -> Result<(), StorageError> {
        self.check(key)?;
        backend::set(self.service, key, value)
    }
    pub fn remove(&self, key: &str) -> Result<(), StorageError> {
        self.check(key)?;
        backend::remove(self.service, key)
    }

    /// For initial provisioning of a new database. A 32-byte random key
    /// is returned as lowercase hex only after the OS confirms the write.
    /// If a database might already exist, use [Self::database_key].
    /// Serializes concurrent initializers within this process.
    pub fn get_or_create_key(&self, key: &str) -> Result<String, StorageError> {
        self.database_key(key, false)
    }

    /// Retrieve the native key for a database. Only a new database may
    /// provision a key. Missing credentials for an existing database must
    /// be recovered by the app or explicitly reported to the user.
    pub fn database_key(&self, key: &str, database_exists: bool) -> Result<String, StorageError> {
        static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
        let _guard = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let stored = self.get(key)?;
        #[cfg(target_os = "android")]
        if let Some(legacy) = self.legacy
            && database_exists
            && stored.is_none()
        {
            let original = rnkit_android::storage::wrapped_preference(
                legacy.preferences,
                legacy.ciphertext,
                legacy.iv,
                legacy.alias,
            )
            .map_err(|_| StorageError::Unavailable)?
            .filter(|value| !value.is_empty())
            .ok_or(StorageError::Missing)?;
            self.set(key, &original)?;
            return Ok(original);
        }
        provide_key(Ok(stored), database_exists, || self.provision(key))
    }

    fn provision(&self, key: &str) -> Result<String, StorageError> {
        let mut bytes = [0u8; 32];
        getrandom::fill(&mut bytes).map_err(|_| StorageError::Unavailable)?;
        let value = bytes.iter().map(|b| format!("{b:02x}")).collect::<String>();
        self.set(key, &value)?;
        Ok(value)
    }
}

fn provide_key(
    stored: Result<Option<String>, StorageError>,
    database_exists: bool,
    provision: impl FnOnce() -> Result<String, StorageError>,
) -> Result<String, StorageError> {
    match stored? {
        Some(value) if !value.is_empty() => Ok(value),
        None if !database_exists => provision(),
        _ => Err(StorageError::Missing),
    }
}

#[cfg(any(target_os = "macos", target_os = "ios", windows))]
mod backend {
    use super::StorageError;
    use keyring::{Entry, Error};

    fn storage_error(error: Error) -> StorageError {
        // Preserve the reason without including credential names or values.
        match error {
            Error::NoStorageAccess(_) => StorageError::NoAccess,
            Error::Invalid(..) => StorageError::InvalidName,
            _ => StorageError::Unavailable,
        }
    }

    fn entry(service: &str, key: &str) -> Result<Entry, StorageError> {
        Entry::new(service, key).map_err(storage_error)
    }
    pub fn get(service: &str, key: &str) -> Result<Option<String>, StorageError> {
        match entry(service, key)?.get_password() {
            Ok(value) => Ok(Some(value)),
            Err(Error::NoEntry) => Ok(None),
            Err(error) => Err(storage_error(error)),
        }
    }
    pub fn set(service: &str, key: &str, value: &str) -> Result<(), StorageError> {
        entry(service, key)?
            .set_password(value)
            .map_err(storage_error)
    }
    pub fn remove(service: &str, key: &str) -> Result<(), StorageError> {
        match entry(service, key)?.delete_credential() {
            Ok(()) | Err(Error::NoEntry) => Ok(()),
            Err(error) => Err(storage_error(error)),
        }
    }
}

#[cfg(target_os = "android")]
mod backend {
    use super::StorageError;
    use rnkit_android::storage;
    pub fn get(service: &str, key: &str) -> Result<Option<String>, StorageError> {
        storage::get(service, key).map_err(|_| StorageError::Unavailable)
    }
    pub fn set(service: &str, key: &str, value: &str) -> Result<(), StorageError> {
        storage::set(service, key, value).map_err(|_| StorageError::Unavailable)
    }
    pub fn remove(service: &str, key: &str) -> Result<(), StorageError> {
        storage::remove(service, key).map_err(|_| StorageError::Unavailable)
    }
}
#[cfg(not(any(target_os = "android", target_os = "macos", target_os = "ios", windows)))]
mod backend {
    use super::StorageError;
    pub fn get(_: &str, _: &str) -> Result<Option<String>, StorageError> {
        Err(StorageError::Unsupported)
    }
    pub fn set(_: &str, _: &str, _: &str) -> Result<(), StorageError> {
        Err(StorageError::Unsupported)
    }
    pub fn remove(_: &str, _: &str) -> Result<(), StorageError> {
        Err(StorageError::Unsupported)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(any(target_os = "macos", windows))]
    #[test]
    #[ignore = "uses the signed-in user's OS credential store with an isolated test item"]
    fn native_store_roundtrip() -> Result<(), StorageError> {
        let id = format!("dev.rnkit.test.{:016x}", getrandom::u64().unwrap());
        let store = SecretStore::new(&id);
        let dir = data_dir(&id)?;
        assert!(dir.is_dir() && dir.ends_with(&id));
        std::fs::remove_dir(dir).unwrap();
        assert!(store.get("db")?.is_none());
        assert!(matches!(
            store.database_key("db", true),
            Err(StorageError::Missing)
        ));
        let generated = store.database_key("db", false)?;
        let stored = SecretStore::new(&id).database_key("db", true);
        store.remove("db")?;
        assert!(store.get("db")?.is_none());
        assert!(stored? == generated);
        assert_eq!(generated.len(), 64);
        Ok(())
    }

    #[test]
    fn only_a_missing_key_for_new_data_allows_provisioning() {
        let never = || panic!("unexpected key replacement");
        for exists in [true, false] {
            assert_eq!(
                provide_key(Ok(Some("old".into())), exists, never).unwrap(),
                "old"
            );
            assert_eq!(
                provide_key(Err(StorageError::Unavailable), exists, never),
                Err(StorageError::Unavailable)
            );
            assert_eq!(
                provide_key(Ok(Some(String::new())), exists, never),
                Err(StorageError::Missing)
            );
        }
        assert_eq!(
            provide_key(Ok(None), true, never),
            Err(StorageError::Missing)
        );
        assert_eq!(
            provide_key(Ok(None), false, || Ok("new".into())).unwrap(),
            "new"
        );
    }
    #[test]
    fn directory_has_one_validated_component() {
        let root = std::env::temp_dir();
        let name = "org.example.reader";
        assert_eq!(directory(root.clone(), name).unwrap(), root.join(name));
        for bad in [
            "", ".", "..", "../db", "a/b", "a\\b", "/tmp", "C:db", "db.", ".private", "a\0b",
        ] {
            assert_eq!(directory(root.clone(), bad), Err(StorageError::InvalidName));
        }
        assert_eq!(
            directory("relative".into(), name),
            Err(StorageError::Unavailable)
        );
    }
    #[test]
    fn rejects_invalid_names_before_opening_the_os_store() {
        assert_eq!(
            SecretStore::new("").get("db"),
            Err(StorageError::InvalidName)
        );
        assert_eq!(
            SecretStore::new("org.example.reader").get("x\0y"),
            Err(StorageError::InvalidName)
        );
    }
}

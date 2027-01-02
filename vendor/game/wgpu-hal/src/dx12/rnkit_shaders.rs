//! RNKit: translated shaders, kept for the next device and the next start.
//! See vendor/game/README.md.
use alloc::{format, string::String, sync::Arc, vec::Vec};
use core::hash::{Hash as _, Hasher as _};
use std::{
    collections::HashMap,
    fs,
    hash::DefaultHasher,
    path::{Path, PathBuf},
    sync::OnceLock,
};

use parking_lot::Mutex;

/// A new name leaves the files of an older layout behind.
const FOLDER: &str = "RNKit/shaders-1";
/// Bytes on the disk before the oldest files go, and what then remains.
const LIMIT: u64 = 128 << 20;
const KEEP: u64 = 64 << 20;

static KNOWN: Mutex<Option<HashMap<u128, Arc<[u8]>>>> = Mutex::new(None);

/// Everything that decides about the translation.
pub(super) struct Question<'a> {
    pub compiler: &'a str,
    pub source: &'a str,
    pub entry: &'a str,
    pub stage: &'a str,
    pub debug: bool,
    pub small_types: bool,
}
fn sum(salt: u8, data: &[&[u8]]) -> u64 {
    let mut hasher = DefaultHasher::new();
    salt.hash(&mut hasher);
    data.iter().for_each(|part| part.hash(&mut hasher));
    hasher.finish()
}
impl Question<'_> {
    pub(super) fn key(&self) -> u128 {
        let flags = [u8::from(self.debug), u8::from(self.small_types)];
        let all = [
            self.compiler.as_bytes(),
            self.source.as_bytes(),
            self.entry.as_bytes(),
            self.stage.as_bytes(),
            &flags,
        ];
        u128::from(sum(1, &all)) << 64 | u128::from(sum(2, &all))
    }
}

/// `RNKIT_SHADER_CACHE=0` writes nothing to the disk.
fn folder() -> Option<&'static Path> {
    static PLACE: OnceLock<Option<PathBuf>> = OnceLock::new();
    PLACE
        .get_or_init(|| {
            if std::env::var("RNKIT_SHADER_CACHE").is_ok_and(|v| v == "0") {
                return None;
            }
            let place = PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join(FOLDER);
            fs::create_dir_all(&place).ok()?;
            tidy(&place);
            Some(place)
        })
        .as_deref()
}
fn tidy(place: &Path) {
    let Ok(list) = fs::read_dir(place) else {
        return;
    };
    let mut files: Vec<_> = list
        .flatten()
        .filter_map(|file| {
            let data = file.metadata().ok().filter(|d| d.is_file())?;
            Some((data.modified().ok()?, data.len(), file.path()))
        })
        .collect();
    let mut total: u64 = files.iter().map(|(_, size, _)| size).sum();
    if total <= LIMIT {
        return;
    }
    files.sort();
    for (_, size, path) in files {
        if total <= KEEP {
            break;
        }
        if fs::remove_file(path).is_ok() {
            total -= size;
        }
    }
}
fn file(place: &Path, key: u128) -> PathBuf {
    place.join(format!("{key:032x}.dxil"))
}
/// The shader, if the file is complete and unchanged.
fn checked(mut data: Vec<u8>) -> Option<Vec<u8>> {
    let end = data.len().checked_sub(8).filter(|n| *n > 0)?;
    let expected = u64::from_le_bytes(data[end..].try_into().ok()?);
    data.truncate(end);
    (sum(3, &[&data]) == expected).then_some(data)
}

pub(super) fn find(key: u128) -> Option<Vec<u8>> {
    if let Some(found) = KNOWN.lock().as_ref().and_then(|known| known.get(&key)) {
        return Some(found.to_vec());
    }
    let shader = checked(fs::read(file(folder()?, key)).ok()?)?;
    remember(key, &shader);
    Some(shader)
}
fn remember(key: u128, shader: &[u8]) {
    let mut known = KNOWN.lock();
    known
        .get_or_insert_with(HashMap::new)
        .insert(key, shader.into());
}
pub(super) fn keep(key: u128, shader: &[u8]) {
    remember(key, shader);
    let Some(place) = folder() else { return };
    let mut data = shader.to_vec();
    data.extend(sum(3, &[shader]).to_le_bytes());
    // Another program may read or write the same shader right now.
    let unique: String = format!("{key:032x}.{}.tmp", std::process::id());
    let part = place.join(unique);
    if fs::write(&part, data).is_err() || fs::rename(&part, file(place, key)).is_err() {
        let _ = fs::remove_file(part);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_damaged_file_is_not_a_shader() {
        let mut data = b"DXBC and more".to_vec();
        data.extend(sum(3, &[b"DXBC and more"]).to_le_bytes());
        assert_eq!(checked(data.clone()).unwrap(), b"DXBC and more");
        for i in 0..data.len() {
            let mut bad = data.clone();
            bad[i] ^= 1;
            assert!(checked(bad).is_none());
            assert!(checked(data[..i].to_vec()).is_none());
        }
    }
    #[test]
    fn every_part_of_the_question_counts() {
        let ask = |compiler, source, entry, stage, debug, small_types| {
            let question = Question {
                compiler,
                source,
                entry,
                stage,
                debug,
                small_types,
            };
            question.key()
        };
        let base = ask("a", "b", "c", "d", false, false);
        assert_eq!(base, ask("a", "b", "c", "d", false, false));
        for other in [
            ask("ab", "", "c", "d", false, false),
            ask("a", "x", "c", "d", false, false),
            ask("a", "b", "x", "d", false, false),
            ask("a", "b", "c", "x", false, false),
            ask("a", "b", "c", "d", true, false),
            ask("a", "b", "c", "d", false, true),
        ] {
            assert_ne!(base, other);
        }
    }
}

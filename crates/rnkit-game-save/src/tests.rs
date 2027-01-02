use crate::*;
use serde::{Deserialize, Serialize};
use std::{fs, io};
use tempfile::tempdir;

#[derive(Debug, Serialize, Deserialize)]
struct Old {
    xp: u32,
}
impl SaveData for Old {
    const GAME: &'static str = "sky";
}
#[derive(Debug, Serialize, Deserialize)]
struct Hero {
    xp: u32,
    flags: String,
}
impl SaveData for Hero {
    const GAME: &'static str = "sky";
    const VERSION: u32 = 3;
    fn validate(&self) -> Result<(), String> {
        if self.xp > 9000 {
            return Err("xp above limit".into());
        }
        Ok(())
    }
    fn migrate(from: u32, mut value: Value) -> Result<Value, String> {
        match from {
            1 => value["keys"] = "start".into(),
            2 => value["flags"] = value["keys"].take(),
            _ => return Err("wrong version".into()),
        }
        Ok(value)
    }
}
#[derive(Serialize, Deserialize)]
struct Different;
impl SaveData for Different {
    const GAME: &'static str = "farm";
}
fn hero(xp: u32) -> Hero {
    Hero {
        xp,
        flags: "first".into(),
    }
}
#[test]
fn migration_is_pure_and_an_old_binary_cannot_downgrade() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("profile/slot1");
    let old = Slot::<Old>::new(&path);
    let slot = Slot::<Hero>::new(&path);
    assert!(slot.load().unwrap().is_none());
    let rev = old.write_if(None, &Old { xp: 123 }).unwrap();
    let bytes = fs::read(&path).unwrap();
    let got = slot.load().unwrap().unwrap();
    assert_eq!(
        (got.stored_version, got.data.xp, got.data.flags.as_str()),
        (1, 123, "start")
    );
    assert_eq!(fs::read(&path).unwrap(), bytes);
    assert!(matches!(
        Slot::<Different>::new(&path).write(&Different),
        Err(Error::OtherGame)
    ));
    let changed = slot.write_if(Some(rev), &got.data).unwrap();
    assert_eq!(changed.generation, 2);
    assert!(
        matches!(slot.write_if(Some(rev),&hero(2)),Err(Error::Conflict{actual:Some(r)}) if r==changed)
    );
    assert!(matches!(old.write(&Old { xp: 777 }), Err(Error::Future(3))));
    assert!(matches!(old.load(), Err(Error::Future(3))));
    assert_eq!(fs::read(slot.backup()).unwrap(), bytes);
    assert_eq!(slot.load().unwrap().unwrap().data.xp, 123);
}
#[test]
fn torn_or_corrupt_write_recovers_without_overwriting_the_last_valid_save() {
    let dir = tempdir().unwrap();
    let slot = Slot::new(dir.path().join("a"));
    slot.write(&hero(7)).unwrap();
    slot.write(&hero(11)).unwrap();
    let mut primary = fs::read(slot.path()).unwrap();
    for length in 0..primary.len() {
        fs::write(slot.path(), &primary[..length]).unwrap();
        let recovered = slot.load().unwrap().unwrap();
        assert_eq!(recovered.source, Source::Backup);
        assert_eq!(recovered.data.xp, 7);
    }
    primary[36] ^= 0x80;
    fs::write(slot.path(), primary).unwrap();
    let stamp = slot.load().unwrap().unwrap().revision;
    let backup = fs::read(slot.backup()).unwrap();
    slot.write_if(Some(stamp), &hero(8)).unwrap();
    assert_eq!(fs::read(slot.backup()).unwrap(), backup);
    assert_eq!(slot.load().unwrap().unwrap().data.xp, 8);
    fs::write(slot.path(), b"bad").unwrap();
    fs::write(slot.backup(), b"bad too").unwrap();
    assert!(matches!(slot.write(&hero(9)), Err(Error::Corrupt(_))));
    assert_eq!(fs::read(slot.path()).unwrap(), b"bad");
}
#[test]
fn invalid_data_limit_and_writer_exclusion() {
    let dir = tempdir().unwrap();
    let slot = Slot::new(dir.path().join("one")).with_limit(160);
    slot.write(&hero(1)).unwrap();
    let before = fs::read(slot.path()).unwrap();
    assert!(matches!(slot.write(&hero(9001)), Err(Error::Invalid(_))));
    let mut large = hero(2);
    large.flags = "a".repeat(808);
    assert!(matches!(slot.write(&large), Err(Error::Limit)));
    let _hold = FileGuard::try_acquire(slot.path()).unwrap();
    assert!(
        matches!(slot.write(&hero(2)),Err(Error::Io(e)) if e.kind()==io::ErrorKind::WouldBlock)
    );
    assert_eq!(fs::read(slot.path()).unwrap(), before);
}
#[test]
fn worker_drains_on_close_reports_errors_and_keeps_order() {
    let dir = tempdir().unwrap();
    let slot = Slot::new(dir.path().join("one"));
    let writer = SaveWriter::new(slot.clone(), 4).unwrap();
    let a = writer.submit_if(None, hero(9)).unwrap();
    let b = writer.submit_if(None, hero(21)).unwrap();
    let c = writer.submit(hero(11)).unwrap();
    writer.close().unwrap();
    assert_eq!(a.wait().unwrap().generation, 1);
    assert!(matches!(b.wait(), Err(Error::Conflict { .. })));
    assert_eq!(c.wait().unwrap().generation, 2);
    assert_eq!(slot.load().unwrap().unwrap().data.xp, 11);
}
#[test]
fn document_restore_and_failed_save_are_distinct() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("a.scene");
    let check = |b: &[u8]| {
        serde_json::from_slice::<Value>(b)
            .map(|_| ())
            .map_err(io::Error::other)
    };
    checked_replace(&path, b"{}", 8, check).unwrap();
    checked_replace(&path, b"[]", 8, check).unwrap();
    assert!(checked_replace(&path, b"broken", 8, check).is_err());
    assert_eq!(fs::read(&path).unwrap(), b"[]");
    assert_eq!(fs::read(backup_path(&path)).unwrap(), b"{}");
    fs::write(&path, b"invalid").unwrap();
    assert!(checked_replace(&path, b"{}", 8, check).is_err());
    assert_eq!(fs::read(&path).unwrap(), b"invalid");
    assert_eq!(fs::read(backup_path(&path)).unwrap(), b"{}");
    assert!(fs::read_dir(dir.path()).unwrap().all(|f| {
        !f.unwrap()
            .file_name()
            .to_string_lossy()
            .ends_with(".partial")
    }));
}
#[test]
fn checkpoints_coalesce_and_reject_stale_owners() {
    let dir = tempdir().unwrap();
    let slot = Slot::new(dir.path().join("one"));
    let (mut a, _) = Checkpoints::open(slot.clone()).unwrap();
    let (mut stale, _) = Checkpoints::open(slot.clone()).unwrap();
    for i in 1..=500 {
        a.submit(hero(i)).unwrap();
    }
    a.flush().unwrap();
    assert!(!a.pending());
    assert_eq!(slot.load().unwrap().unwrap().data.xp, 500);
    stale.submit(hero(1)).unwrap();
    assert!(matches!(stale.flush(), Err(Error::Conflict { .. })));
    assert!(stale.stopped());
    a.submit(hero(700)).unwrap();
    a.submit(hero(800)).unwrap();
    drop(a);
    assert_eq!(slot.load().unwrap().unwrap().data.xp, 800);
}

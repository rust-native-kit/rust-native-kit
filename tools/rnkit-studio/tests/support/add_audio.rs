use super::silence;
use rnkit_game::{
    assets::{ClipBudget, Platform},
    save::{FileGuard, backup_path},
};
use rnkit_studio::Project;
use std::fs;

#[test]
fn add_clip_from_another_directory_then_reuse_and_package_both_revisions() {
    let library = tempfile::tempdir().unwrap();
    let root = tempfile::tempdir().unwrap();
    silence::write(library.path()).unwrap();
    let file = library.path().join("silent.wav");
    let original = fs::read(&file).unwrap();
    fs::write(
        root.path().join("game.json"),
        r#"{"assets":"art/index.json"}"#,
    )
    .unwrap();
    let p = Project::open(root.path()).unwrap();
    let first = p.add_audio("Door Bell.WAV", &file).unwrap();
    assert_eq!(first.as_str(), "audio.door-bell");
    let initial = fs::read(&p.assets).unwrap();
    assert_eq!(first, p.add_audio("Door Bell.WAV", &file).unwrap());
    assert_eq!(initial, fs::read(&p.assets).unwrap());
    assert!(!backup_path(&p.assets).exists());
    assert_eq!(fs::read(&file).unwrap(), original);
    // A second silent clip with a different sample rate and the same name.
    let mut changed = original.clone();
    changed[24..28].copy_from_slice(&24000u32.to_le_bytes());
    changed[28..32].copy_from_slice(&48000u32.to_le_bytes());
    fs::write(&file, &changed).unwrap();
    let second = p.add_audio("Door Bell.WAV", &file).unwrap();
    assert_ne!(first, second);
    assert_eq!(second, p.add_audio("Door Bell.WAV", &file).unwrap());
    assert_eq!(fs::read(backup_path(&p.assets)).unwrap(), initial);
    let paths = p.sound_paths([first.clone(), second.clone()]).unwrap();
    assert_ne!(paths[&first], paths[&second]);
    assert!(paths[&first].starts_with(p.root.join("art/sounds")));
    assert_eq!(fs::read(&paths[&first]).unwrap(), original);
    assert_eq!(fs::read(&paths[&second]).unwrap(), changed);
    let mut b = ClipBudget::default();
    assert_eq!(b.load_file(&paths[&first]).unwrap().rate(), 48000);
    assert_eq!(b.load_file(&paths[&second]).unwrap().rate(), 24000);
    let third = p.add_audio("종소리.wav", &file).unwrap();
    assert!(third.as_str().starts_with("audio.clip-"));
    assert!(
        p.sound_paths([third.clone()]).unwrap()[&third]
            .to_string_lossy()
            .contains("종소리")
    );
    assert!(
        p.compile_assets(Platform::Portable)
            .unwrap()
            .starts_with("3 assets")
    );
}

#[test]
fn invalid_picks_and_conflicts_leave_original_assets_alone() {
    let tmp = tempfile::tempdir().unwrap();
    silence::write(tmp.path()).unwrap();
    let p = Project::open(tmp.path()).unwrap();
    let src = p.root.join("silent.wav");
    let original = fs::read(&p.assets).unwrap();
    for name in [
        "file.mp3",
        "wrong.ogg",
        "../outside.wav",
        "sub/a.wav",
        "C:\\outside.wav",
    ] {
        assert!(p.add_audio(name, &src).is_err());
    }
    let bad = p.root.join("bad.wav");
    fs::write(&bad, b"RIFF").unwrap();
    assert!(p.add_audio("bad.wav", &bad).is_err());
    fs::File::create(&bad)
        .unwrap()
        .set_len((16 << 20) + 1)
        .unwrap();
    assert!(p.add_audio("huge.wav", &bad).is_err());
    assert!(!p.root.join("sounds").exists());
    let guard = FileGuard::try_acquire(&p.assets).unwrap();
    assert!(p.add_audio("bell.wav", &src).is_err());
    drop(guard);
    assert!(
        fs::read_dir(p.root.join("sounds"))
            .unwrap()
            .next()
            .is_none()
    );
    assert_eq!(fs::read(&p.assets).unwrap(), original);
    let duplicate=br#"{"version":1,"assets":[{"id":"a","kind":"audio","source":"a.wav"},{"id":"a","kind":"audio","source":"b.wav"}]}"#;
    fs::write(&p.assets, duplicate).unwrap();
    assert!(p.add_audio("bell.wav", &src).is_err());
    assert_eq!(fs::read(&p.assets).unwrap(), duplicate);
    assert!(!backup_path(&p.assets).exists());
    fs::write(&p.assets, &original).unwrap();
    let id = p.add_audio("Bell.wav", &src).unwrap();
    let dest = p.sound_paths([id.clone()]).unwrap()[&id].clone();
    fs::write(&dest, b"changed outside Studio").unwrap();
    let list = fs::read(&p.assets).unwrap();
    assert!(p.add_audio("Bell.wav", &src).is_err());
    assert_eq!(fs::read(dest).unwrap(), b"changed outside Studio");
    assert_eq!(fs::read(&p.assets).unwrap(), list);
    assert_eq!(fs::read(backup_path(&p.assets)).unwrap(), original);
}

#[cfg(unix)]
#[test]
fn import_does_not_follow_an_external_sounds_directory() {
    use std::os::unix::fs::symlink;
    let project = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    silence::write(project.path()).unwrap();
    let p = Project::open(project.path()).unwrap();
    symlink(outside.path(), p.root.join("sounds")).unwrap();
    assert!(p.add_audio("file.wav", &p.root.join("silent.wav")).is_err());
    assert!(fs::read_dir(outside.path()).unwrap().next().is_none());
    assert_eq!(p.manifest().unwrap().unwrap().assets.len(), 1);
}

#[test]
fn vorbis_import_preserves_timing_and_does_not_register_a_truncated_source() {
    let project = tempfile::tempdir().unwrap();
    let source = tempfile::tempdir().unwrap();
    let p = Project::open(project.path()).unwrap();
    let bytes =
        include_bytes!("../../../../crates/rnkit-game-audio/tests/fixtures/silent-48k-mono.ogg");
    let path = source.path().join("loop.ogg");
    fs::write(&path, &bytes[..bytes.len() - 1]).unwrap();
    assert!(p.add_audio("loop.ogg", &path).is_err());
    assert!(!p.assets.exists());
    fs::write(&path, bytes).unwrap();
    let id = p.add_audio("Loop.Ogg", &path).unwrap();
    let files = p.sound_paths([id.clone()]).unwrap();
    let mut budget = ClipBudget::default();
    let clip = budget.load_file(&files[&id]).unwrap();
    assert_eq!((clip.rate(), clip.frames()), (48000, 4800));
    p.compile_assets(Platform::Portable).unwrap();
    let mut pack =
        rnkit_game::assets::Bundle::open(p.root.join("target/rnkit-studio/Portable.rnp")).unwrap();
    let copy = budget.load_bundle(&mut pack, &id).unwrap();
    assert_eq!((copy.rate(), copy.frames()), (48000, 4800));
}

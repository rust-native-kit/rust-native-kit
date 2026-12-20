use super::*;
use std::io::Cursor;
const ROOT: [u8; 32] = [9; 32];
const KEY: [u8; 32] = [8; 32];
pub(crate) fn host() -> Host {
    Host {
        root: sign::public(ROOT).unwrap(),
        app_id: "dev.fixture".into(),
        target: "ios".into(),
        host_api: 3,
        code_version: 10,
    }
}
pub(crate) fn bundle(v: u64) -> (Vec<u8>, Vec<u8>) {
    let wasm = wat::parse_str(
        "(module (func (export \"run_event\") (param i64) (result i64) i64.const 0))",
    )
    .unwrap();
    let bytes = Module::compile(&wasm).unwrap().image().unwrap();
    signed(v, bytes)
}
fn signed(v: u64, bytes: Vec<u8>) -> (Vec<u8>, Vec<u8>) {
    let expires = now().unwrap() + 3600;
    let cert =
        sign::authorize(ROOT, host().app_id, sign::public(KEY).unwrap(), 1, expires).unwrap();
    let (_, index) = sign::Package {
        target: "ios".into(),
        code_version: v,
        host_api: 2,
        rollout_percent: 50,
        expires,
        bridge_version: rnkit_vm_bridge::VERSION,
    }
    .sign(cert, KEY, &bytes)
    .unwrap();
    (index, bytes)
}

#[test]
fn rejects_tampering_foreign_keys_target_host_and_replay() {
    let (meta, mut image) = bundle(11);
    assert_eq!(host().verify(&meta, &image).unwrap(), 11);
    for bad in [
        Host {
            root: sign::public([5; 32]).unwrap(),
            ..host()
        },
        Host {
            target: "android".into(),
            ..host()
        },
        Host {
            host_api: 1,
            ..host()
        },
        Host {
            code_version: 11,
            ..host()
        },
        Host {
            app_id: "other".into(),
            ..host()
        },
    ] {
        assert!(bad.verify(&meta, &image).is_err());
    }
    let mut idx: Index = serde_json::from_slice(&meta).unwrap();
    idx.release.rollout_percent = 100;
    assert!(
        host()
            .verify(&serde_json::to_vec(&idx).unwrap(), &image)
            .is_err()
    );
    idx.release.bytecode_version += 1;
    idx.signature = hex::encode(
        ed25519_compact::KeyPair::from_seed(ed25519_compact::Seed::new(KEY))
            .sk
            .sign(message(b"RNK-release-1\0", &idx.release).unwrap(), None),
    );
    assert!(
        host()
            .verify(&serde_json::to_vec(&idx).unwrap(), &image)
            .is_err()
    );
    image[0] ^= 1;
    assert!(host().verify(&meta, &image).is_err());
}
#[test]
fn interrupted_download_and_rollout_do_not_change_the_boot_choice() {
    let tmp = tempfile::tempdir().unwrap();
    let store = Store::open(tmp.path(), host()).unwrap();
    let (meta, bytes) = bundle(14);
    assert!(
        store
            .check_with(50, |url| {
                assert_eq!(url, "latest.json");
                Ok(Cursor::new(meta.clone()))
            })
            .unwrap()
            .is_none()
    );
    assert!(
        store
            .check_with(2, |url| Ok(Cursor::new(if url == "latest.json" {
                &meta[..]
            } else {
                &bytes[..3]
            })))
            .is_err()
    );
    assert!(!store.start(|_, _| panic!()).unwrap().is_patch());
    assert_eq!(
        store
            .check_with(2, |url| Ok(Cursor::new(if url == "latest.json" {
                &meta
            } else {
                &bytes
            })))
            .unwrap(),
        Some(14)
    );
    std::fs::write(tmp.path().join("14.rnkitpatch"), b"corrupt").unwrap();
    assert!(!store.start(|_, _| panic!()).unwrap().is_patch());
    assert!(store.stage(&meta, &bytes).is_err());
}
#[cfg(feature = "host")]
#[test]
fn signed_trap_or_runaway_guest_falls_back_before_mount() {
    let tmp = tempfile::tempdir().unwrap();
    let s = Store::open(tmp.path(), host()).unwrap();
    for (i, body) in ["unreachable", "(loop br 0) unreachable"]
        .iter()
        .enumerate()
    {
        let wasm = wat::parse_str(format!(
            "(module (func (export \"run_event\") (param i64) (result i64) {body}))"
        ))
        .unwrap();
        let (index, bytes) = signed(
            i as u64 + 11,
            Module::compile(&wasm).unwrap().image().unwrap(),
        );
        s.stage(&index, &bytes).unwrap();
        assert!(!s.activate().unwrap().is_patch());
        assert!(s.stage(&index, &bytes).is_err());
    }
}

#[cfg(feature = "host")]
pub(crate) fn button_bundle(version: u64, label: &str, trap: bool) -> (Vec<u8>, Vec<u8>) {
    use rnkit_renderer::{Kind, Layout, commands::Command};
    let commands = rnkit_vm_bridge::encode(vec![
        Command::Create(1, 0, Kind::Button, Layout::default()),
        Command::Text(1, label.into()),
    ]);
    let data = commands
        .iter()
        .map(|b| format!("\\{b:02x}"))
        .collect::<String>();
    let empty = rnkit_vm_bridge::encode(vec![]);
    let empty_data = empty
        .iter()
        .map(|b| format!("\\{b:02x}"))
        .collect::<String>();
    let empty_descriptor = ((empty.len() as u64) << 32) + 4096;
    let descriptor = (commands.len() as u64) << 32;
    let on_press = if trap {
        "(if (i32.eqz (i32.load8_u (i32.const 8192))) (then unreachable))"
    } else {
        ""
    };
    let wasm = wat::parse_str(format!(
        r#"(module
        (memory 1) (data (i32.const 0) "{data}") (data (i32.const 4096) "{empty_data}")
        (func (export "run_event") (param i64) (result i64) i64.const {descriptor})
        (func (export "prepare_input") (param i32) (result i32) i32.const 8192)
        (func (export "input") (result i64)
            {on_press}
            i64.const {empty_descriptor})
    )"#
    ))
    .unwrap();
    signed(version, Module::compile(&wasm).unwrap().image().unwrap())
}

#[cfg(feature = "host")]
#[test]
fn a_crashing_event_discards_guest_and_mounts_the_native_root() {
    let (meta, bytes) = button_bundle(12, "Updated button", true);
    let tmp = tempfile::tempdir().unwrap();
    let store = Store::open(tmp.path(), host()).unwrap();
    store.stage(&meta, &bytes).unwrap();
    let mut launch = store.activate().unwrap();
    assert!(launch.is_patch());
    assert!(launch.first_frame_presented().is_err());
    let mut ui = rnkit_runtime::Runtime::new(rnkit_test::TestRenderer::default());
    ui.mount(rnkit_components::text("Bundled"));
    let id = ui
        .renderer()
        .buttons("Updated button")
        .next()
        .expect("guest root");
    launch.first_frame_presented().unwrap();
    assert!(ui.press(id), "deliver the recovery batch to command hosts");
    assert_eq!(ui.renderer().labels(), ["Bundled"]);
    assert!(launch.confirm().is_err());
    // The host reports a failed event at once, as `Startup::failed` does.
    launch.reject_failed().unwrap();
    drop(launch);
    assert!(!store.activate().unwrap().is_patch());
}

#[test]
fn public_config_is_scoped_to_a_safe_native_target_and_feed() {
    let h = host();
    let config = Config {
        app_id: h.app_id,
        root: hex::encode(h.root),
        code_version: h.code_version,
        host_api: h.host_api,
        feeds: [("ios".into(), "https://example.org/releases/ios/".into())].into(),
    };
    assert_eq!(config.host("ios").unwrap().root, h.root);
    assert!(config.host("android").is_err());
    for id in [
        "",
        ".",
        "../tmp",
        "dev..app",
        "dev/app",
        "app\\data",
        "C:app",
    ] {
        assert!(
            Config {
                app_id: id.into(),
                ..config.clone()
            }
            .validate()
            .is_err()
        );
    }
    for url in [
        "http://example.org",
        "https://",
        "https://name@example.org",
        "https://example.org/../a",
        "https://example.org/?key=test",
        "https://example.org/#anchor",
    ] {
        assert!(
            Config {
                feeds: [("ios".into(), url.into())].into(),
                ..config.clone()
            }
            .validate()
            .is_err(),
            "{url}"
        );
    }
    assert!(
        Config {
            feeds: [("web".into(), "https://example.org".into())].into(),
            ..config.clone()
        }
        .validate()
        .is_err()
    );
    assert!(
        Config {
            host_api: 0,
            ..config.clone()
        }
        .validate()
        .is_err()
    );
    assert!(
        Config {
            code_version: 0,
            ..config.clone()
        }
        .validate()
        .is_err()
    );
    assert!(
        Config {
            root: "invalid".into(),
            ..config
        }
        .validate()
        .is_err()
    );
}

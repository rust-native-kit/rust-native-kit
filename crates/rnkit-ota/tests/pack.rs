//! Exercise a real CLI-produced image in the same VM as an embedded host.
//! The fixture is external so no private keys or compiled applications ship.
#![cfg(feature = "host")]
use rnkit_ota::{Host, Store};
use std::{env, fs, path::PathBuf, time::Duration};

#[test]
#[ignore = "requires a signed iOS app fixture made with rnkit ota pack"]
fn launch_confirm_and_replace_with_newer_binary() {
    let root = env::var("RNKIT_TEST_OTA_ROOT").unwrap();
    let release = PathBuf::from(env::var_os("RNKIT_TEST_OTA_DIR").unwrap());
    let index = fs::read(release.join("latest.json")).unwrap();
    let image = fs::read(
        fs::read_dir(release.join("patches"))
            .unwrap()
            .next()
            .unwrap()
            .unwrap()
            .path(),
    )
    .unwrap();
    let tmp = tempfile::tempdir().unwrap();
    let host = Host {
        app_id: env::var("RNKIT_TEST_OTA_APP").unwrap(),
        target: "ios".into(),
        code_version: 100,
        host_api: 1,
        root: hex::decode(root).unwrap().try_into().unwrap(),
    };
    let store = Store::open(tmp.path(), host.clone()).unwrap();
    assert_eq!(store.stage(&index, &image).unwrap(), 101);
    {
        let mut launch = store.activate().unwrap();
        assert!(launch.is_patch());
        let mut ui = rnkit_runtime::Runtime::new(rnkit_test::TestRenderer::default());
        ui.mount(rnkit_components::text("Bundled fallback"));
        launch.first_frame_presented().unwrap();
        assert!(!ui.renderer().labels().contains(&"Bundled fallback"));
        eprintln!("Mounted {} controls", ui.renderer().controls().len());
        assert!(!ui.renderer().controls().is_empty());
        assert!(launch.confirm().is_err());
        std::thread::sleep(Duration::from_secs(10));
        launch.confirm().unwrap();
    }
    let upgraded = Store::open(
        tmp.path(),
        Host {
            code_version: 102,
            ..host
        },
    )
    .unwrap();
    let launch = upgraded.activate().unwrap();
    assert!(!launch.is_patch());
    assert_eq!(launch.code_version(), 102);
}

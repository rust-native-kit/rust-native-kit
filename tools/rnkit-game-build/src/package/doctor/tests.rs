use super::*;
use serde_json::json;

fn read(path: &Path) -> Report {
    inspect(&Args {
        project: path.to_path_buf(),
        target: None,
        json: true,
    })
}

fn fixture() -> Result<tempfile::TempDir> {
    let root = tempfile::tempdir()?;
    let dir = root.path().join("my game");
    fs::create_dir_all(dir.join("src"))?;
    fs::write(
        dir.join("Cargo.toml"),
        r#"[workspace]
[package]
name = "sample"
version = "0.1.0"
edition = "2024"
[dependencies]
rnkit-game = { path = "../sdk", default-features = false, features = ["3d"] }
[features]
packaged = []
scene-ui = ["rnkit-game/2d"]
scene-audio = ["rnkit-game/audio"]
"#,
    )?;
    fs::write(
        dir.join("build.rs"),
        "fn main(){std::fs::write(\"CALLED\", \"\").unwrap();panic!()}",
    )?;
    fs::write(dir.join("src/main.rs"), "fn main(){}")?;
    let sdk = root.path().join("sdk");
    fs::create_dir_all(sdk.join("src"))?;
    fs::write(sdk.join("src/lib.rs"), "")?;
    fs::write(
        sdk.join("Cargo.toml"),
        r#"[package]
name="rnkit-game"
version="0.1.0"
edition="2024"
[features]
audio=[]
2d=[]
3d=[]
physics2d=[]
physics3d=[]
"#,
    )?;
    Ok(root)
}

fn scene(dir: &Path) -> Result<()> {
    fs::write(dir.join("game.json"),json!({"version":1,"package":"sample","bundle_id":"dev.team.sample","title":"Sample","dimension":"3d","assets":"assets.json"}).to_string())?;
    fs::write(
        dir.join("assets.json"),
        json!({"version":1,"assets":[{"id":"main","kind":"scene","source":"start.scene"}]})
            .to_string(),
    )?;
    fs::write(dir.join("start.scene"),json!({"version":1,"name":"scene","next_id":2,"nodes":{
        "1":{"name":"Play","components":{"rnkit.widget":rnkit_game_scene::WidgetData::default()}}
    }}).to_string())?;
    Ok(())
}

#[test]
fn detects_stale_path_dependency_without_building_or_editing_the_lock() -> Result<()> {
    let root = fixture()?;
    let dir = root.path().join("my game");
    let out = cargo()
        .current_dir(&dir)
        .args(["generate-lockfile", "--offline"])
        .output()?;
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let file = dir.join("Cargo.lock");
    let locked = fs::read(&file)?;
    let good = read(&dir);
    assert!(
        good.ok
            && good
                .checks
                .iter()
                .any(|c| c.id == "lock" && c.level == "ok")
    );
    let dep = root.path().join("sdk/Cargo.toml");
    fs::write(&dep, fs::read_to_string(&dep)?.replace("0.1.0", "0.1.1"))?;
    let stale = read(&dir);
    assert!(!stale.ok && stale.next.is_none());
    assert!(stale.checks.iter().any(|c| {
        c.id == "lock"
            && c.level == "error"
            && c.hint
                .as_deref()
                .is_some_and(|h| h.contains("game sync --offline"))
    }));
    assert_eq!(fs::read(&file)?, locked);
    assert!(!dir.join("CALLED").exists());
    fs::write(&file, "invalid toml = !")?;
    let broken = read(&dir);
    assert!(
        !broken.ok
            && broken
                .checks
                .iter()
                .any(|c| c.id == "lock" && c.level == "error")
    );
    assert_eq!(fs::read_to_string(&file)?, "invalid toml = !");
    Ok(())
}

#[test]
fn standalone_alias_needs_no_game_manifest_or_build_script() -> Result<()> {
    let root = fixture()?;
    let dir = root.path().join("my game");
    let file = dir.join("Cargo.toml");
    let manifest = fs::read_to_string(&file)?;
    let manifest = manifest
        .replace("rnkit-game = { ", "engine = { package = \"rnkit-game\", ")
        .replace("rnkit-game/", "engine/");
    fs::write(&file, &manifest)?;
    let report = read(&file);
    assert!(report.ok, "{}", serde_json::to_string(&report)?);
    assert_eq!(report.mode, "Cargo");
    assert!(
        report
            .checks
            .iter()
            .any(|c| c.id == "dependency" && c.message.contains("as engine"))
    );
    assert!(
        report
            .checks
            .iter()
            .any(|c| c.id == "lock" && c.level == "warning")
    );
    assert!(!dir.join("CALLED").exists());
    assert!(!dir.join("Cargo.lock").exists());
    assert_eq!(fs::read_to_string(file)?, manifest);
    Ok(())
}

#[test]
fn project_inspects_the_real_hud_and_leaves_packages_alone() -> Result<()> {
    let root = fixture()?;
    let dir = root.path().join("my game");
    scene(&dir)?;
    let before = dir.join("target/rnkit");
    fs::create_dir_all(&before)?;
    fs::write(before.join("old.rnp"), "previous")?;
    let report = read(&dir.join("game.json"));
    assert!(report.ok, "{}", serde_json::to_string(&report)?);
    assert_eq!(report.features, ["packaged", "scene-ui"]);
    let assets = report.assets.unwrap();
    assert_eq!(
        (assets.platform, assets.widgets, assets.records),
        ("portable", 1, 1)
    );
    fs::rename(dir.join("start.scene"), dir.join("other.scene"))?;
    let report = read(&dir);
    assert!(!report.ok && report.next.is_none());
    assert!(
        report
            .checks
            .iter()
            .any(|c| c.id == "assets" && c.message.contains("start.scene") && c.hint.is_some())
    );
    assert_eq!(fs::read_dir(&before)?.count(), 1);
    assert_eq!(fs::read_to_string(before.join("old.rnp"))?, "previous");
    for name in ["CALLED", "Cargo.lock", ".rnkit-cache"] {
        assert!(!dir.join(name).exists())
    }
    Ok(())
}

#[test]
fn missing_android_entry_explains_the_library_type_without_running_tools() -> Result<()> {
    let root = fixture()?;
    let dir = root.path().join("my game");
    scene(&dir)?;
    let mut report = read(&dir);
    let p = Project::read(&dir)?;
    inspect_package(
        &mut report,
        &dir.join("Cargo.toml"),
        &metadata(&dir)?,
        Some(&p),
        Some(Target::Android),
    );
    assert!(!report.ok);
    assert!(
        report
            .checks
            .iter()
            .any(|c| c.id == "entry" && c.hint.as_ref().unwrap().contains("[lib]"))
    );
    assert_eq!(report.assets.unwrap().platform, "android");
    Ok(())
}

#[test]
fn a_library_shared_by_two_builds_is_reported_with_its_fix() -> Result<()> {
    let root = fixture()?;
    let dir = root.path().join("my game");
    scene(&dir)?;
    fs::write(dir.join("src/lib.rs"), "")?;
    let manifest = dir.join("Cargo.toml");
    let source = fs::read_to_string(&manifest)?;
    for (kinds, mixed) in [
        (r#"["rlib"]"#, false),
        (r#"["cdylib"]"#, false),
        (r#"["rlib", "cdylib"]"#, true),
    ] {
        fs::write(
            &manifest,
            format!("{source}[lib]\nname = \"sample\"\ncrate-type = {kinds}\n"),
        )?;
        let mut report = read(&dir);
        let warned = report.checks.iter().any(|c| c.id == "library");
        assert_eq!(warned, mixed, "{kinds}");
        // Every library can be packaged for Android.
        inspect_package(
            &mut report,
            &manifest,
            &metadata(&dir)?,
            Some(&Project::read(&dir)?),
            Some(Target::Android),
        );
        assert!(report.ok, "{}", serde_json::to_string(&report)?);
    }
    Ok(())
}

#[test]
fn bad_manifest_and_game_settings_produce_distinct_actions() -> Result<()> {
    let root = tempfile::tempdir()?;
    fs::write(root.path().join("game.json"), "{")?;
    fs::write(root.path().join("Cargo.toml"), "[")?;
    let report = read(root.path());
    assert!(!report.ok && report.next.is_none());
    assert_eq!(
        report
            .checks
            .iter()
            .filter(|c| c.level == "error" && c.hint.is_some())
            .map(|c| c.id)
            .collect::<Vec<_>>(),
        ["project", "manifest"]
    );
    Ok(())
}

#[test]
fn virtual_workspace_and_non_game_packages_offer_different_recovery() -> Result<()> {
    let root = tempfile::tempdir()?;
    let dir = root.path();
    let file = dir.join("Cargo.toml");
    fs::write(&file, "[workspace]")?;
    let virtual_workspace = read(dir);
    assert!(!virtual_workspace.ok);
    assert!(virtual_workspace.checks.iter().any(|c| c.id == "package"));
    fs::create_dir(dir.join("src"))?;
    fs::write(dir.join("src/lib.rs"), "")?;
    fs::write(
        &file,
        "[workspace]\n[package]\nname='app'\nversion='0.1.0'\nedition='2024'",
    )?;
    let ordinary = read(dir);
    assert!(!ordinary.ok);
    assert!(
        ordinary
            .checks
            .iter()
            .any(|c| c.id == "dependency" && c.hint.as_ref().unwrap().contains("--dry-run"))
    );
    Ok(())
}

#[test]
fn selects_both_physics_worlds_in_old_and_new_starters_and_diagnoses_bad_velocity() -> Result<()> {
    let root = fixture()?;
    let dir = root.path().join("my game");
    scene(&dir)?;
    let path = dir.join("start.scene");
    let mut doc = json!({"version":1,"name":"Workshop","next_id":3,"nodes":{
        "1":{"name":"Disc","components":{"rnkit.body":{"space":"2d"}}},
        "2":{"name":"Wall","components":{"rnkit.body":{"space":"3d","kind":"fixed"}}}
    }});
    fs::write(&path, doc.to_string())?;
    let legacy = read(&dir);
    assert!(legacy.ok, "{}", serde_json::to_string(&legacy)?);
    assert_eq!(
        legacy.features,
        ["packaged", "rnkit-game/physics2d", "rnkit-game/physics3d"]
    );
    let manifest = dir.join("Cargo.toml");
    let cargo = fs::read_to_string(&manifest)?;
    fs::write(
        &manifest,
        format!(
            "{cargo}\nscene-physics2d = [\"rnkit-game/physics2d\"]\nscene-physics3d = [\"rnkit-game/physics3d\"]\n"
        ),
    )?;
    let report = read(&dir);
    assert!(report.ok);
    assert_eq!(
        report.features,
        ["packaged", "scene-physics2d", "scene-physics3d"]
    );
    let assets = report.assets.unwrap();
    assert_eq!((assets.bodies_2d, assets.bodies_3d), (1, 1));
    doc["nodes"]["1"]["components"]["rnkit.velocity"] = json!({"linear":[0,0,1]});
    fs::write(&path, doc.to_string())?;
    let bad = read(&dir);
    assert!(!bad.ok);
    let reason = serde_json::to_string(&bad)?;
    for detail in ["start.scene", "Disc", "Velocity Z"] {
        assert!(reason.contains(detail), "{reason}");
    }
    assert!(!dir.join("CALLED").exists());
    Ok(())
}

#[test]
fn player_diagnosis_targets_the_entry_and_gives_a_fix_without_blocking_builds() -> Result<()> {
    let tmp = fixture()?;
    let dir = tmp.path().join("my game");
    scene(&dir)?;
    let path = dir.join("start.scene");
    let mut doc = json!({"version":1,"name":"Test","next_id":4,"nodes":{
        "1":{"name":"Player","components":{
            "rnkit.body":{"space":"3d","shape":"capsule","kind":"kinematic"},
            "rnkit.character":{"mode":"walker"}
        }},
        "2":{"name":"Trigger","components":{"rnkit.body":{"space":"3d","kind":"fixed","sensor":true}}},
        "3":{"name":"Floor","components":{"rnkit.body":{"space":"2d","kind":"fixed"}}}
    }});
    for (space, mask, expected) in [
        ("2d", 1, Some("fixed floor")),
        ("3d", 2, Some("mask")),
        ("3d", 1, None),
    ] {
        let floor = &mut doc["nodes"]["3"]["components"]["rnkit.body"];
        floor["space"] = json!(space);
        floor["mask"] = json!(mask);
        fs::write(&path, doc.to_string())?;
        let report = read(&dir);
        assert!(report.ok, "{}", serde_json::to_string(&report)?);
        let assets = report.assets.unwrap();
        assert_eq!((assets.characters_2d, assets.characters_3d), (0, 1));
        assert_eq!(assets.local_player_3d, Some(1));
        let warning = report.checks.iter().find(|c| c.id == "ground");
        if let Some(hint) = expected {
            let warning = warning.unwrap();
            assert_eq!(warning.level, "warning");
            assert!(warning.location.contains("main · #1"));
            assert!(warning.hint.as_ref().unwrap().contains(hint));
        } else {
            assert!(warning.is_none());
        }
    }
    Ok(())
}

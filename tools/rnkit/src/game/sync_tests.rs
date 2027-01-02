use super::*;

#[test]
fn offline_check_and_repair_only_touch_the_shared_workspace_lock() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let workspace = tmp.path().join("small workspace");
    let root = workspace.join("내 게임");
    let dependency = tmp.path().join("kit");
    for dir in [&root, &dependency] {
        fs::create_dir_all(dir.join("src"))?;
        fs::write(dir.join("src/lib.rs"), "compile_error!(\"do not build\");")?;
    }
    fs::write(
        workspace.join("Cargo.toml"),
        "[workspace]\nmembers=['내 게임']\nresolver='3'",
    )?;
    let manifest = root.join("Cargo.toml");
    let content = "[package]\nname='demo'\nversion='0.1.0'\nedition='2024'\n[dependencies]\nengine={package='rnkit-game', path='../../kit'}";
    fs::write(&manifest, content)?;
    fs::write(root.join("game.json"), "{}")?;
    fs::write(
        root.join("build.rs"),
        r#"fn main(){std::fs::write("CALLED","").unwrap();panic!()}"#,
    )?;
    let update = |version| {
        fs::write(
            dependency.join("Cargo.toml"),
            format!("[package]\nname='rnkit-game'\nversion='{version}'\nedition='2024'"),
        )
    };
    update("1.0.0")?;
    let run = |project: &Path, check| {
        Sync {
            project: project.to_owned(),
            check,
            offline: true,
        }
        .run()
    };
    let lock = workspace.join("Cargo.lock");
    assert!(
        run(&root, true)
            .unwrap_err()
            .to_string()
            .contains("Missing")
    );
    assert!(!lock.exists());
    run(&manifest, false)?;
    let old = fs::read(&lock)?;
    run(&root.join("game.json"), true)?;
    assert!(
        !failure(&root, "some error")
            .to_string()
            .contains("game sync")
    );
    update("1.0.1")?;
    assert!(
        run(&root, true)
            .unwrap_err()
            .to_string()
            .contains("game sync --offline")
    );
    assert!(
        failure(&root, "game tests failed")
            .to_string()
            .contains("game sync --offline")
    );
    assert_eq!(fs::read(&lock)?, old);
    run(&root, false)?;
    let new = fs::read(&lock)?;
    assert_ne!(old, new);
    assert!(String::from_utf8_lossy(&new).contains("1.0.1"));
    run(&root, true)?;
    run(&root, false)?;
    assert_eq!(fs::read(&lock)?, new);
    assert_eq!(fs::read_to_string(&manifest)?, content);
    assert!(!root.join("Cargo.lock").exists());
    assert!(!root.join("CALLED").exists());
    assert!(run(&root.join("src"), false).is_err());
    assert!(run(&workspace, false).is_err());
    assert!(run(&root.join("src/lib.rs"), false).is_err());
    Ok(())
}

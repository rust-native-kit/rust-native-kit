use std::process::Command;

// Run the actual binary. A test thread has a different stack from the
// Windows executable's main thread, which used to overflow in clap.
#[test]
fn cli_startup_and_game_subcommands_fit_the_platform_main_stack() {
    let dir = tempfile::tempdir().unwrap();
    for args in [
        &["--version"][..],
        &["game", "init", "--help"],
        &["game", "run", "--help"],
        &["game", "studio", "--help"],
        &["game", "server", "--help"],
        &["game", "test", "--help"],
        &["game", "profile", "--help"],
        &["game", "lifetime", "--help"],
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_rnkit"))
            .current_dir(dir.path())
            .args(args)
            .output()
            .unwrap();
        assert!(
            output.status.success() && !output.stdout.is_empty(),
            "{args:?} exited with {}: {}",
            output.status,
            String::from_utf8_lossy(&output.stderr)
        );
    }
}

#[test]
fn short_platform_commands_and_disambiguation() {
    let dir = tempfile::tempdir().unwrap();
    for target in ["ios", "android", "web", "macos", "windows"] {
        for command in ["dev", "run", "build"] {
            let output = Command::new(env!("CARGO_BIN_EXE_rnkit"))
                .args([command, target, "--target", target])
                .current_dir(dir.path())
                .output()
                .unwrap();
            assert_eq!(output.status.code(), Some(2));
            let output = Command::new(env!("CARGO_BIN_EXE_rnkit"))
                .args([command, target])
                .current_dir(dir.path())
                .output()
                .unwrap();
            assert_eq!(
                output.status.code(),
                Some(1),
                "{command} {target} must reach manifest resolution"
            );
        }
    }
}

#[test]
fn global_doctor_respects_explicit_manifests() {
    let dir = tempfile::tempdir().unwrap();
    let run = |extra: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_rnkit"))
            .args(["doctor", "--target", "web", "--json"])
            .args(extra)
            .current_dir(dir.path())
            .output()
            .unwrap()
    };
    let output = run(&[]);
    assert!(output.status.success());
    let data: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(data["scope"], "environment");
    assert!(data["targets"][0]["settingsOK"].is_null());
    assert!(!run(&["--manifest-path", "unknown.toml"]).status.success());
    std::fs::write(
        dir.path().join("Cargo.toml"),
        "[package.metadata.rnkit]\ntargets = []",
    )
    .unwrap();
    assert!(!run(&[]).status.success());
}

#[test]
fn commands_find_the_app_from_its_folders_and_explain_a_missing_one() {
    let dir = tempfile::tempdir().unwrap();
    let run = |folder: &std::path::Path, args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_rnkit"))
            .args(args)
            .current_dir(folder)
            .output()
            .unwrap()
    };
    let output = run(dir.path(), &["clean", "--dry-run"]);
    let error = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(
        !output.status.success() && error.contains("rnkit init"),
        "{error}"
    );
    let created = run(
        dir.path(),
        &["init", "notes", "--targets", "web", "--registry"],
    );
    assert!(created.status.success());
    let app = dir.path().join("notes");
    std::fs::create_dir_all(app.join("target/rnkit/web")).unwrap();
    std::fs::write(app.join("target/rnkit/web/old"), "build").unwrap();
    let inside = app.join("src");
    // Without a terminal nothing may be deleted unless it was asked for.
    assert!(!run(&inside, &["clean"]).status.success());
    assert!(app.join("target").is_dir());
    assert!(run(&inside, &["clean", "--yes"]).status.success());
    assert!(!app.join("target").exists());
    assert!(inside.join("app.rs").is_file());
}

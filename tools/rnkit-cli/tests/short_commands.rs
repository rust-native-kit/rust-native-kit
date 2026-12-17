use std::process::Command;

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

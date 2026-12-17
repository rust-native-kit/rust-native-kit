use std::{
    path::Path,
    process::{Command, Output},
};

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_rnkit"))
        .current_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/counter"))
        .args(args)
        .output()
        .unwrap()
}

#[test]
fn counter_settings_are_machine_readable() {
    let result = run(&["config"]);
    assert!(result.status.success());
    let config: serde_json::Value = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(config["app"]["display_name"], "RNKit Counter");
    assert_eq!(config["targets"].as_array().unwrap().len(), 5);
    assert_eq!(config["ios"]["supports_tablet"], true);
    assert_eq!(config["ios"]["high_refresh_rate"], true);
}

#[test]
fn doctor_checks_selected_hosts_and_reports_usage_errors() {
    for (target, name) in [
        ("ios", "iOS"),
        ("android", "Android"),
        ("macos", "macOS"),
        ("windows", "Windows"),
        ("web", "Web"),
    ] {
        let result = run(&["doctor", "--target", target]);
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
        let output = String::from_utf8_lossy(&result.stdout);
        assert!(output.lines().any(|line| line == name), "{output}");
    }
    assert!(!run(&["doctor", "--target", "typo"]).status.success());
    assert!(!run(&["config", "--out-dir", "unused"]).status.success());
}

#[test]
fn android_test_key_applies_only_to_named_android_release_checks() {
    let fail = run(&["test", "--release", "--android-test-key"]);
    assert!(!fail.status.success());
    assert!(String::from_utf8_lossy(&fail.stderr).contains("SCENARIO"));
    let fail = run(&[
        "test",
        "sample",
        "--target",
        "android",
        "--android-test-key",
    ]);
    assert!(!fail.status.success());
    assert!(String::from_utf8_lossy(&fail.stderr).contains("--release"));
    let fail = run(&[
        "test",
        "sample",
        "--target",
        "web",
        "--release",
        "--android-test-key",
        "--json",
    ]);
    assert!(!fail.status.success());
    assert!(String::from_utf8_lossy(&fail.stderr).contains("--android-test-key requires"));
    let report: serde_json::Value = serde_json::from_slice(&fail.stdout).unwrap();
    assert_eq!(report["stage"], "options");
    assert_eq!(report["ui"]["completed"], 0);
    assert!(report["ui"].get("androidTestKey").is_none());
    for command in ["build", "run", "dev"] {
        let fail = run(&[command, "--target", "android", "--android-test-key"]);
        assert!(!fail.status.success());
        assert!(String::from_utf8_lossy(&fail.stderr).contains("--android-test-key"));
    }
}

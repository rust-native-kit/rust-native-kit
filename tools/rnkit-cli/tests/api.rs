use serde_json::Value;
use std::{
    fs,
    path::Path,
    process::{Command, Output},
};

fn run(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_rnkit"))
        .current_dir(dir)
        .args(args)
        .output()
        .unwrap()
}

#[test]
fn api_reports_version_skew_only_for_application_locks() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let manifest = root.join("Cargo.toml");
    let lock = root.join("Cargo.lock");
    let api = || {
        let r = run(root, &["api", "text", "--json", "--limit", "1"]);
        assert!(r.status.success() && r.stderr.is_empty());
        let v: Value = serde_json::from_slice(&r.stdout).unwrap();
        assert_eq!(v["results"][0]["name"], "text");
        assert!(!v.to_string().contains("do-not-print"));
        v
    };
    assert!(api().get("lock").is_none());
    fs::write(&manifest, "[workspace]\n").unwrap();
    assert!(api().get("lock").is_none());
    fs::write(
        &manifest,
        "[package]\nname='reader'\n[package.metadata.rnkit]\ntargets=['web']\n",
    )
    .unwrap();
    assert_eq!(api()["lock"]["status"], "unknown");
    let package = |v: &str| {
        format!("[[package]]\nname='rust-native-kit'\nversion='{v}'\nsource='do-not-print'\n")
    };
    let current = package(env!("CARGO_PKG_VERSION"));
    fs::write(&lock, &current).unwrap();
    assert_eq!(api()["lock"]["status"], "matching");
    assert!(run(root, &["api", "button"]).stderr.is_empty());
    let other = package("99.0.0");
    fs::write(&lock, &other).unwrap();
    assert_eq!(api()["lock"]["status"], "mismatch");
    for args in [&["api", "button"][..], &["context"][..]] {
        let out = run(root, args);
        let warning = String::from_utf8(out.stderr).unwrap();
        assert!(out.status.success() && warning.contains("99.0.0"));
        assert!(warning.contains(env!("CARGO_PKG_VERSION")));
        assert!(!warning.contains("do-not-print"));
    }
    fs::write(&lock, format!("{other}{current}")).unwrap();
    assert_eq!(api()["lock"]["status"], "multiple");
    fs::write(&lock, "not-a-lock = do-not-print").unwrap();
    assert_eq!(api()["lock"]["status"], "unreadable");
}

#[test]
fn machine_readable_lookup_errors_never_claim_a_project_file_is_invalid() {
    let dir = tempfile::tempdir().unwrap();
    let r = run(dir.path(), &["api", "..", "--json"]);
    assert!(!r.status.success() && r.stderr.is_empty());
    let v: Value = serde_json::from_slice(&r.stdout).unwrap();
    assert_eq!(v["diagnostics"][0]["code"], "API_UNAVAILABLE");
    assert!(v["diagnostics"][0].get("file").is_none());
}

#[test]
fn native_summary_is_separate_from_query_pagination() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let path = root.join("platforms/windows/rnkit-windows-sdk");
    fs::create_dir_all(&path).unwrap();
    fs::write(
        path.join("api.tsv"),
        concat!(
            "type\tkind\tkey\trust\tfeatures\tdeprecated\n",
            "Test.New\ttype\tcontract\t- version marker\tTest\t\n",
            "Test.App\tconstructor\tnew\tcrate::Test::App::new\tTest\t\n"
        ),
    )
    .unwrap();
    let args = ["api", "--summary", "--target", "windows", "--kit-path", "."];
    let output = run(root, &args);
    assert!(output.status.success(), "{output:?}");
    assert!(String::from_utf8(output.stdout).unwrap().contains("0/1"));
    let mut args = args.to_vec();
    args.push("--json");
    let output = run(root, &args);
    assert!(output.status.success());
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["layers"][0]["rows"]["unbound"], 1);
    assert_eq!(report["layers"][0]["calls"]["unbound"], 0);
    for flags in [
        &["button"][..],
        &["--limit", "1"],
        &["--offset", "0"],
        &["--common"],
        &["--simulator"],
    ] {
        let mut command = args.clone();
        command.extend_from_slice(flags);
        assert!(!run(root, &command).status.success());
    }
    assert!(!run(root, &["api"]).status.success());
}

use serde_json::{Value, json};
use std::{fs, path::Path, process::Command};

fn report(target: &str, driver: &str, actual: f64) -> Value {
    json!({
        "schema":1, "ok":true, "host":"built", "target":target, "release":true, "code":null, "stage":"complete",
        "ui":{"driver":driver, "status":"passed", "name":"pages::detail", "steps":3, "completed":3,
            "device":{"id":"private-device"},
            "measurements":[
                {"number":1,"kind":"height","actual":40,"expected":40,"tolerance":1},
                {"number":3,"kind":"below","actual":actual,"expected":8,"tolerance":2}
            ]}
    })
}

fn run(root: &Path, reports: &[&str], args: &[&str], success: bool) -> Value {
    let result = Command::new(env!("CARGO_BIN_EXE_rnkit"))
        .current_dir(root)
        .arg("compare-layout")
        .args(reports)
        .args(args)
        .arg("--json")
        .output()
        .unwrap();
    let body = String::from_utf8(result.stdout).unwrap();
    assert_eq!(result.status.success(), success, "{body}");
    assert!(!body.contains("private-"));
    assert!(
        result.stderr.is_empty(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let summary: Value = serde_json::from_str(&body).unwrap();
    assert_eq!(summary["schema"], 1);
    assert_eq!(summary["ok"], success);
    summary
}

#[test]
fn compare_across_hosts_even_when_each_passes_locally() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    let names = ["phone", "tablet", "desktop", "browser", "other desktop"];
    for (name, (target, driver, value)) in names.iter().zip([
        ("ios", "xcuitest", 7.25),
        ("android", "uiautomation", 8.5),
        ("macos", "appkit-ax", 6.),
        ("web", "webkit", 8.),
        ("windows", "uia", 10.),
    ]) {
        fs::write(dir.join(name), report(target, driver, value).to_string()).unwrap();
    }
    let pair = &names[..2];
    let spread = run(dir, pair, &["--max-spread", "1.25"], true);
    assert_eq!(spread["measurements"][1]["actual"], json!([7.25, 8.5]));
    assert_eq!(spread["maxSpread"], 1.25);
    let fail = run(dir, pair, &["--max-spread", "1.24"], false);
    assert_eq!(fail["code"], "LAYOUT_SPREAD");
    assert_eq!(fail["measurements"][0]["ok"], true);
    assert_eq!(fail["measurements"][1]["ok"], false);
    let incomplete = run(dir, pair, &["--require-all"], false);
    assert_eq!(incomplete["code"], "LAYOUT_REPORT");
    let complete = run(dir, &names, &["--require-all"], true);
    assert_eq!(complete["maxSpread"], 4.);
    assert_eq!(complete["limit"], Value::Null);
}

#[test]
fn reject_incompatible_or_incomplete_reports_without_echoing_input() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    let names = ["first", "private-path"];
    let first = report("web", "chromium", 8.);
    fs::write(dir.join(names[0]), first.to_string()).unwrap();
    for (field, value) in [
        ("/schema", json!(2)),
        ("/release", json!(false)),
        ("/target", json!("private-target")),
        ("/ok", json!(false)),
        ("/ui/status", json!("failed")),
        ("/ui/driver", json!("private-driver")),
        ("/ui/name", json!("different_screen")),
        ("/ui/completed", json!(2)),
        ("/ui/measurements", json!([])),
        ("/ui/measurements/1/number", json!(1)),
        ("/ui/measurements/1/number", json!(2)),
        ("/ui/measurements/1/expected", json!(9)),
        ("/ui/measurements/1/actual", json!(11)),
        ("/ui/measurements/1/kind", json!("width")),
    ] {
        let mut second = first.clone();
        *second.pointer_mut(field).unwrap() = value;
        fs::write(dir.join(names[1]), second.to_string()).unwrap();
        assert_eq!(
            run(dir, &names, &[], false)["code"],
            "LAYOUT_REPORT",
            "{field}"
        );
    }
    fs::write(dir.join(names[1]), "private-token").unwrap();
    assert_eq!(run(dir, &names, &[], false)["code"], "LAYOUT_REPORT");
    fs::remove_file(dir.join(names[1])).unwrap();
    assert_eq!(run(dir, &names, &[], false)["code"], "LAYOUT_REPORT");
}

//! Exercise the actual scenario shipped by `rnkit init`. Recording checks
//! the steps and catches ignored selectors without requiring a running GUI.
#[path = "../templates/app/tests/ui.rs"]
mod starter;

#[test]
fn new_app_checks_both_navigation_destinations() {
    use rnkit_test::ui::{Action, Scenario};
    use std::{env, fs, process::Command};

    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("plan.json");
    let result = Command::new(env::current_exe().unwrap())
        .args(["--ignored", "--exact", "starter::open_details"])
        .env("RNKIT_UI_SCENARIO", &path)
        .env("RNKIT_UI_TARGET", "macos")
        .output()
        .unwrap();
    assert!(result.status.success(), "{result:?}");
    let plan: Scenario = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
    let steps: Vec<_> = plan
        .steps
        .iter()
        .map(|s| (s.action, s.value.as_str()))
        .collect();
    assert_eq!(
        steps,
        [
            (Action::Enabled, "Open details"),
            (Action::Press, "Open details"),
            (Action::Enabled, "Go back"),
            (Action::Press, "Go back"),
            (Action::Enabled, "Open details"),
        ]
    );
}

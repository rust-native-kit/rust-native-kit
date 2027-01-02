//! Exercise the installed command path, including the generated game's
//! build script, feature selection, scene loader and input replay.
use std::{fs, path::Path, process::Command};

#[test]
#[ignore = "compiles standalone 2D and 3D packages with the local SDK"]
fn saved_scene_and_input_are_reloaded_by_the_walk_check() {
    let kit = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap();
    let tmp = tempfile::tempdir().unwrap();
    let parent = tmp.path().join("game projects");
    fs::create_dir(&parent).unwrap();
    let cli = |args: &[&str], expect_success| {
        let output = Command::new(env!("CARGO_BIN_EXE_rnkit"))
            .current_dir(&parent)
            .arg("game")
            .args(args)
            .arg("--kit-path")
            .arg(&kit)
            .output()
            .unwrap();
        let log = format!(
            "{}\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(output.status.success(), expect_success, "{args:?}\n{log}");
        log
    };
    cli(
        &[
            "init", "on-tiles", "--player", "--tiles", "--touch", "--hz", "120",
        ],
        true,
    );
    let walk = |project: &str, pass| {
        let log = cli(
            &[
                "test",
                "--project",
                project,
                "--headless",
                "--check",
                "walk",
            ],
            pass,
        );
        if !pass {
            assert!(
                log.contains("rnkit game test --headless --check walk")
                    && !log.contains("panicked at"),
                "{log}"
            );
        }
        log
    };
    let first = walk("on-tiles", true);
    let measurement = first
        .lines()
        .find(|l| l.starts_with("Walk "))
        .unwrap_or_else(|| panic!("Missing walk report in {first}"));
    assert!(measurement.contains("240 ticks at 120 Hz") && measurement.ends_with("grounded true"));
    let replay = |project: &str, input: &str, expected: &str, pass| {
        cli(
            &[
                "test",
                "--project",
                project,
                "--input-script",
                input,
                "--expect",
                expected,
            ],
            pass,
        )
    };
    let automatic = replay(
        "on-tiles/game.json",
        "checks/walk.input.json",
        "Player grounded=1",
        true,
    );
    assert!(
        automatic.contains("Replayed 240 ticks at 120 Hz")
            && automatic.contains("Player jump tick = ")
            && automatic.contains("Painted tiles = "),
        "{automatic}"
    );

    // The same recorded format used by Studio. A 2-tick movement,
    // a single jump, release, and a long enough pause to land.
    let take = "checks/my jump.input.json";
    let mut script_v2 = serde_json::json!({
        "version":2, "hz":120,
        "viewport":{"size":[875,495],"insets":[16,4,20,5]},
        "steps":[{"ticks":35},{"ticks":2,"direction":[1,0],"action":true},{"ticks":120}],
        "recording":[{},{"down":1,"presses":1},{"releases":1}]
    });
    fs::write(
        parent.join("on-tiles").join(take),
        serde_json::to_vec(&script_v2).unwrap(),
    )
    .unwrap();
    let recorded = replay("on-tiles", take, "Player jump tick=36", true);
    assert!(
        recorded.contains("Replayed 157 ticks at 120 Hz · movement 2 · actions 1")
            && recorded.contains("Player grounded = 1"),
        "{recorded}"
    );
    let failed = replay("on-tiles", take, "Player grounded=0", false);
    assert!(
        failed.contains("Player grounded expected 0, got 1 at tick 157")
            && !failed.contains("Compiling on-tiles"),
        "{failed}"
    );
    let unknown = replay("on-tiles", take, "Plajer=1", false);
    assert!(
        unknown.contains("Missing counter Plajer") && unknown.contains("GameScene::counters"),
        "{unknown}"
    );
    let scene = parent.join("on-tiles/scenes/main.scene");
    let saved = fs::read(&scene).unwrap();
    let mut document: serde_json::Value = serde_json::from_slice(&saved).unwrap();
    let layer = document["nodes"]
        .as_object_mut()
        .unwrap()
        .values_mut()
        .find_map(|node| node["components"].get_mut("rnkit.tilemap"))
        .unwrap();
    layer["chunks"] = serde_json::json!([]);
    fs::write(&scene, serde_json::to_vec(&document).unwrap()).unwrap();
    let missing = walk("on-tiles", false);
    assert!(
        missing.contains("never touched ground") && missing.contains("scenes/main.scene"),
        "{missing}"
    );
    let empty = replay("on-tiles", take, "Player grounded=1", false);
    assert!(
        empty.contains("Player grounded expected 1, got 0")
            && !empty.contains("Compiling on-tiles"),
        "{empty}"
    );
    fs::write(scene, saved).unwrap();

    let input = parent.join("on-tiles/checks/walk.input.json");
    let saved = fs::read(&input).unwrap();
    let mut script: serde_json::Value = serde_json::from_slice(&saved).unwrap();
    script["hz"] = serde_json::json!(60);
    fs::write(&input, serde_json::to_vec(&script).unwrap()).unwrap();
    let mismatch = walk("on-tiles", false);
    assert!(
        mismatch.contains("checks/walk.input.json") && mismatch.contains("simulation_hz"),
        "{mismatch}"
    );
    let rejected = replay(
        "on-tiles",
        "checks/walk.input.json",
        "Player grounded=1",
        false,
    );
    assert!(
        rejected.contains("simulation_hz")
            && !rejected.contains("Compiling")
            && !rejected.contains("Running "),
        "{rejected}"
    );
    fs::write(input, saved).unwrap();
    let restored = walk("on-tiles", true);
    assert!(restored.lines().any(|l| l == measurement), "{restored}");
    for log in [&missing, &mismatch, &restored] {
        assert!(!log.contains("Compiling on-tiles"), "{log}");
    }
    cli(
        &[
            "init",
            "spatial",
            "--dimension",
            "3d",
            "--player",
            "--hz",
            "60",
        ],
        true,
    );
    let deep = walk("spatial", true);
    assert!(
        deep.contains("120 ticks at 60 Hz") && deep.contains("grounded true"),
        "{deep}"
    );
    script_v2["hz"] = serde_json::json!(60);
    fs::write(
        parent.join("spatial").join(take),
        serde_json::to_vec(&script_v2).unwrap(),
    )
    .unwrap();
    let three = replay("spatial/Cargo.toml", take, "Player jump tick=36", true);
    assert!(
        three.contains("Replayed 157 ticks at 60 Hz") && three.contains("Player grounded = 1"),
        "{three}"
    );
    script_v2["recording"] = serde_json::json!([]);
    fs::write(
        parent.join("spatial").join(take),
        serde_json::to_vec(&script_v2).unwrap(),
    )
    .unwrap();
    let malformed = replay("spatial", take, "Player jump tick=36", false);
    assert!(
        malformed.contains("one recording entry per step")
            && malformed.contains("my jump.input.json")
            && !malformed.contains("panicked at"),
        "{malformed}"
    );

    // A native AppKit check recorded this at 60 Hz in Studio. Transfer the
    // bytes as-is, including the button release, to both kinds of game.
    let live = include_bytes!("fixtures/studio-take.input.json");
    cli(
        &[
            "init", "flat", "--tiles", "--player", "--touch", "--hz", "60",
        ],
        true,
    );
    for (project, land) in [("spatial", 52), ("flat", 49)] {
        let root = parent.join(project);
        fs::write(root.join(take), live).unwrap();
        let test = root.join("tests/replay.rs");
        let original = fs::read(&test).unwrap();
        if project == "spatial" {
            fs::rename(&test, root.join("original-test.rs")).unwrap();
            let help = replay(project, take, "Player grounded=1", false);
            assert!(
                help.contains("--install-replay") && !test.exists(),
                "{help}"
            );
        }
        let result = cli(
            &[
                "test",
                "--project",
                project,
                "--input-script",
                take,
                "--install-replay",
                "--expect",
                "Player jump tick=13",
                "--expect",
                &format!("Player landing tick={land}"),
                "--expect",
                "Player grounded=1",
            ],
            true,
        );
        assert!(
            result.contains("Replayed 83 ticks at 60 Hz · movement 21 · actions 1")
                && result.contains("Dropped contacts = 0"),
            "{result}"
        );
        assert_eq!(fs::read(&test).unwrap(), original);
    }
}

#[test]
#[ignore = "compiles generated headless servers and opens two local UDP clients per test"]
fn project_server_recovers_from_network_faults_without_overwriting_reports() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap();
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path().join("network projects");
    fs::create_dir(&dir).unwrap();
    for (dim, hz) in [("2d", 60u64), ("3d", 120u64)] {
        let cli = |cwd: &Path, args: &[&str], ok: bool| {
            let output = Command::new(env!("CARGO_BIN_EXE_rnkit"))
                .current_dir(cwd)
                .arg("game")
                .args(args)
                .arg("--kit-path")
                .arg(&root)
                .output()
                .unwrap();
            let text = format!(
                "{}\n{}",
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            );
            assert_eq!(output.status.success(), ok, "{args:?}\\n{text}");
            text
        };
        let name = format!("fault-{dim}");
        cli(
            &dir,
            &[
                "init",
                &name,
                "--dimension",
                dim,
                "--hz",
                &hz.to_string(),
                "--multiplayer",
            ],
            true,
        );
        let cwd = dir.join(&name);
        for key in ["clean", "delay", "unstable", "outage"] {
            let file = format!("session {key}.json");
            let mut args = vec!["server", "--check", "--report", &file];
            if key != "clean" {
                args.extend(["--network", key]);
            }
            let out = cli(&cwd, &args, true);
            let content = fs::read(cwd.join(&file)).unwrap();
            let json: serde_json::Value = serde_json::from_slice(&content).unwrap();
            let server = &json["server"];
            assert_eq!(server["simulation_hz"], hz);
            assert_eq!(server["inputs"]["pending"], 0);
            assert_eq!(server["joined"], 3);
            assert_eq!(server["left"], 3);
            assert_eq!(json["traffic"]["dropped"], 0);
            for k in ["before_reconnect", "after_reconnect"] {
                let [a, b] = [&json[k][0], &json[k][1]];
                assert_eq!(a["tick"], b["tick"]);
                assert_eq!(a["state"], b["state"]);
                assert_ne!(a["stream"], b["stream"]);
                let players = a["state"]["actors"].as_array().unwrap();
                assert_eq!(players.len(), 2);
                assert!(players[0]["position"][0].as_f64().unwrap() > 0.);
                assert!(players[1]["position"][0].as_f64().unwrap() < 0.);
            }
            assert_ne!(
                json["before_reconnect"][1]["stream"],
                json["after_reconnect"][1]["stream"]
            );
            if key == "clean" {
                assert!(json.get("network").is_none());
                assert_eq!(server["inputs"]["consumed"], hz * 4);
            } else {
                assert!(out.contains("Peak unconfirmed"), "{out}");
                assert_eq!(json["network"]["profile"], key);
                let phases = json["phases"].as_array().unwrap();
                assert_eq!(phases.len(), 2);
                for p in phases {
                    assert_eq!(p["impaired_ticks"], hz);
                    assert!(
                        p["recovery_ticks"]
                            .as_u64()
                            .is_some_and(|t| t > 0 && t <= hz)
                    );
                    assert!(p["peak_unconfirmed"].as_u64().unwrap() > 0);
                }
                for path in ["inputs", "snapshots"] {
                    let link = &json["network"][path];
                    assert_eq!(link["overflow"], 0);
                    assert_eq!(link["pending"], 0);
                    assert_eq!(link["lost"].as_u64().unwrap() > 0, key != "delay");
                    assert_eq!(link["duplicates"].as_u64().unwrap() > 0, key == "unstable");
                }
                if key == "outage" {
                    assert_eq!(json["network"]["inputs"]["lost"], hz);
                    assert_eq!(json["network"]["snapshots"]["lost"], 20);
                    assert!(cli(&cwd, &args, false).contains("already exists"));
                    assert_eq!(fs::read(cwd.join(&file)).unwrap(), content);
                }
            }
        }
    }
}

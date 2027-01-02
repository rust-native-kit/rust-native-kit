//! Keep the server, dimension-specific games and tools independently selectable.
//! Check resolved normal dependencies. Counting optional entries in Cargo.lock
//! would include features never compiled into the selected application.
use std::{collections::BTreeSet, path::Path, process::Command};

fn packages(root: &str, features: &str) -> BTreeSet<String> {
    let mut cmd = Command::new(env!("CARGO"));
    cmd.current_dir(env!("CARGO_MANIFEST_DIR")).args([
        "tree",
        "--locked",
        "--offline",
        "-p",
        root,
        "--no-default-features",
        "--edges",
        "normal",
        "--prefix",
        "none",
    ]);
    if !features.is_empty() {
        cmd.args(["--features", features]);
    }
    let output = cmd.output().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let mut checked_sources = BTreeSet::new();
    String::from_utf8(output.stdout)
        .unwrap()
        .lines()
        .filter_map(|line| {
            let name = line.split_whitespace().next()?;
            if matches!(name, "bevy_shader" | "bevy_sprite_render" | "wgpu-hal") {
                // Cargo prints ordinary paths. Windows canonicalize may prefix
                // extended paths, so resolve both sides before comparing.
                let entry = line.strip_suffix(" (*)").unwrap_or(line);
                if checked_sources.insert(entry.to_owned()) {
                    let actual = entry
                        .split_once(" (")
                        .and_then(|(_, location)| location.strip_suffix(')'))
                        .and_then(|location| Path::new(location).canonicalize().ok());
                    let expected = Path::new(env!("CARGO_MANIFEST_DIR"))
                        .join("../../vendor/game")
                        .join(name)
                        .canonicalize()
                        .unwrap();
                    assert_eq!(
                        actual.as_ref(),
                        Some(&expected),
                        "missing resource lifetime patch: {line}"
                    );
                }
            }
            Some(name.to_owned())
        })
        .collect()
}

#[test]
fn game_features_do_not_pull_in_other_renderers_or_authoring_tools() {
    for (features, flat, deep) in [
        ("", false, false),
        ("2d,window", true, false),
        ("2d,native", true, false),
        ("3d,window", false, true),
        ("2d,3d,window", true, true),
    ] {
        let deps = packages("rnkit-game", features);
        if features == "2d,native" {
            assert!(deps.contains("rust-native-kit"));
            for name in [
                "bevy_gizmos",
                "bevy_gizmos_render",
                "bevy_post_process",
                "bevy_anti_alias",
            ] {
                assert!(!deps.contains(name), "2D views should not enable {name}");
            }
        }
        for pkg in [
            "rnkit",
            "rnkit-game-build",
            "rnkit-studio",
            "rnkit-shader-compiler",
            "rnkit-asset-compiler",
            "rnkit-game-profiler",
        ] {
            assert!(!deps.contains(pkg), "game runtime pulled in {pkg}");
        }
        for (name, present) in [
            ("bevy_ecs", true),
            ("bevy_winit", flat || deep),
            ("wgpu", flat || deep),
            ("wgpu-hal", flat || deep),
            ("bevy_shader", flat || deep),
            ("bevy_render", flat || deep),
            ("bevy_sprite_render", flat),
            ("bevy_gltf", deep),
            ("bevy_pbr", deep),
            ("bevy_ui", false),
            ("taffy", false),
            ("bevy_remote", false),
            ("bevy_dev_tools", false),
            ("bevy_seedling", false),
            ("rnkit-game-net", false),
            ("lightyear_transport", false),
            ("lightyear_messages", false),
            ("bevy_rapier2d", false),
            ("bevy_rapier3d", false),
        ] {
            assert_eq!(deps.contains(name), present, "{name} with [{features}]");
        }
    }
}

#[test]
fn audio_uses_one_backend_and_is_an_opt_in_dependency() {
    let assets = packages("rnkit-game-assets", "");
    assert!(!assets.contains("rnkit-game-audio"));
    assert!(!assets.contains("symphonia"));
    let decoded = packages("rnkit-game-assets", "audio");
    assert!(decoded.contains("symphonia"));
    for name in ["bevy", "bevy_seedling", "firewheel", "cpal", "wgpu"] {
        assert!(
            !decoded.contains(name),
            "package audio import unexpectedly links {name}"
        );
    }
    for tool in ["rnkit-asset-compiler", "rnkit-studio"] {
        let deps = packages(tool, "");
        assert!(
            deps.contains("symphonia"),
            "{tool} cannot inspect scene audio"
        );
        for name in [
            "bevy_render",
            "wgpu",
            "bevy_seedling",
            "cpal",
            "firewheel",
            "bevy_audio",
        ] {
            assert!(!deps.contains(name), "{tool} validation path links {name}");
        }
    }
    let offline = packages("rnkit-game-audio", "");
    for name in ["bevy", "bevy_seedling", "firewheel", "cpal", "wgpu"] {
        assert!(
            !offline.contains(name),
            "offline mixer unexpectedly links {name}"
        );
    }
    assert!(offline.contains("symphonia"));
    for host in [
        "audio",
        "2d,native,audio",
        "3d,window,audio",
        "default,audio,physics2d,physics3d,net-lightyear,shader",
    ] {
        let deps = packages("rnkit-game", host);
        if host == "audio" {
            for name in ["wgpu", "bevy_render", "bevy_winit", "rnkit-game-host"] {
                assert!(
                    !deps.contains(name),
                    "audio-only configuration links {name}"
                );
            }
        }
        for name in [
            "rnkit-game-audio",
            "symphonia",
            "bevy_seedling",
            "firewheel",
            "cpal",
        ] {
            assert!(deps.contains(name), "{host} did not resolve {name}");
        }
        // Seedling's Symphonium loader keeps per-App configuration forever.
        // RNKit already decodes the same containers directly via Symphonia.
        for name in [
            "bevy_audio",
            "rodio",
            "kira",
            "symphonium",
            "firewheel-symphonium",
            "rnkit-studio",
        ] {
            assert!(
                !deps.contains(name),
                "{host} pulled in an extra audio backend or loader {name}"
            );
        }
    }
}

#[test]
fn application_and_rules_do_not_depend_on_the_game_renderer() {
    for root in [
        "rust-native-kit",
        "rnkit-game-core",
        "rnkit-game-input",
        "rnkit-game-scene",
    ] {
        let deps = packages(root, "");
        for name in [
            "rnkit-game",
            "bevy_render",
            "wgpu",
            "rnkit-game-host",
            "rnkit-render2d",
            "rnkit-render3d",
        ] {
            assert!(!deps.contains(name), "{root} unexpectedly uses {name}");
        }
    }
}

#[test]
fn physics_dimensions_remain_independent_from_window_and_rendering() {
    for (features, two, three) in [
        ("physics2d", true, false),
        ("physics3d", false, true),
        ("physics2d,physics3d", true, true),
    ] {
        let deps = packages("rnkit-game", features);
        assert_eq!(deps.contains("bevy_rapier2d"), two);
        assert_eq!(deps.contains("bevy_rapier3d"), three);
        for pkg in ["rnkit-game-host", "wgpu", "bevy_render", "bevy_winit"] {
            assert!(!deps.contains(pkg), "{pkg} was enabled by {features}");
        }
    }
}

#[test]
fn server_simulation_needs_neither_a_renderer_nor_a_specific_transport() {
    for (features, adapter) in [("net", false), ("net-lightyear", true)] {
        let deps = packages("rnkit-game", features);
        assert!(deps.contains("rnkit-game-net"));
        for package in [
            "lightyear_messages",
            "lightyear_transport",
            "lightyear_connection",
        ] {
            assert_eq!(deps.contains(package), adapter);
        }
        for package in [
            "wgpu",
            "bevy_render",
            "bevy_winit",
            "rust-native-kit",
            "lightyear_netcode",
            "lightyear_udp",
            "rnkit-game-host",
        ] {
            assert!(
                !deps.contains(package),
                "{package} was pulled into {features}"
            );
        }
    }
}

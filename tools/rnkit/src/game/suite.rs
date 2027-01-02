//! The SDK and its tools can be tested even in a checkout without example games.
use super::{Command, Context, Path, Result, ensure, resolve_lock};
const HEADLESS: &[&str] = &[
    "rnkit-game",
    "rnkit-game-core",
    // Worker reuse and shutdown are platform-neutral without the view
    // feature. Keep these lifecycle tests in the regular SDK command.
    "rnkit-game-android",
    "rnkit-game-input",
    "rnkit-game-ui",
    "rnkit-game-scene",
    "rnkit-game-save",
    "rnkit-game-inspect",
    "rnkit-game-assets",
    "rnkit-game-net",
    "rnkit-game-audio",
    "rnkit-game-animation",
    "rnkit-game-navigation",
    "rnkit-game-ai",
    "rnkit-gpu",
    "rnkit-render",
    "rnkit-shader",
    "rnkit-particles",
    "rnkit-physics2d",
    "rnkit-physics3d",
    "rnkit-studio",
    "rnkit-asset-compiler",
    "rnkit-shader-compiler",
    "rnkit-game-build",
    "rnkit-game-profiler",
];
const RENDERED: &[&str] = &[
    "rnkit-game-host",
    "rnkit-render2d",
    "rnkit-render3d",
    "rnkit-game-apple",
    "rnkit-game-windows",
];

fn engine(root: &Path, full: bool) -> Command {
    let mut c = Command::new("cargo");
    c.current_dir(root).args(["test", "--locked"]);
    for &p in HEADLESS {
        c.args(["-p", p]);
    }
    if full {
        c.arg("--all-features");
        for &p in RENDERED {
            c.args(["-p", p]);
        }
    } else {
        c.args([
            "--no-default-features",
            "--features",
            "rnkit-game/shader,rnkit-game/physics2d,rnkit-game/physics3d,rnkit-game/net",
        ]);
    }
    c
}
pub(super) fn sdk(root: &Path, full: bool, vendor: bool) -> Result<()> {
    if vendor {
        let backends = if cfg!(windows) {
            "wgpu-hal/vulkan,wgpu-hal/gles,wgpu-hal/dx12"
        } else if cfg!(target_os = "macos") {
            "wgpu-hal/vulkan,wgpu-hal/gles,wgpu-hal/metal"
        } else {
            "wgpu-hal/vulkan,wgpu-hal/gles"
        };
        let status = Command::new("cargo")
            .current_dir(root)
            .args([
                "test",
                "--locked",
                "--manifest-path",
                "vendor/game/Cargo.toml",
                "--workspace",
                "--lib",
                "--features",
                backends,
            ])
            .status()
            .context("test patched game dependencies")?;
        ensure!(status.success(), "patched dependency tests failed");
        if !full {
            return Ok(());
        }
    }
    ensure!(
        engine(root, full).status()?.success(),
        "game engine or tool tests failed"
    );
    let gallery = root.join("examples/sunward");
    if gallery.join("rules/Cargo.toml").is_file() {
        project(&gallery, full, None, None, false, None)?;
    }
    Ok(())
}
fn named_test(root: &Path, name: &str) -> Result<()> {
    ensure!(
        !name.is_empty()
            && !name.starts_with('-')
            && name
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-'),
        "Pass a test name without the path or .rs extension, for example --check walk."
    );
    let file = root.join("tests").join(format!("{name}.rs"));
    ensure!(
        file.is_file(),
        "No test at {}. Choose an existing tests/NAME.rs with --check NAME. New --player projects include tests/walk.rs.",
        file.display()
    );
    Ok(())
}

pub(super) fn project(
    root: &Path,
    full: bool,
    kit: Option<std::path::PathBuf>,
    check: Option<&str>,
    headless: bool,
    replay: Option<super::replay::Options<'_>>,
) -> Result<()> {
    let root = if root.is_file()
        && root
            .file_name()
            .is_some_and(|f| f == "Cargo.toml" || f == "game.json")
    {
        root.canonicalize()?
            .parent()
            .context("no project folder")?
            .to_owned()
    } else {
        root.canonicalize().context("open game project")?
    };
    ensure!(
        root.join("Cargo.toml").is_file(),
        "missing Cargo.toml in {}",
        root.display()
    );
    if let Some(name) = check {
        named_test(&root, name)?;
    }
    let simulation = if headless || replay.is_some() {
        Some(super::develop::simulation_defaults(&root)?)
    } else {
        None
    };
    let recording = replay.map(|input| input.prepare(&root)).transpose()?;
    resolve_lock(&root)?;
    let mut test = Command::new("cargo");
    test.current_dir(&root).args(["test", "--locked"]);
    let gallery = std::fs::read_to_string(root.join("rules/Cargo.toml"))
        .ok()
        .and_then(|v| v.parse::<toml_edit::DocumentMut>().ok())
        .is_some_and(|v| {
            v.get("package")
                .and_then(|p| p.get("name"))
                .and_then(toml_edit::Item::as_str)
                == Some("sunward-rules")
        });
    if let Some(defaults) = simulation {
        super::develop::headless(kit, &root, &mut test, defaults)?;
        if let Some(recording) = &recording {
            recording.configure(&mut test);
        } else if let Some(name) = check {
            test.args(["--test", name, "--", "--include-ignored", "--nocapture"]);
        }
    } else if let Some(name) = check {
        // Project checks compile the same scene capabilities as local Play.
        // A plain Cargo package can also use --check without a play profile.
        super::develop::test(kit, &root, &mut test)?;
        if std::fs::read_to_string(root.join("Cargo.toml"))?
            .parse::<toml_edit::DocumentMut>()?
            .get("profile")
            .and_then(|p| p.get("play"))
            .is_some()
        {
            test.args(["--profile", "play"]);
        }
        test.args(["--test", name, "--", "--include-ignored", "--nocapture"]);
    } else if gallery {
        if full {
            test.args(["--workspace", "--all-features"]);
        } else {
            test.args(["--no-default-features", "-p", "sunward-rules"]);
        }
        let levels = std::env::var_os("RNKIT_LEVELS")
            .map(std::path::absolute)
            .transpose()?
            .unwrap_or_else(|| root.join("levels"));
        test.env("RNKIT_TEST_LEVELS", levels);
    } else {
        // The generated application's default workspace member is the game
        // so cargo run stays unambiguous. Include its shared rules in tests.
        if root.join("game.json").is_file()
            && root.join("server/Cargo.toml").is_file()
            && root.join("rules/Cargo.toml").is_file()
            && std::fs::read_to_string(root.join("Cargo.toml"))
                .ok()
                .and_then(|v| v.parse::<toml_edit::DocumentMut>().ok())
                .and_then(|m| {
                    m.get("workspace")?.get("members")?.as_array().map(|a| {
                        ["server", "rules"]
                            .iter()
                            .all(|n| a.iter().any(|i| i.as_str() == Some(n)))
                    })
                })
                .unwrap_or(false)
        {
            test.arg("--workspace");
        }
        if full {
            test.arg("--all-features");
        } else {
            super::develop::test(kit, &root, &mut test)?;
        }
    }
    if !test.status().context("run game tests")?.success() {
        let message = match check {
            Some(name) => {
                let option = if headless { "--headless " } else { "" };
                format!(
                    "Could not verify tests/{name}.rs. In {} run rnkit game test {option}--check {name} after fixing the error above",
                    root.display()
                )
            }
            None => match &recording {
                Some(input) => format!(
                    "Could not replay {}. Fix the error above, save the scene and retry with --input-script.",
                    input.path.display()
                ),
                None => String::from("game tests failed"),
            },
        };
        return Err(super::sync::failure(&root, &message));
    }
    if let Some(recording) = recording {
        recording.finish()?;
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn named_check_is_one_existing_test_and_cannot_change_cargo_arguments() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let root = dir.path();
        std::fs::create_dir(root.join("tests"))?;
        for bad in [
            "",
            "-p",
            "--help",
            "../x",
            "walk.rs",
            "a/b",
            "walk missing",
            "absent",
        ] {
            assert!(named_test(root, bad).is_err());
        }
        std::fs::write(root.join("tests/walk-left_2.rs"), "")?;
        named_test(root, "walk-left_2")
    }

    #[test]
    fn headless_selection_does_not_enable_optional_renderer_dependencies() {
        // Resolving packages one at a time misses feature unification and
        // optional dependencies whose names also appear in --features.
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let test = engine(&root, false);
        let graph = Command::new(env!("CARGO"))
            .current_dir(&root)
            .args([
                "tree",
                "--offline",
                "--edges",
                "normal,dev",
                "--prefix",
                "none",
                "--format",
                "{p}",
            ])
            .args(test.get_args().skip(1))
            .output()
            .unwrap();
        assert!(
            graph.status.success(),
            "{}",
            String::from_utf8_lossy(&graph.stderr)
        );
        let data = String::from_utf8(graph.stdout).unwrap();
        let deps = data
            .lines()
            .filter_map(|s| s.split_whitespace().next())
            .collect::<std::collections::BTreeSet<_>>();
        for p in [
            "bevy_rapier2d",
            "bevy_rapier3d",
            "rnkit-game-net",
            "rnkit-studio",
        ] {
            assert!(deps.contains(p), "{p}");
        }
        for p in [
            "bevy_render",
            "wgpu",
            "bevy_winit",
            "rnkit-game-host",
            "rnkit-render2d",
            "rnkit-render3d",
        ] {
            assert!(!deps.contains(p), "{p}");
        }
    }

    #[test]
    fn checked_in_sdk_packages_are_covered_once() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap();
        for full in [true, false] {
            let c = engine(root, full);
            let args = c
                .get_args()
                .map(|x| x.to_str().unwrap())
                .collect::<Vec<_>>();
            for &p in HEADLESS.iter().chain(RENDERED) {
                let count = args.windows(2).filter(|v| *v == ["-p", p]).count();
                assert_eq!(count, usize::from(full || HEADLESS.contains(&p)), "{p}");
                assert!(
                    [
                        "crates",
                        "tools",
                        "platforms/apple",
                        "platforms/android",
                        "platforms/windows"
                    ]
                    .iter()
                    .any(|base| root
                        .join(base)
                        .join(p)
                        .join("Cargo.toml")
                        .is_file()),
                    "{p}"
                );
            }
            assert_eq!(args.contains(&"--all-features"), full);
        }
    }
}

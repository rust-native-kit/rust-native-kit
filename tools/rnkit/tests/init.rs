use std::{fs, path::Path, process::Command};
use tempfile::tempdir;

fn rnkit(dir: &Path, args: &[&str], success: bool) -> String {
    let output = Command::new(env!("CARGO_BIN_EXE_rnkit"))
        .current_dir(dir)
        .args(args)
        .env("CI", "1")
        .output()
        .unwrap();
    let err = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.success(), success, "{args:?}: {err}");
    if success {
        String::from_utf8(output.stdout).unwrap()
    } else {
        err.into_owned()
    }
}

#[test]
fn standalone_workspace_has_only_the_requested_hosts() {
    let dir = tempdir().unwrap();
    let dir = dir.path();
    rnkit(
        dir,
        &[
            "init",
            "My Reader",
            "--name",
            "my-reader",
            "--targets",
            "web,android",
            "--ai",
        ],
        true,
    );
    let root = dir.join("My Reader");
    assert!(root.join("AGENTS.md").is_file());
    assert!(root.join("src/theme.rs").is_file());
    assert_eq!(fs::read_dir(root.join("hosts")).unwrap().count(), 2);
    assert!(
        root.join("hosts/android/src/main/AndroidManifest.xml")
            .is_file()
    );
    let main = root.join("hosts/android/src/main");
    assert!(
        fs::read_to_string(main.join("AndroidManifest.xml"))
            .unwrap()
            .contains("@style/RnkitAppTheme")
    );
    let light = fs::read_to_string(main.join("res/values/styles.xml")).unwrap();
    assert!(light.contains("windowLightStatusBar") && light.contains("windowLightNavigationBar"));
    let dark = fs::read_to_string(main.join("res/values-night/styles.xml")).unwrap();
    assert!(dark.contains("Theme.Material.NoActionBar"));
    assert!(!dark.contains("windowLightStatusBar"));
    assert!(root.join("hosts/web/index.html").is_file());
    let manifest = fs::read_to_string(root.join("Cargo.toml")).unwrap();
    assert!(manifest.contains("[profile.rnkit-web]"));
    assert!(!manifest.contains("rnkit-web-sdk"));
    assert!(manifest.contains("[profile.dev.package.rnkit-android-sdk]"));
    assert!(!manifest.contains("rnkit-windows-sdk"));
    assert!(
        !fs::read_to_string(root.join("Cargo.toml"))
            .unwrap()
            .contains("rnkit-platform")
    );
    let report = rnkit(
        dir,
        &["doctor", "--manifest-path", "My Reader/Cargo.toml"],
        true,
    );
    let platforms = |report: &str| {
        report
            .lines()
            .filter(|line| ["iOS", "Android", "macOS", "Windows", "Web"].contains(line))
            .count()
    };
    assert_eq!(platforms(&report), 2, "{report}");
    let metadata = Command::new("cargo")
        .current_dir(&root)
        .args([
            "metadata",
            "--format-version",
            "1",
            "--no-deps",
            "--offline",
        ])
        .output()
        .unwrap();
    assert!(
        metadata.status.success(),
        "{}",
        String::from_utf8_lossy(&metadata.stderr)
    );
    let json: serde_json::Value = serde_json::from_slice(&metadata.stdout).unwrap();
    assert_eq!(json["workspace_members"].as_array().unwrap().len(), 3);
    assert_eq!(
        json["workspace_default_members"].as_array().unwrap().len(),
        1
    );
    assert!(rnkit(&root, &["build"], false).contains("--target"));
    assert!(rnkit(&root, &["build", "--target", "ios"], false).contains("not selected"));
    assert!(!root.join("target").exists());
}

#[test]
fn init_dot_and_single_target_build_are_noninteractive() {
    let dir = tempdir().unwrap();
    let root = dir.path();
    fs::write(root.join("AGENTS.md"), "local").unwrap();
    rnkit(
        root,
        &["init", ".", "--name", "reader", "--targets", "web"],
        true,
    );
    assert_eq!(fs::read_to_string(root.join("AGENTS.md")).unwrap(), "local");
    assert!(rnkit(root, &["build", "--locked"], false).contains("Cargo.lock"));
    assert!(rnkit(root, &["build", "--ios-device"], false).contains("requires the ios target"));
    assert!(!root.join("target").exists());
    assert!(!root.join("Cargo.lock").exists());
}

#[test]
fn conflict_list_precedes_writing_and_no_reinitialization() {
    let dir = tempdir().unwrap();
    let root = dir.path();
    fs::create_dir_all(root.join("hosts/ios")).unwrap();
    fs::write(root.join("hosts/ios/App.swift"), "mine").unwrap();
    fs::write(root.join("AGENTS.md"), "local").unwrap();
    let err = rnkit(
        root,
        &["init", ".", "--name", "reader", "--targets", "ios", "--ai"],
        false,
    );
    assert!(err.contains("App.swift") && !err.contains("AGENTS.md"));
    assert_eq!(
        fs::read_to_string(root.join("hosts/ios/App.swift")).unwrap(),
        "mine"
    );
    assert!(!root.join("src").exists());
    assert!(!root.join("Cargo.toml").exists());
    let args = [
        "init",
        "reader",
        "--targets",
        "ios,macos,android,windows,web",
    ];
    rnkit(root, &args, true);
    let app = root.join("reader");
    for file in ["AGENTS.md", "CLAUDE.md", ".mcp.json", ".cursor/mcp.json"] {
        assert!(app.join(file).is_file(), "{file}");
    }
    let report = rnkit(&app, &["doctor"], true);
    for name in ["iOS", "Android", "macOS", "Windows", "Web"] {
        assert!(report.lines().any(|line| line == name), "{report}");
    }
    fs::write(app.join("src/lib.rs"), "my app").unwrap();
    assert!(rnkit(root, &args, false).contains("lib.rs"));
    assert_eq!(
        fs::read_to_string(app.join("src/lib.rs")).unwrap(),
        "my app"
    );
}

#[test]
fn invalid_or_ambiguous_options_do_not_start_a_project() {
    let dir = tempdir().unwrap();
    let root = dir.path();
    assert!(rnkit(root, &["init", "reader"], false).contains("--targets"));
    for args in [
        &["reader", "--targets", "web,web"][..],
        &["reader", "--targets", "bad"],
        &["reader", "--targets", "ios", "--name", "../foo"],
        &["reader", "--targets", "macos", "--name", "fn"],
        &["reader", "--targets", "ios", "--name", "COM1"],
        &["reader", "--targets", "web", "--kit-path", "."],
    ] {
        let mut cmd = vec!["init"];
        cmd.extend_from_slice(args);
        rnkit(root, &cmd, false);
        assert!(!root.join("reader").exists());
    }
}

#[cfg(unix)]
#[test]
fn existing_symlink_cannot_redirect_generated_sources() {
    let root = tempdir().unwrap();
    let other = tempdir().unwrap();
    std::os::unix::fs::symlink(other.path(), root.path().join("src")).unwrap();
    rnkit(
        root.path(),
        &["init", ".", "--name", "reader", "--targets", "web"],
        false,
    );
    assert!(!other.path().join("lib.rs").exists());
    assert!(!root.path().join("Cargo.toml").exists());
}

#[test]
fn registry_workspace_pins_the_toolchain_without_local_paths() {
    let dir = tempdir().unwrap();
    rnkit(
        dir.path(),
        &[
            "init",
            "portable",
            "--registry",
            "--targets",
            "android,ios,windows,macos,web",
        ],
        true,
    );
    let manifest = fs::read_to_string(dir.path().join("portable/Cargo.toml")).unwrap();
    assert!(!manifest.contains("path ="));
    for name in ["rust-native-kit", "rnkit-platform"] {
        assert!(manifest.contains(&format!("{name} = \"={}\"", env!("CARGO_PKG_VERSION"))));
    }
    rnkit(
        dir.path(),
        &[
            "init",
            "other",
            "--registry",
            "--kit-path",
            ".",
            "--targets",
            "web",
        ],
        false,
    );
    assert!(!dir.path().join("other").exists());
}

#[test]
fn adding_platforms_preserves_sources_comments_and_lockfile() {
    let dir = tempdir().unwrap();
    let root = dir.path();
    rnkit(
        root,
        &["init", ".", "--name", "book", "--targets", "android"],
        true,
    );
    let manifest = root.join("Cargo.toml");
    let mut text = fs::read_to_string(&manifest).unwrap();
    text.push_str("\n# Handwritten settings\n[profile.release]\nopt-level = 2 # Keep this\n");
    fs::write(&manifest, text.replace('\n', "\r\n")).unwrap();
    let native = root.join("hosts/android/build.gradle");
    let screen = root.join("src/app.rs");
    fs::write(&native, b"// user\n").unwrap();
    fs::write(&screen, b"// changed\n").unwrap();
    fs::write(root.join("Cargo.lock"), b"# application lock\n").unwrap();

    let call = || {
        rnkit(
            root,
            &[
                "target", "add", "ios,web", "windows", "macos", "web", "--json",
            ],
            true,
        )
    };
    let initial = call();
    let result: serde_json::Value = serde_json::from_str(&initial).unwrap();
    assert_eq!(
        result["added"],
        serde_json::json!(["ios", "web", "windows", "macos"])
    );
    let text = fs::read_to_string(&manifest).unwrap();
    assert!(
        text.contains("# Handwritten settings\r\n[profile.release]\r\nopt-level = 2 # Keep this")
    );
    assert!(text.contains("[profile.rnkit-web]"));
    assert!(text.contains("[profile.dev.package.rnkit-windows-sdk]"));
    assert!(text.contains("rnkit-platform"));
    assert!(!text.replace("\r\n", "").contains('\n'));
    assert!(root.join("hosts/ios/App.swift").is_file());
    assert!(root.join("hosts/windows/App.csproj").is_file());
    assert!(root.join("hosts/macos/Info.plist").is_file());
    assert!(root.join("hosts/web/index.html").is_file());
    assert_eq!(fs::read_to_string(&native).unwrap(), "// user\n");
    assert_eq!(fs::read_to_string(&screen).unwrap(), "// changed\n");
    assert_eq!(
        fs::read_to_string(root.join("Cargo.lock")).unwrap(),
        "# application lock\n"
    );
    fs::write(root.join("hosts/ios/App.swift"), b"// user\n").unwrap();
    let again: serde_json::Value = serde_json::from_str(&call()).unwrap();
    assert_eq!(again["added"], serde_json::json!([]));
    assert_eq!(text, fs::read_to_string(&manifest).unwrap());
    assert_eq!(
        fs::read_to_string(root.join("hosts/ios/App.swift")).unwrap(),
        "// user\n"
    );
    let output = Command::new("cargo")
        .current_dir(root)
        .args([
            "metadata",
            "--format-version",
            "1",
            "--no-deps",
            "--offline",
        ])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let data: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(data["workspace_members"].as_array().unwrap().len(), 6);
}

#[test]
fn host_file_conflict_aborts_the_whole_target_batch() {
    let dir = tempdir().unwrap();
    let root = dir.path();
    rnkit(
        root,
        &["init", ".", "--name", "reader", "--targets", "web"],
        true,
    );
    fs::create_dir_all(root.join("hosts/windows")).unwrap();
    fs::write(root.join("hosts/windows/Program.cs"), "// ours").unwrap();
    let original = fs::read(root.join("Cargo.toml")).unwrap();
    let error = rnkit(root, &["target", "add", "ios,windows"], false);
    assert!(error.contains("Program.cs"));
    assert_eq!(original, fs::read(root.join("Cargo.toml")).unwrap());
    assert!(!root.join("hosts/windows/App.csproj").exists());
    assert!(!root.join("hosts/ios").exists());
    assert_eq!(
        fs::read_to_string(root.join("hosts/windows/Program.cs")).unwrap(),
        "// ours"
    );
}

#[test]
fn registry_adds_matching_ios_dependency_and_preserves_user_profiles() {
    let dir = tempdir().unwrap();
    let root = dir.path();
    rnkit(
        root,
        &[
            "init",
            ".",
            "--name",
            "reader",
            "--targets",
            "macos",
            "--registry",
        ],
        true,
    );
    let file = root.join("Cargo.toml");
    let mut text = fs::read_to_string(&file).unwrap();
    text.push_str("\n[profile.rnkit-web]\ninherits=\"release\"\nlto=false\n");
    fs::write(&file, text).unwrap();
    rnkit(root, &["target", "add", "ios,web"], true);
    let app = fs::read_to_string(&file).unwrap();
    assert!(app.contains(&format!(
        "rnkit-platform = \"={}\"",
        env!("CARGO_PKG_VERSION")
    )));
    assert_eq!(app.matches("[profile.rnkit-web]").count(), 1);
    assert!(app.contains("lto=false"));
}

#[cfg(unix)]
#[test]
fn target_add_does_not_write_through_linked_host_directories() {
    let dir = tempdir().unwrap();
    let outside = tempdir().unwrap();
    let root = dir.path();
    rnkit(
        root,
        &["init", ".", "--name", "reader", "--targets", "web"],
        true,
    );
    std::os::unix::fs::symlink(outside.path(), root.join("hosts/ios")).unwrap();
    assert!(rnkit(root, &["target", "add", "ios"], false).contains("conflict"));
    assert_eq!(fs::read_dir(outside.path()).unwrap().count(), 0);
}

#[test]
fn parallel_target_additions_keep_each_others_files_and_workspace_members() {
    let dir = tempdir().unwrap();
    let root = dir.path();
    rnkit(
        root,
        &["init", ".", "--name", "reader", "--targets", "macos"],
        true,
    );
    let targets = ["ios", "web", "android", "windows", "ios", "web"];
    let gate = std::sync::Barrier::new(targets.len());
    std::thread::scope(|tasks| {
        for target in targets {
            let gate = &gate;
            tasks.spawn(move || {
                gate.wait();
                rnkit(root, &["target", "add", target], true);
            });
        }
    });
    let app = fs::read_to_string(root.join("Cargo.toml")).unwrap();
    for t in ["macos", "ios", "android", "web", "windows"] {
        assert!(root.join("hosts").join(t).join("Cargo.toml").is_file());
        assert_eq!(app.matches(&format!("\"hosts/{t}\"")).count(), 1);
        assert_eq!(app.matches(&format!("\"{t}\"")).count(), 1);
    }
}

#[test]
fn android_bundle_requires_android_and_release_before_invoking_native_tools() {
    let dir = tempdir().unwrap();
    let app = dir.path();
    rnkit(
        app,
        &["init", ".", "--name", "reader", "--targets", "web,android"],
        true,
    );
    let wrong = rnkit(
        app,
        &["build", "--target", "web", "--release", "--android-bundle"],
        false,
    );
    assert!(wrong.contains("--android-bundle requires a release build"));
    let output = Command::new(env!("CARGO_BIN_EXE_rnkit"))
        .current_dir(app)
        .args(["build", "--target", "android", "--android-bundle", "--json"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    let data: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(data["stage"], "options");
    assert_eq!(data["diagnostics"][0]["code"], "INVALID_ANDROID_BUNDLE");
    assert!(!app.join("target/rnkit/android").exists());
}

#[test]
fn msix_is_opt_in_on_the_windows_release_host() {
    let dir = tempdir().unwrap();
    let app = dir.path();
    rnkit(
        app,
        &["init", ".", "--name", "reader_app", "--targets", "web"],
        true,
    );
    rnkit(app, &["target", "add", "windows"], true);
    let host = app.join("hosts/windows");
    let template = fs::read_to_string(host.join("Package.template.xml")).unwrap();
    assert!(template.contains(r#"Name="RNKit.reader.app""#));
    assert!(template.contains("<!-- rnkit:protocols -->"));
    assert!(
        fs::read_to_string(host.join("App.csproj"))
            .unwrap()
            .contains("$(RnkitMsix)")
    );
    let wrong = rnkit(
        app,
        &["build", "--target", "web", "--release", "--windows-msix"],
        false,
    );
    assert!(wrong.contains("--windows-msix requires a release build"));
    let output = Command::new(env!("CARGO_BIN_EXE_rnkit"))
        .current_dir(app)
        .args(["build", "--target", "windows", "--windows-msix", "--json"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    let data: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(data["stage"], "options");
    assert_eq!(data["diagnostics"][0]["code"], "INVALID_WINDOWS_MSIX");
    assert!(!app.join("target/rnkit/windows-msix").exists());
}

#[test]
fn android_release_optimization_defaults_follow_the_host_and_respect_existing_choices() {
    for (targets, settings, enabled) in [
        ("android", "", true),
        ("web", "", true),
        ("web", "android = { min_sdk = 29 }", true),
        ("web", "android = { shrink = false }", false),
        (
            "web",
            "[package.metadata.rnkit.android]\nshrink = false",
            false,
        ),
    ] {
        let dir = tempdir().unwrap();
        let root = dir.path();
        rnkit(
            root,
            &["init", ".", "--name", "book", "--targets", targets],
            true,
        );
        let file = root.join("Cargo.toml");
        if targets == "web" {
            let text = fs::read_to_string(&file).unwrap();
            assert!(!text.contains("shrink"));
            fs::write(
                &file,
                text.replace(
                    "[package.metadata.rnkit.app]",
                    &format!("{settings}\n\n[package.metadata.rnkit.app]"),
                ),
            )
            .unwrap();
            rnkit(root, &["target", "add", "android"], true);
        }
        let cfg: serde_json::Value = serde_json::from_str(&rnkit(root, &["config"], true)).unwrap();
        assert_eq!(cfg["android"]["shrink"], enabled, "{cfg}");
        if settings.contains("min_sdk") {
            assert_eq!(cfg["android"]["min_sdk"], 29);
        }
        let first = fs::read_to_string(&file).unwrap();
        rnkit(root, &["target", "add", "android"], true);
        assert_eq!(fs::read_to_string(file).unwrap(), first);
    }
}

#[test]
fn portable_windows_rejects_debug_other_targets_and_msix_before_building() {
    let dir = tempdir().unwrap();
    let app = dir.path();
    rnkit(
        app,
        &[
            "init",
            ".",
            "--name",
            "portable",
            "--targets",
            "windows,web",
        ],
        true,
    );
    for options in [
        &["--target", "windows"][..],
        &["--target", "windows", "--release", "--windows-msix"],
        &["--target", "web", "--release"],
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_rnkit"))
            .current_dir(app)
            .args(["build", "--windows-portable", "--json"])
            .args(options)
            .output()
            .unwrap();
        assert!(!output.status.success());
        let data: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(data["stage"], "options");
        assert_eq!(data["diagnostics"][0]["code"], "INVALID_WINDOWS_PORTABLE");
        assert!(!app.join("target/rnkit/windows-portable").exists());
    }
}

#[test]
fn init_guide_and_cli_agree_on_a_buildable_target_and_keep_the_selection() {
    let dir = tempdir().unwrap();
    let root = dir.path();
    let (remote, required, local, selected) = if cfg!(windows) {
        (
            "ios",
            "a Mac with Xcode",
            "windows",
            "ios,android,windows,web",
        )
    } else if cfg!(target_os = "macos") {
        (
            "windows",
            "Windows with MSVC and .NET",
            "macos",
            "windows,android,macos,web",
        )
    } else {
        (
            "windows",
            "Windows with MSVC and .NET",
            "web",
            "windows,ios,web",
        )
    };
    let response = rnkit(root, &["init", "localdemo", "--targets", selected], true);
    let guide = fs::read_to_string(root.join("localdemo/README.md")).unwrap();
    let cmd = format!("rnkit build {local}");
    assert!(response.contains(&cmd) && guide.contains(&cmd));
    let source = fs::read_to_string(root.join("localdemo/Cargo.toml")).unwrap();
    assert!(source.contains(&format!(
        "targets = [\"{}\"]",
        selected.replace(',', "\",\"")
    )));
    let response = rnkit(root, &["init", "remotedemo", "--targets", remote], true);
    let guide = fs::read_to_string(root.join("remotedemo/README.md")).unwrap();
    assert!(response.contains(required) && guide.contains(required));
    assert!(guide.contains(&format!("rnkit build {remote}")));
    assert!(!guide.contains("rnkit devices --target android"));
    assert!(!guide.contains("Playwright"));
}

#[test]
fn an_app_with_an_android_host_can_use_the_network_and_keeps_what_it_chose() {
    // A new app with Android, and one that gets Android later.
    for targets in ["android", "web"] {
        let dir = tempdir().unwrap();
        let root = dir.path();
        rnkit(
            root,
            &["init", ".", "--name", "book", "--targets", targets],
            true,
        );
        let file = root.join("Cargo.toml");
        if targets == "web" {
            // No other platform needs to ask for the network.
            assert!(!fs::read_to_string(&file).unwrap().contains("internet"));
            rnkit(root, &["target", "add", "android"], true);
        }
        let text = fs::read_to_string(&file).unwrap();
        assert_eq!(text.matches("internet = true").count(), 1, "{text}");
        let cfg: serde_json::Value = serde_json::from_str(&rnkit(root, &["config"], true)).unwrap();
        assert_eq!(cfg["permissions"]["internet"], true, "{cfg}");
    }
    // An app that said no stays without it.
    let dir = tempdir().unwrap();
    let root = dir.path();
    rnkit(
        root,
        &["init", ".", "--name", "book", "--targets", "web"],
        true,
    );
    let file = root.join("Cargo.toml");
    let text = fs::read_to_string(&file).unwrap();
    fs::write(
        &file,
        text.replace(
            "[package.metadata.rnkit.app]",
            "[package.metadata.rnkit.permissions]\ninternet = false\n\n[package.metadata.rnkit.app]",
        ),
    )
    .unwrap();
    rnkit(root, &["target", "add", "android"], true);
    let text = fs::read_to_string(&file).unwrap();
    assert!(text.contains("internet = false") && !text.contains("internet = true"));
}

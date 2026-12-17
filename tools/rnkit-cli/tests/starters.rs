use std::{fs, path::Path, process::Command};
use tempfile::tempdir;

fn init(dir: &Path, sample: &str, ok: bool) -> String {
    let out = Command::new(env!("CARGO_BIN_EXE_rnkit"))
        .current_dir(dir)
        .env("CI", "1")
        .args([
            "init",
            ".",
            "--name",
            "storybook",
            "--targets",
            "web",
            "--registry",
            "--ai",
            "--example",
            sample,
        ])
        .output()
        .unwrap();
    assert_eq!(
        out.status.success(),
        ok,
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(if ok { out.stdout } else { out.stderr }).unwrap()
}

#[test]
fn embedded_templates_have_usable_instructions_and_only_the_selected_sources() {
    for (example, entry, scenario) in [
        ("reader", "src/app.rs", "reader_pages"),
        ("tabs", "src/app.rs", "retained_tabs"),
        ("routing", "src/app.rs", "story_routes"),
        ("conversation", "src/app.rs", "conversation"),
        ("list-tabs", "src/app.rs", "reading_positions"),
    ] {
        let tmp = tempdir().unwrap();
        let root = tmp.path();
        let output = init(root, example, true);
        assert!(output.contains(entry));
        assert!(root.join(entry).is_file());
        assert!(root.join("src/screens/mod.rs").is_file());
        let exports = fs::read_to_string(root.join("src/lib.rs")).unwrap();
        assert!(exports.contains("pub use app::app;"));
        assert!(!exports.contains("#[screen]"));
        for name in ["README.md", "AGENTS.md"] {
            let text = fs::read_to_string(root.join(name)).unwrap();
            assert!(text.contains(entry), "{name}: {text}");
            assert!(!text.contains("__"));
            if name == "README.md" {
                assert!(text.contains(&format!("rnkit test {scenario} --target web")));
            }
        }
        let tests = fs::read_to_string(root.join("tests/ui.rs")).unwrap();
        assert!(tests.contains(&format!("fn {scenario}(")));
        assert_eq!(root.join("src/model.rs").exists(), example == "reader");
        let has_router = matches!(example, "tabs" | "routing");
        assert_eq!(
            root.join("assets").exists(),
            example == "conversation" || has_router
        );
        assert_eq!(
            root.join("src/router/routes.rs").exists(),
            example == "routing"
        );
        assert_eq!(root.join("src/router/tabs.rs").exists(), has_router);
        assert_eq!(root.join("tests/steps").exists(), example == "list-tabs");
        let cfg = root.join("Cargo.toml");
        let app = rnkit_build::Project::read(&cfg).unwrap();
        let text = fs::read_to_string(cfg).unwrap();
        // Check the dependency key without matching metadata such as web.base_path.
        assert!(!text.split(['{', ',', '\n']).any(|entry| {
            entry
                .split_once('=')
                .is_some_and(|(key, _)| key.trim() == "path")
        }));
        let routing = example == "routing";
        assert_eq!(
            app.config().web.as_ref().map(|web| web.base_path.as_str()),
            routing.then_some("/")
        );
        let source = fs::read_to_string(root.join(entry)).unwrap();
        assert_eq!(source.contains(".browser_history("), routing);
        if routing {
            assert!(source.contains("BrowserHistory::Details, BrowserAddress::Path"));
        }
        assert!(!root.join("src/navigation").exists());
        if has_router {
            assert_eq!(app.config().app.images.len(), 5);
            assert!(root.join("LUCIDE-LICENSE.txt").is_file());
            for file in [
                "src/components/page.rs",
                "src/router/mod.rs",
                "src/theme/mod.rs",
            ] {
                assert!(root.join(file).is_file());
            }
            for asset in &app.config().app.images {
                assert!(root.join(asset).is_file());
            }
        } else if example == "conversation" {
            assert_eq!(app.config().app.images.len(), 16);
            let mut unique = std::collections::HashSet::new();
            for i in 0..16 {
                let name = format!("assets/walk/{i}.png");
                assert!(app.config().app.images.contains(&name));
                let bytes = fs::read(root.join(name)).unwrap();
                assert!(bytes.starts_with(b"\x89PNG\r\n\x1a\n"));
                assert!(unique.insert(bytes));
            }
            assert!(
                !fs::read_to_string(root.join(entry))
                    .unwrap()
                    .contains("127.0.0.1")
            );
        } else {
            assert!(app.config().app.images.is_empty());
        }
        if example == "list-tabs" {
            assert!(text.contains("size = [440, 520]"));
            assert!(root.join("src/screens/list.rs").is_file());
            for unit in ["edits", "scroll", "offset"] {
                assert!(root.join(format!("src/screens/{unit}.rs")).is_file());
                assert!(root.join(format!("tests/steps/{unit}.rs")).is_file());
            }
        }
    }
}

#[test]
fn detect_image_and_nested_module_conflicts_before_any_writes() {
    for (sample, file) in [
        ("conversation", "assets/walk/15.png"),
        ("routing", "src/router/routes.rs"),
        ("tabs", "src/components/page.rs"),
        ("tabs", "src/screens/saved.rs"),
        ("list-tabs", "tests/steps/offset.rs"),
    ] {
        let tmp = tempdir().unwrap();
        let root = tmp.path();
        let existing = root.join(file);
        fs::create_dir_all(existing.parent().unwrap()).unwrap();
        fs::write(&existing, "keep").unwrap();
        assert!(init(root, sample, false).contains("conflict"));
        assert_eq!(fs::read_to_string(&existing).unwrap(), "keep");
        for item in [
            "Cargo.toml",
            "README.md",
            "AGENTS.md",
            "src/lib.rs",
            "hosts",
            "assets/walk/0.png",
        ] {
            assert!(!root.join(item).exists());
        }
    }
    let tmp = tempdir().unwrap();
    assert!(init(tmp.path(), "../anything", false).contains("unknown example"));
    assert!(fs::read_dir(tmp.path()).unwrap().next().is_none());
}

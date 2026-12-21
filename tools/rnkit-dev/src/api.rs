//! A changed helper can affect both an interpreted screen and machine code.
//! Use the same definition of screen-only edits as the API import keys.
use rnkit_live_syntax::{ApiSource, analyze_save, api_sources};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
};

#[derive(Default)]
pub(super) struct Parts {
    files: BTreeMap<PathBuf, ApiSource>,
    has_api: bool,
    sources: BTreeMap<PathBuf, String>,
}

/// Shared by API detection, syntax diagnostics and the property diff for one save.
#[derive(Default)]
pub(super) struct Checked {
    pub screens: super::live::Parsed,
    pub invalid: Option<(PathBuf, String)>,
}

impl Parts {
    pub fn read(root: &Path) -> Self {
        let files = api_sources(root).unwrap_or_default();
        let has_api = files.values().any(|part| part.has_api);
        let sources = files
            .keys()
            .filter_map(|file| {
                fs::read_to_string(root.join(file))
                    .ok()
                    .map(|s| (file.clone(), s))
            })
            .collect();
        Self {
            files,
            has_api,
            sources,
        }
    }

    pub fn reason(&self, root: &Path, file: &Path) -> String {
        let path = file.to_string_lossy().replace('\\', "/");
        let Some(before) = self.sources.get(file) else {
            return format!("new source {path}");
        };
        let Ok(after) = fs::read_to_string(root.join(file)) else {
            return format!("removed source {path}");
        };
        match rnkit_live_syntax::native_change(before, &after) {
            Some((line, kind)) => format!("{kind} at {path}:{line}"),
            None => format!("source outside the reloadable module set at {path}"),
        }
    }

    pub fn retain_runtime_sources(&self, saved: &mut BTreeSet<PathBuf>) {
        saved.retain(|file| !self.files.get(file).is_some_and(|part| part.test_only));
    }

    /// A changed host file takes precedence over diagnostics in other files.
    pub fn check(
        &self,
        root: &Path,
        saved: &BTreeSet<PathBuf>,
        reloadable: Option<&BTreeSet<PathBuf>>,
    ) -> Result<Checked, PathBuf> {
        let mut checked = Checked::default();
        let mut recheck = None;
        for file in saved {
            if reloadable.is_some_and(|known| !known.contains(file)) {
                return Err(file.clone());
            }
            let before = self.files.get(file).copied().unwrap_or_default();
            let after = match fs::read_to_string(root.join(file)) {
                Ok(text) => match analyze_save(&file.to_string_lossy(), &text) {
                    Ok((screen, api)) => {
                        checked.screens.insert(file.clone(), screen);
                        api
                    }
                    Err(error) => {
                        checked
                            .invalid
                            .get_or_insert_with(|| (file.clone(), error.to_string()));
                        continue;
                    }
                },
                Err(_) => ApiSource::default(),
            };
            if (self.has_api || after.has_api) && before != after {
                recheck.get_or_insert(file);
            }
        }
        // A single file cannot resolve out-of-line model impls. Keep the
        // normal screen-only save fast and re-index once per mixed batch.
        if let Some(file) = recheck {
            let current = api_sources(root).map_err(|_| file.clone())?;
            if rnkit_live_syntax::package_mark(&self.files)
                != rnkit_live_syntax::package_mark(&current)
            {
                return Err(file.clone());
            }
        }
        Ok(checked)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    impl Parts {
        fn changed(
            &self,
            root: &Path,
            saved: &BTreeSet<PathBuf>,
            reloadable: Option<&BTreeSet<PathBuf>>,
        ) -> Option<PathBuf> {
            self.check(root, saved, reloadable).err()
        }
    }

    #[test]
    fn only_model_methods_exclusive_to_the_ui_keep_the_native_key() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        fs::create_dir(root.join("src")).unwrap();
        let file = PathBuf::from("src/actions.rs");
        let saved = BTreeSet::from([file.clone()]);
        let method = "impl Counter { fn count(&self) -> u32 { 1 } fn busy(&self) -> bool { self.count() > 0 } }";
        fs::write(
            root.join("src/state.rs"),
            "#[model] pub struct Counter { n: u32 }",
        )
        .unwrap();
        fs::write(
            root.join("src/view.rs"),
            "#[component] fn button(){ model::<Counter>().busy(); }",
        )
        .unwrap();
        for (host, reload) in [
            ("#[api] fn ready() {}", true),
            ("#[api] fn ready() { model::<Counter>().busy(); }", false),
            (
                "#[api] fn ready() { report() } fn report() { Counter::r#busy(&model()); }",
                false,
            ),
            (
                "#[native_view] fn view() { model::<Counter>().count(); }",
                false,
            ),
            (
                "#[api] fn ready() {} impl Display for Counter { fn fmt(&self){self.count();} }",
                false,
            ),
            ("#[api] fn ready() {} mod legacy { struct Counter; }", false),
            ("#[api] fn ready() {} include!(\"generated.rs\");", false),
        ] {
            fs::write(
                root.join("src/lib.rs"),
                format!("mod state; mod actions; mod view; {host}"),
            )
            .unwrap();
            let write = |s: &str| fs::write(root.join(&file), s).unwrap();
            write(method);
            let parts = Parts::read(root);
            let mark = || rnkit_live_syntax::package_mark(&api_sources(root).unwrap());
            let old = mark();
            write(&method.replace("{ 1 }", "{ 2 }"));
            assert_eq!(
                parts.changed(root, &saved, None).is_none(),
                reload,
                "{host}"
            );
            assert_eq!(mark() == old, reload, "{host}");
            write(&method.replace("u32", "i32"));
            assert_eq!(
                parts.changed(root, &saved, None),
                Some(file.clone()),
                "{host}"
            );
        }
    }

    #[test]
    fn only_private_screen_imports_preserve_host_and_api_key() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        fs::create_dir(root.join("src")).unwrap();
        let file = PathBuf::from("src/lib.rs");
        let saved = BTreeSet::from([file.clone()]);
        let write = |s: &str| fs::write(root.join(&file), s).unwrap();
        let api = "#[api] fn year()->u32{2026}";
        write(&format!("{api}\n#[screen] fn page(){{view()}}"));
        let parts = Parts::read(root);
        let page = "use rust_native::fit_box; #[screen] fn page(){fit_box(350,286,view())}";
        write(&format!("{api}\n{page}"));
        assert_eq!(parts.changed(root, &saved, None), None);
        for other in [
            "pub use rust_native::fit_box;",
            "use rust_native::*;",
            "use rust_native::SizeExt;",
            "use rust_native::fit_box; fn helper(){fit_box()}",
            "use rust_native::fit_box; mod child;",
        ] {
            write(&format!("{api}\n{other} #[screen] fn page(){{fit_box()}}"));
            assert_eq!(parts.changed(root, &saved, None), Some(file.clone()));
        }
        write(&format!("{page}\n#[api] fn year()->u32{{2027}}"));
        assert!(
            parts
                .reason(root, &file)
                .contains("#[api] fn year at src/lib.rs:2")
        );
        assert!(parts.changed(root, &saved, None).is_some());
    }
    #[test]
    fn test_only_files_do_not_restart_or_change_an_api_even_in_a_mixed_save() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        fs::create_dir_all(root.join("src/auth")).unwrap();
        fs::create_dir_all(root.join("src/cover/spec")).unwrap();
        let write = |name: &str, body: &str| fs::write(root.join(name), body).unwrap();
        write(
            "src/lib.rs",
            "mod auth; mod cover; #[api] fn year() -> u32 { 2026 }",
        );
        write("src/cover.rs", "#[cfg(test)] mod spec;");
        write("src/cover/spec/mod.rs", "fn check() {}");
        write(
            "src/auth/mod.rs",
            "#[cfg(test)] mod tests; #[component] fn form() -> impl View { text(\"old\") }",
        );
        write("src/auth/tests.rs", "fn helper() -> bool { true }");
        let mark = || rnkit_live_syntax::package_mark(&api_sources(root).unwrap());
        let before = mark();
        let parts = Parts::read(root);
        write("src/auth/tests.rs", "fn helper(");
        write("src/cover/spec/mod.rs", "fn different() {}");
        let mut saved = BTreeSet::from([
            PathBuf::from("src/auth/tests.rs"),
            PathBuf::from("src/cover/spec/mod.rs"),
        ]);
        parts.retain_runtime_sources(&mut saved);
        assert!(saved.is_empty());
        assert_eq!(before, mark());

        write(
            "src/auth/mod.rs",
            "#[cfg(test)] mod tests; #[component] fn form() -> impl View { text(\"new\") }",
        );
        saved.extend([
            PathBuf::from("src/auth/mod.rs"),
            PathBuf::from("src/auth/tests.rs"),
        ]);
        parts.retain_runtime_sources(&mut saved);
        assert_eq!(saved, BTreeSet::from([PathBuf::from("src/auth/mod.rs")]));
        assert_eq!(parts.changed(root, &saved, Some(&saved)), None);
        assert_eq!(before, mark());

        write("src/auth/mod.rs", "mod tests;");
        assert!(parts.changed(root, &saved, Some(&saved)).is_some());
        assert_ne!(before, mark());
    }

    #[test]
    fn a_production_module_called_tests_still_affects_the_native_host() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        fs::create_dir(root.join("src")).unwrap();
        for decl in [
            "mod tests;",
            "#[cfg(test)] mod tests; #[cfg(not(test))] mod tests;",
            "#[cfg(test)] mod tests; #[path = \"tests.rs\"] mod shared;",
            "#[cfg(test)] mod tests; include!(\"tests.rs\");",
        ] {
            fs::write(
                root.join("src/lib.rs"),
                format!("#[api] fn run() {{}} {decl}"),
            )
            .unwrap();
            let file = PathBuf::from("src/tests.rs");
            fs::write(root.join(&file), "fn initial() {}").unwrap();
            let parts = Parts::read(root);
            fs::write(root.join(&file), "fn updated() {}").unwrap();
            let mut saved = BTreeSet::from([file.clone()]);
            parts.retain_runtime_sources(&mut saved);
            assert_eq!(parts.changed(root, &saved, None), Some(file), "{decl}");
        }
    }

    #[test]
    fn a_view_without_api_functions_still_tracks_platform_helpers() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        fs::create_dir(root.join("src")).unwrap();
        fs::write(
            root.join("src/lib.rs"),
            "mod target; #[native_view(version = 1)] fn toggle(on: NativeProp<bool>) -> Native { target::make(on) }",
        )
        .unwrap();
        let helper = root.join("src/target.rs");
        fs::write(&helper, "fn label() -> u8 { 1 }").unwrap();
        let parts = Parts::read(root);
        let saved = BTreeSet::from([PathBuf::from("src/target.rs")]);
        assert_eq!(parts.changed(root, &saved, None), None);
        fs::write(&helper, "fn label() -> u8 { 2 }").unwrap();
        assert_eq!(
            parts.changed(root, &saved, None),
            Some("src/target.rs".into())
        );
    }

    #[test]
    fn shared_code_invalidates_both_the_running_host_and_update_keys() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        fs::create_dir(root.join("src")).unwrap();
        let file = root.join("src/shared.rs");
        let entry = root.join("src/lib.rs");
        let source = |n, label: &str| {
            format!(
                "pub fn amount(x: u32) -> u32 {{ x + {n} }}
             #[component] fn price() -> impl View {{ text(\"{label}\") }}"
            )
        };
        let saved = BTreeSet::from([PathBuf::from("src/shared.rs")]);
        let mark = || rnkit_live_syntax::package_mark(&api_sources(root).unwrap());
        fs::write(&file, source(1, "first")).unwrap();
        fs::write(&entry, "mod shared;").unwrap();
        let no_api = Parts::read(root);
        fs::write(&file, source(2, "first")).unwrap();
        assert_eq!(no_api.changed(root, &saved, Some(&saved)), None);

        fs::write(
            &entry,
            "mod shared; #[api] fn load() -> u32 { shared::amount(4) }",
        )
        .unwrap();
        let parts = Parts::read(root);
        let initial = mark();
        fs::write(&file, source(2, "second")).unwrap();
        assert_eq!(parts.changed(root, &saved, Some(&saved)), None);
        assert_eq!(mark(), initial);

        fs::write(&file, source(3, "second")).unwrap();
        assert_eq!(
            parts.changed(root, &saved, Some(&saved)),
            Some("src/shared.rs".into())
        );
        assert_ne!(mark(), initial);
    }

    #[test]
    fn a_save_outside_the_screens_asks_for_a_new_build_of_the_app() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        fs::create_dir_all(root.join("src/screens")).unwrap();
        let write = |name: &str, text: &str| fs::write(root.join(name), text).unwrap();
        let api = |body: &str| {
            format!(
                "#[api]\npub fn load() -> u32 {{ helper() }}\nfn helper() -> u32 {{ {body} }}\n"
            )
        };
        write("src/api.rs", &api("1"));
        write(
            "src/screens/home.rs",
            "#[screen]\npub fn home() -> impl View { text(\"a\") }\n",
        );
        write("src/store.rs", "pub fn open() {}\n");
        let parts = Parts::read(root);
        let saved = |names: &[&str]| names.iter().map(PathBuf::from).collect::<BTreeSet<_>>();
        let known = saved(&["src/api.rs", "src/screens/home.rs"]);

        // Nothing changed, and a screen changed.
        assert_eq!(
            parts.changed(root, &saved(&["src/api.rs"]), Some(&known)),
            None
        );
        write(
            "src/screens/home.rs",
            "#[screen]\npub fn home() -> impl View { text(\"b\") }\n",
        );
        assert_eq!(
            parts.changed(root, &saved(&["src/screens/home.rs"]), Some(&known)),
            None
        );
        // What an `#[api]` function calls changed.
        write("src/api.rs", &api("2"));
        assert_eq!(
            parts.changed(
                root,
                &saved(&["src/screens/home.rs", "src/api.rs"]),
                Some(&known)
            ),
            Some("src/api.rs".into())
        );
        // A file that only the app itself is compiled from.
        assert_eq!(
            parts.changed(root, &saved(&["src/store.rs"]), Some(&known)),
            Some("src/store.rs".into())
        );
        assert_eq!(parts.changed(root, &saved(&["src/store.rs"]), None), None);
        // A half-written file waits for the next save.
        write("src/api.rs", "#[api]\npub fn load( -> u32 {");
        assert_eq!(
            parts.changed(root, &saved(&["src/api.rs"]), Some(&known)),
            None
        );
        let checked = parts
            .check(root, &saved(&["src/api.rs"]), Some(&known))
            .unwrap();
        assert_eq!(checked.invalid.unwrap().0, Path::new("src/api.rs"));
        assert!(checked.screens.is_empty());
        // A file gets its first `#[api]` function.
        write("src/screens/home.rs", "#[api]\npub fn now() -> u32 { 1 }\n");
        assert!(
            parts
                .changed(root, &saved(&["src/screens/home.rs"]), Some(&known))
                .is_some()
        );
    }
}

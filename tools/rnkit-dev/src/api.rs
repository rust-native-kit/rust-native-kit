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
        Self { files, has_api }
    }

    /// A changed host file takes precedence over diagnostics in other files.
    pub fn check(
        &self,
        root: &Path,
        saved: &BTreeSet<PathBuf>,
        reloadable: Option<&BTreeSet<PathBuf>>,
    ) -> Result<Checked, PathBuf> {
        let mut checked = Checked::default();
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

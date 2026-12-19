//! Which saves change the app as it was built, and not only its screens.
//!
//! During hot reload the screens run in the interpreter and everything else
//! stays machine code in the app. A save that changes that other part needs
//! a new build of the app. Two things are known without compiling:
//!
//! - a file that holds `#[native]` functions changed outside its screens,
//! - a file changed that the reloadable build is not compiled from at all,
//!   such as a module that only the app itself has.
//!
//! The app also checks for itself: new screens that ask for a native function
//! it does not have are not taken, and `rnkit dev` builds the app again.
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
};

/// The native part of every source, as it was when the app was last built.
#[derive(Default)]
pub(super) struct Parts(BTreeMap<PathBuf, u64>);

fn sources(folder: &Path, root: &Path, found: &mut BTreeMap<PathBuf, u64>) {
    let Ok(entries) = fs::read_dir(folder) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            sources(&path, root, found);
        } else if path.extension().is_some_and(|e| e == "rs")
            && let Some(part) = part(&path)
            && let Ok(local) = path.strip_prefix(root)
        {
            found.insert(local.to_owned(), part);
        }
    }
}

fn part(file: &Path) -> Option<u64> {
    let text = fs::read_to_string(file).ok()?;
    // Most files have none, and need no parsing to know it.
    if !text.contains("native") {
        return None;
    }
    rnkit_live_syntax::native_part(&text)
}

impl Parts {
    /// Read before the build of the app starts, so that a save during the
    /// build is seen as a change afterwards.
    pub fn read(root: &Path) -> Self {
        let mut found = BTreeMap::new();
        sources(&root.join("src"), root, &mut found);
        Self(found)
    }

    /// The first of the saved files that changes the app itself. `reloadable`
    /// names the sources that the screens were compiled from, when known.
    pub fn changed(
        &self,
        root: &Path,
        saved: &BTreeSet<PathBuf>,
        reloadable: Option<&BTreeSet<PathBuf>>,
    ) -> Option<PathBuf> {
        saved
            .iter()
            .find(|file| {
                let path = root.join(file);
                if reloadable.is_some_and(|known| !known.contains(*file)) {
                    return true;
                }
                // A file that does not parse right now says nothing.
                let unreadable = fs::read_to_string(&path).is_ok_and(|text| syn_fails(&text));
                !unreadable && part(&path) != self.0.get(*file).copied()
            })
            .cloned()
    }
}

fn syn_fails(text: &str) -> bool {
    rnkit_live_syntax::analyze("", text).is_err()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_save_outside_the_screens_asks_for_a_new_build_of_the_app() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        fs::create_dir_all(root.join("src/screens")).unwrap();
        let write = |name: &str, text: &str| fs::write(root.join(name), text).unwrap();
        let api = |body: &str| {
            format!(
                "#[native]\npub fn load() -> u32 {{ helper() }}\nfn helper() -> u32 {{ {body} }}\n"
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
        // What a native function calls changed.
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
        write("src/api.rs", "#[native]\npub fn load( -> u32 {");
        assert_eq!(
            parts.changed(root, &saved(&["src/api.rs"]), Some(&known)),
            None
        );
        // A file gets its first native function.
        write(
            "src/screens/home.rs",
            "#[native]\npub fn now() -> u32 { 1 }\n",
        );
        assert!(
            parts
                .changed(root, &saved(&["src/screens/home.rs"]), Some(&known))
                .is_some()
        );
    }
}

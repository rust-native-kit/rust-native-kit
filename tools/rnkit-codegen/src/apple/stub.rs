//! The libraries of an SDK.
//!
//! An SDK has no library that runs. In the place of each one is a text
//! file, `Name.tbd`, that tells the linker what the library has: its path
//! on a device, the symbols it gives out, the libraries it gives out again
//! as a part of itself, and who may link it.
//!
//! A header can declare a function that no library gives out: one that is
//! only for the code of the library itself, or one that a macro stands in
//! for. A program that names such a function does not link. So the stubs
//! say which functions and variables can be bound.

use super::sdk::Platform;
use crate::{Error, Result, err};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::{Path, PathBuf},
};

/// The line that starts each library in a stub.
const START: &str = "--- !tapi-tbd";

/// Where an SDK keeps its frameworks.
const FRAMEWORKS: &str = "System/Library/Frameworks";

/// The library that every program links.
pub const SYSTEM: &str = "/usr/lib/libSystem.B.dylib";

/// One library, as a stub describes it for one platform.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Library {
    /// The path of the library on a device.
    pub path: String,
    /// The functions and variables of C that it gives out, without the `_`
    /// that C puts in front of a name.
    pub symbols: BTreeSet<String>,
    /// The libraries that it gives out again as a part of itself.
    pub again: Vec<String>,
    /// The names that may link it, when not everything may.
    pub clients: Option<Vec<String>>,
}

/// The libraries of one SDK, by their paths on a device.
#[derive(Debug, Default)]
pub struct Stubs {
    libraries: BTreeMap<String, Library>,
    /// The path of the first library of each stub, by the file.
    files: BTreeMap<PathBuf, String>,
}

impl Stubs {
    /// Reads the stubs of the frameworks and of `usr/lib`, and then the
    /// stubs of every library that one of them gives out again.
    pub fn read(sdk: &Path, platform: Platform) -> Result<Self> {
        let mut stubs = Self::default();
        let mut files = Vec::new();
        for folder in [FRAMEWORKS, "usr/lib"] {
            collect(&sdk.join(folder), &mut files)?;
        }
        // A framework may be a link to a folder that is elsewhere in the
        // SDK, which the walk above does not go into.
        if let Ok(entries) = std::fs::read_dir(sdk.join(FRAMEWORKS)) {
            for path in entries.flatten().map(|entry| entry.path()) {
                let name = path.file_stem().unwrap_or_default().to_string_lossy();
                if path.extension().is_some_and(|ending| ending == "framework") {
                    files.push(path.join(format!("{name}.tbd")));
                }
            }
        }
        files.sort();
        for file in &files {
            stubs.add(file, platform)?;
        }
        // A framework may give out a library that is in neither folder.
        let mut tried = BTreeSet::new();
        loop {
            let missing: Vec<String> = stubs
                .libraries
                .values()
                .flat_map(|library| &library.again)
                .filter(|path| !stubs.libraries.contains_key(*path))
                .filter(|path| tried.insert((*path).clone()))
                .cloned()
                .collect();
            if missing.is_empty() {
                break;
            }
            for path in missing {
                if let Some(file) = file_of(sdk, &path) {
                    stubs.add(&file, platform)?;
                }
            }
        }
        Ok(stubs)
    }

    fn add(&mut self, file: &Path, platform: Platform) -> Result<()> {
        let Ok(real) = file.canonicalize() else {
            return Ok(());
        };
        if self.files.contains_key(&real) {
            return Ok(());
        }
        let text = std::fs::read_to_string(&real)
            .map_err(|error| Error(format!("{}: {error}", real.display())))?;
        let libraries =
            read(&text, platform).map_err(|error| Error(format!("{}: {error}", real.display())))?;
        if let Some(first) = libraries.first() {
            self.files.insert(real, first.path.clone());
        }
        for library in libraries {
            self.libraries
                .entry(library.path.clone())
                .or_insert(library);
        }
        Ok(())
    }

    /// The library that a stub file is for.
    pub fn of_file(&self, file: &Path) -> Option<&Library> {
        let real = file.canonicalize().ok()?;
        self.libraries.get(self.files.get(&real)?)
    }

    /// The library at `path` and every library that linking it gives:
    /// those it gives out again, and those that they give out again.
    pub fn reach(&self, path: &str) -> Vec<&Library> {
        let mut found = Vec::new();
        let mut seen = BTreeSet::new();
        let mut next = vec![path];
        while let Some(path) = next.pop() {
            if !seen.insert(path) {
                continue;
            }
            if let Some(library) = self.libraries.get(path) {
                found.push(library);
                next.extend(library.again.iter().map(String::as_str));
            }
        }
        found
    }

    #[cfg(test)]
    pub fn of(libraries: Vec<Library>) -> Self {
        Self {
            libraries: libraries
                .into_iter()
                .map(|library| (library.path.clone(), library))
                .collect(),
            files: BTreeMap::new(),
        }
    }
}

/// The stub files in a folder and in the folders inside it. A link to a
/// file or to a folder is not followed: what it points to is found under
/// its own name.
fn collect(directory: &Path, found: &mut Vec<PathBuf>) -> Result<()> {
    let Ok(entries) = std::fs::read_dir(directory) else {
        return Ok(());
    };
    for entry in entries {
        let entry = entry.map_err(|error| Error(format!("{}: {error}", directory.display())))?;
        let path = entry.path();
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        if kind.is_dir() {
            collect(&path, found)?;
        } else if kind.is_file() && path.extension().is_some_and(|ending| ending == "tbd") {
            found.push(path);
        }
    }
    Ok(())
}

/// The stub in the SDK for the library that is at `path` on a device.
fn file_of(sdk: &Path, path: &str) -> Option<PathBuf> {
    let inside = path.trim_start_matches('/');
    let stem = inside.strip_suffix(".dylib").unwrap_or(inside);
    let file = sdk.join(format!("{stem}.tbd"));
    file.is_file().then_some(file)
}

/// Reads the libraries of one stub. Only what the stub says for the
/// processor of Apple on `platform` is kept.
pub fn read(text: &str, platform: Platform) -> Result<Vec<Library>> {
    if !text.starts_with(START) {
        return err("a stub in a form that is not read");
    }
    let suffix = format!("-{}", platform.name());
    let fits = |target: &str| target.starts_with("arm64") && target.ends_with(&suffix);

    let mut libraries = Vec::new();
    for document in text.split(START).skip(1) {
        let mut library = Library::default();
        // The key at the start of a line that the lines under it are a
        // part of, and whether the part under way is for the platform.
        let mut section = "";
        let mut ours = false;
        let mut lines = document.lines();
        while let Some(line) = lines.next() {
            let top = !line.starts_with([' ', '-']);
            let entry = line.trim_start();
            let entry = entry.strip_prefix("- ").unwrap_or(entry).trim_start();
            let Some((key, value)) = entry.split_once(':') else {
                continue;
            };
            let mut value = value.trim().to_owned();
            if value.starts_with('[') {
                // A list goes on over the lines up to its end.
                let mut last = value.clone();
                while !last.contains(']') {
                    let Some(more) = lines.next() else {
                        return err(format!("`{key}` has a list without an end"));
                    };
                    value.push_str(more);
                    more.clone_into(&mut last);
                }
            }
            if top {
                section = key;
                if key == "install-name" {
                    library.path = plain(&value).to_owned();
                } else if key == "allowable-clients" {
                    library.clients = Some(Vec::new());
                }
                continue;
            }
            match (section, key) {
                (_, "targets") => ours = items(&value).any(&fits),
                ("exports" | "reexports", "symbols" | "weak-symbols" | "thread-local-symbols")
                    if ours =>
                {
                    library.symbols.extend(
                        items(&value)
                            .filter_map(|symbol| symbol.strip_prefix('_'))
                            .filter(|name| is_name(name))
                            .map(str::to_owned),
                    );
                }
                ("reexported-libraries", "libraries") if ours => {
                    library.again.extend(items(&value).map(str::to_owned));
                }
                ("allowable-clients", "clients") if ours => {
                    library
                        .clients
                        .get_or_insert_default()
                        .extend(items(&value).map(str::to_owned));
                }
                _ => {}
            }
        }
        if library.path.is_empty() {
            return err("a library without a path");
        }
        libraries.push(library);
    }
    Ok(libraries)
}

/// The items of a list: `[ a, 'b', "c" ]`.
fn items(list: &str) -> impl Iterator<Item = &str> {
    let inside = list.strip_prefix('[').unwrap_or(list);
    let inside = inside.split(']').next().unwrap_or(inside);
    inside.split(',').map(plain).filter(|item| !item.is_empty())
}

/// A value without the quotes around it.
fn plain(value: &str) -> &str {
    value.trim().trim_matches(['\'', '"'])
}

/// A name that C can write. The stubs also list what Swift and C++ give
/// out, under names that no header of C declares.
fn is_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
}

#[cfg(test)]
mod tests {
    use super::*;

    const KIT: &str = "--- !tapi-tbd
tbd-version:     4
targets:         [ x86_64-macos, arm64e-macos, arm64e.x1-macos, arm64e-maccatalyst ]
install-name:    '/System/Library/Frameworks/Kit.framework/Versions/A/Kit'
current-version: 170
reexported-libraries:
  - targets:         [ x86_64-macos, arm64e-macos ]
    libraries:       [ '/System/Library/Frameworks/Kit.framework/Versions/A/Frameworks/Part.framework/Versions/A/Part',
                       '/usr/lib/libother.A.dylib' ]
  - targets:         [ x86_64-macos ]
    libraries:       [ '/usr/lib/libintel.dylib' ]
exports:
  - targets:         [ x86_64-macos ]
    symbols:         [ _KitOnlyIntel ]
  - targets:         [ x86_64-macos, arm64e-macos ]
    symbols:         [ _KitVersion, _KitMake,
                       '_$s3Kit4makeyyF', __ZN3Kit4makeEv ]
    objc-classes:    [ KitObject ]
    weak-symbols:    [ _KitWeak ]
    thread-local-symbols: [ _KitLocal ]
  - targets:         [ arm64e-maccatalyst ]
    symbols:         [ _KitOnlyCatalyst ]
reexports:
  - targets:         [ arm64e-macos ]
    symbols:         [ _KitFromElsewhere ]
undefineds:
  - targets:         [ arm64e-macos ]
    symbols:         [ _KitNeeds ]
--- !tapi-tbd
tbd-version:     4
targets:         [ x86_64-macos, arm64e-macos ]
install-name:    '/System/Library/Frameworks/Kit.framework/Versions/A/Frameworks/Part.framework/Versions/A/Part'
parent-umbrella:
  - targets:         [ x86_64-macos, arm64e-macos ]
    umbrella:        Kit
allowable-clients:
  - targets:         [ x86_64-macos, arm64e-macos ]
    clients:         [ Kit, 'Other' ]
exports:
  - targets:         [ x86_64-macos, arm64e-macos ]
    symbols:         [ _PartMake ]
...
";

    fn names(library: &Library) -> Vec<&str> {
        library.symbols.iter().map(String::as_str).collect()
    }

    #[test]
    fn a_stub_is_read_into_its_libraries() {
        let libraries = read(KIT, Platform::Macos).unwrap();
        assert_eq!(libraries.len(), 2);
        let kit = &libraries[0];
        assert_eq!(
            kit.path,
            "/System/Library/Frameworks/Kit.framework/Versions/A/Kit"
        );
        // Not what another processor or another platform gets, not what
        // Swift gives out, and not what the library itself needs.
        assert_eq!(
            names(kit),
            [
                "KitFromElsewhere",
                "KitLocal",
                "KitMake",
                "KitVersion",
                "KitWeak",
                "_ZN3Kit4makeEv"
            ]
        );
        assert_eq!(
            kit.again,
            [
                "/System/Library/Frameworks/Kit.framework/Versions/A/Frameworks/Part.framework/Versions/A/Part",
                "/usr/lib/libother.A.dylib"
            ]
        );
        assert_eq!(kit.clients, None);

        let part = &libraries[1];
        assert_eq!(names(part), ["PartMake"]);
        assert_eq!(
            part.clients,
            Some(vec!["Kit".to_owned(), "Other".to_owned()])
        );
    }

    #[test]
    fn another_platform_reads_nothing_out_of_the_same_stub() {
        let libraries = read(KIT, Platform::Ios).unwrap();
        assert!(libraries.iter().all(|library| library.symbols.is_empty()));
        // The stub still says that not everything may link the part.
        assert_eq!(libraries[1].clients, Some(Vec::new()));
    }

    #[test]
    fn what_is_not_a_stub_is_an_error() {
        assert!(read("{\"tapi_tbd_version\": 5}", Platform::Macos).is_err());
        assert!(read("--- !tapi-tbd\ntbd-version: 4\n", Platform::Macos).is_err());
        assert!(
            read(
                "--- !tapi-tbd\ninstall-name: '/a'\nexports:\n  - targets: [ arm64-macos ]\n    symbols: [ _a,\n",
                Platform::Macos
            )
            .is_err()
        );
    }

    // An SDK has links in it, which this test makes as a Mac does.
    #[cfg(unix)]
    #[test]
    fn the_stubs_of_an_sdk_are_read_through_its_links() {
        let sdk = std::env::temp_dir().join(format!("rnkit-stub-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&sdk);
        let stub = |path: &str, symbol: &str, again: &str| {
            let mut text = format!("--- !tapi-tbd\ntbd-version: 4\ninstall-name: '{path}'\n");
            if !again.is_empty() {
                text.push_str(&format!(
                    "reexported-libraries:\n  - targets: [ arm64e-macos ]\n    libraries: [ '{again}' ]\n"
                ));
            }
            text.push_str(&format!(
                "exports:\n  - targets: [ arm64e-macos ]\n    symbols: [ _{symbol} ]\n...\n"
            ));
            text
        };
        let write = |file: &str, text: String| {
            let file = sdk.join(file);
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(file, text).unwrap();
        };
        let frameworks = "System/Library/Frameworks";
        // A framework with its library under a version, as macOS has it.
        write(
            &format!("{frameworks}/Kit.framework/Versions/A/Kit.tbd"),
            stub(
                "/System/Library/Frameworks/Kit.framework/Versions/A/Kit",
                "KitMake",
                "/System/Library/PrivateFrameworks/Hidden.framework/Versions/A/Hidden",
            ),
        );
        std::os::unix::fs::symlink(
            "Versions/A/Kit.tbd",
            sdk.join(format!("{frameworks}/Kit.framework/Kit.tbd")),
        )
        .unwrap();
        // A library that only another one names.
        write(
            "System/Library/PrivateFrameworks/Hidden.framework/Versions/A/Hidden.tbd",
            stub(
                "/System/Library/PrivateFrameworks/Hidden.framework/Versions/A/Hidden",
                "HiddenMake",
                "/usr/lib/libother.A.dylib",
            ),
        );
        write(
            "usr/lib/libother.A.tbd",
            stub("/usr/lib/libother.A.dylib", "other_make", ""),
        );
        // A framework that is a link to a folder elsewhere in the SDK.
        write(
            "System/Cryptexes/OS/Web.framework/Web.tbd",
            stub(
                "/System/Library/Frameworks/Web.framework/Web",
                "WebMake",
                "",
            ),
        );
        std::os::unix::fs::symlink(
            "../../Cryptexes/OS/Web.framework",
            sdk.join(format!("{frameworks}/Web.framework")),
        )
        .unwrap();

        let stubs = Stubs::read(&sdk, Platform::Macos).unwrap();
        let of = |framework: &str| {
            let file = sdk.join(format!(
                "{frameworks}/{framework}.framework/{framework}.tbd"
            ));
            let library = stubs.of_file(&file).map(|library| library.path.clone());
            let mut reached: Vec<String> = library
                .iter()
                .flat_map(|path| stubs.reach(path))
                .flat_map(|library| library.symbols.iter().cloned())
                .collect();
            reached.sort_unstable();
            reached
        };
        let (kit, web, gone) = (of("Kit"), of("Web"), of("Gone"));
        let _ = std::fs::remove_dir_all(&sdk);
        assert_eq!(kit, ["HiddenMake", "KitMake", "other_make"]);
        assert_eq!(web, ["WebMake"]);
        assert!(gone.is_empty());
    }

    #[test]
    fn linking_a_library_gives_what_it_gives_out_again() {
        let library = |path: &str, symbol: &str, again: &[&str]| Library {
            path: path.to_owned(),
            symbols: BTreeSet::from([symbol.to_owned()]),
            again: again.iter().map(|path| (*path).to_owned()).collect(),
            clients: None,
        };
        let stubs = Stubs::of(vec![
            library("/a", "a", &["/b", "/gone"]),
            library("/b", "b", &["/c", "/a"]),
            library("/c", "c", &[]),
            library("/d", "d", &[]),
        ]);
        let mut reached: Vec<&str> = stubs
            .reach("/a")
            .iter()
            .flat_map(|library| names(library))
            .collect();
        reached.sort_unstable();
        assert_eq!(reached, ["a", "b", "c"]);
        assert!(stubs.reach("/gone").is_empty());
    }
}

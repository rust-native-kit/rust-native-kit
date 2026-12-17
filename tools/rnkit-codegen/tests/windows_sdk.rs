//! The bindings of the Windows App SDK in this repository are what the
//! generator writes today from the packages they name.
//!
//! The NuGet packages are where `dotnet restore` of the Windows host puts
//! them, and the `windows` crate is the one that `Cargo.lock` names, in the
//! registry of Cargo. Set `RNKIT_NUGET_PACKAGES` or `RNKIT_WINDOWS_CRATE` to
//! read them from somewhere else.
use rnkit_codegen::windows::generate;
use std::{
    collections::BTreeMap,
    env, fs,
    path::{Path, PathBuf},
};

fn workspace() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn packages() -> PathBuf {
    env::var_os("RNKIT_NUGET_PACKAGES").map_or_else(
        || workspace().join("target/dotnet-home/.nuget/packages"),
        PathBuf::from,
    )
}

/// The source of the `windows` crate at the version the workspace locks.
fn windows_crate() -> PathBuf {
    if let Some(path) = env::var_os("RNKIT_WINDOWS_CRATE") {
        return PathBuf::from(path);
    }
    let lock = fs::read_to_string(workspace().join("Cargo.lock")).unwrap();
    let after = lock
        .split("name = \"windows\"\n")
        .nth(1)
        .expect("the windows crate in Cargo.lock");
    let version = after.split('"').nth(1).unwrap();
    let home = env::var_os("CARGO_HOME").map_or_else(
        || PathBuf::from(env::var_os("HOME").expect("a home directory")).join(".cargo"),
        PathBuf::from,
    );
    let registries = fs::read_dir(home.join("registry/src")).expect("the registry of Cargo");
    registries
        .filter_map(|registry| Some(registry.ok()?.path().join(format!("windows-{version}"))))
        .find(|path| path.is_dir())
        .expect("the source of the windows crate; run `cargo fetch`")
}

/// Every file below `root` that the generator writes, by its path.
fn written(root: &Path) -> BTreeMap<String, Vec<u8>> {
    fn walk(root: &Path, directory: &Path, files: &mut BTreeMap<String, Vec<u8>>) {
        for entry in fs::read_dir(directory).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                walk(root, &path, files);
            } else {
                let name = path.strip_prefix(root).unwrap().to_string_lossy();
                files.insert(name.replace('\\', "/"), fs::read(&path).unwrap());
            }
        }
    }
    let mut files = BTreeMap::new();
    walk(root, &root.join("src"), &mut files);
    for name in ["Cargo.toml", "api.tsv"] {
        files.insert(name.to_owned(), fs::read(root.join(name)).unwrap());
    }
    files
}

#[test]
#[ignore = "needs the NuGet packages of the Windows App SDK and the source of the windows crate"]
fn the_bindings_in_the_repository_are_what_the_generator_writes() {
    let out = env::temp_dir().join(format!("rnkit-windows-sdk-{}", std::process::id()));
    let _ = fs::remove_dir_all(&out);
    let report = generate(&packages(), &windows_crate(), &out).unwrap();

    // Everything that the SDK declares and Rust code can call is bound.
    let (declared, bound) = report.declarations();
    assert!(declared > 20_000, "{declared}");
    let reasons = report.reasons();
    let known = [
        "a version marker, with nothing to call",
        "an annotation, with nothing to call",
    ];
    assert!(
        reasons
            .keys()
            .all(|reason| known.contains(&reason.as_str())),
        "{reasons:?}"
    );
    assert_eq!(declared - bound, reasons.values().sum::<usize>());
    // Rust can implement every interface and derive from every class that
    // the SDK opens to it.
    for kind in ["implement", "compose"] {
        let (open, supplied) = report.count(kind);
        assert!(
            open > 200 && open == supplied,
            "{kind}: {supplied} of {open}"
        );
    }

    let committed = written(&workspace().join("platforms/windows/rnkit-windows-sdk"));
    let fresh = written(&out);
    assert_eq!(
        committed.keys().collect::<Vec<_>>(),
        fresh.keys().collect::<Vec<_>>()
    );
    for (name, bytes) in &fresh {
        assert!(
            committed[name] == *bytes,
            "{name} differs: generate the bindings again"
        );
    }
    fs::remove_dir_all(&out).unwrap();
}

#[test]
fn every_overload_has_its_own_key_and_unambiguous_rust_name() {
    let table = fs::read_to_string(workspace().join("platforms/windows/rnkit-windows-sdk/api.tsv"))
        .unwrap();
    let mut keys = std::collections::BTreeSet::new();
    let mut clear = Vec::new();
    for row in table.lines().skip(1) {
        let mut fields = row.split('\t');
        let ty = fields.next().unwrap();
        let kind = fields.next().unwrap();
        let key = fields.next().unwrap();
        let rust = fields.next().unwrap();
        assert!(keys.insert((ty, kind, key)), "duplicate {row}");
        assert!(!rust.contains('|'), "ambiguous {row}");
        if ty.ends_with(".CoreWebView2Profile") && key.contains(".ClearBrowsingDataAsync(") {
            clear.push((
                key.split_once('(').unwrap().1.split_once(')').unwrap().0,
                rust,
            ));
        }
    }
    assert_eq!(
        clear,
        [
            (
                "Microsoft.Web.WebView2.Core.CoreWebView2BrowsingDataKinds,Windows.Foundation.DateTime,Windows.Foundation.DateTime",
                "ClearBrowsingDataAsync"
            ),
            ("", "ClearBrowsingDataAsync2"),
            (
                "Microsoft.Web.WebView2.Core.CoreWebView2BrowsingDataKinds",
                "ClearBrowsingDataAsync3"
            ),
        ]
    );
}

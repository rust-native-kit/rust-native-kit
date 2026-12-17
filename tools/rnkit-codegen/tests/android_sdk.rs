//! The bindings of the Android platform in this repository are what the
//! generator writes today from the platform they name.
//!
//! The platform uses `platforms/android-37.0` and the `platforms/android-36` baseline of the Android SDK at
//! `ANDROID_HOME`. Run with `cargo test -p rnkit-codegen --test android_sdk -- --ignored`.
use rnkit_codegen::android::{emit, generate_with_baseline};
use std::{
    collections::BTreeMap,
    env, fs,
    path::{Path, PathBuf},
};

fn workspace() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn platform(level: &str) -> PathBuf {
    let sdk = env::var_os("ANDROID_HOME")
        .or_else(|| env::var_os("ANDROID_SDK_ROOT"))
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(env::var_os("HOME").expect("HOME")).join("Library/Android/sdk")
        });
    let directory = sdk.join(format!("platforms/android-{level}"));
    assert!(
        directory.join("android.jar").exists(),
        "install Android platform {level}"
    );
    directory
}

/// What the generator wrote below the crate root: the manifest, the root of
/// the crate and every package. The files that are written by hand sit
/// directly in `src` and are left out.
fn written(root: &Path) -> BTreeMap<String, String> {
    fn walk(root: &Path, directory: &Path, files: &mut BTreeMap<String, String>) {
        for entry in fs::read_dir(directory).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                walk(root, &path, files);
            } else {
                let name = path.strip_prefix(root).unwrap().to_string_lossy();
                files.insert(name.replace('\\', "/"), fs::read_to_string(&path).unwrap());
            }
        }
    }
    let mut files = BTreeMap::new();
    for entry in fs::read_dir(root.join("src")).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            walk(root, &path, &mut files);
        }
    }
    for name in ["Cargo.toml", "src/lib.rs"] {
        files.insert(
            name.to_owned(),
            fs::read_to_string(root.join(name)).unwrap(),
        );
    }
    files
}

#[test]
#[ignore = "needs Android platforms 36 and 37.0"]
fn the_bindings_in_the_repository_are_what_the_generator_writes() {
    let root = workspace().join("platforms/android/rnkit-android-sdk");
    let table = fs::read_to_string(root.join("api.tsv")).unwrap();
    let output =
        generate_with_baseline(&platform("37.0"), Some(&platform("36")), Some(&table)).unwrap();

    let declared =
        |row: &&emit::Row| matches!(row.kind, "type" | "constructor" | "method" | "field");
    let all = output.table.iter().filter(declared).count();
    assert!(all > 99_000, "{all}");
    let field = |owner: &str, key: &str| {
        output
            .table
            .iter()
            .find(|r| r.class == owner && r.key == key && r.kind == "field")
            .unwrap()
    };
    assert_eq!(
        field("android/content/Context", "FINGERPRINT_SERVICE")
            .removed
            .as_deref(),
        Some("37.0")
    );
    assert!(
        output
            .table
            .iter()
            .any(|r| r.since.as_deref() == Some("36.1") && r.kind == "method")
    );
    assert!(output.table.iter().any(|r| r.class
        == "android/hardware/fingerprint/FingerprintManager"
        && r.kind == "method"
        && r.removed.as_deref() == Some("37.0")));
    assert!(
        output
            .table
            .iter()
            .any(|r| r.class == "android/app/AnrTypes"
                && r.kind == "type"
                && r.since.as_deref() == Some("37.0"))
    );
    // Only a protected member of a class that nobody can extend has no Rust name.
    let reasons: BTreeMap<&str, usize> = output
        .table
        .iter()
        .filter(declared)
        .filter_map(|row| row.rust.as_ref().err())
        .fold(BTreeMap::new(), |mut reasons, reason| {
            *reasons.entry(reason.as_str()).or_default() += 1;
            reasons
        });
    assert_eq!(
        reasons.keys().copied().collect::<Vec<_>>(),
        ["protected in a final class"],
        "{reasons:?}"
    );
    // Rust implements every interface, and extends every class that is not
    // final and has a constructor.
    let count = |kind: &str, reason: Option<&str>| {
        output
            .table
            .iter()
            .filter(|row| row.kind == kind)
            .filter(|row| row.rust.as_ref().err().map(String::as_str) == reason)
            .count()
    };
    assert!(count("implement", None) > 1000);
    assert_eq!(
        count("implement", None),
        output
            .table
            .iter()
            .filter(|row| row.kind == "implement")
            .count()
    );
    let classes = output
        .table
        .iter()
        .filter(|row| row.kind == "extend")
        .count();
    assert!(count("extend", None) > 2000);
    assert_eq!(
        count("extend", None)
            + count("extend", Some("final class"))
            + count("extend", Some("no constructor")),
        classes
    );

    assert!(
        emit::table_text(&output.table) == table,
        "api.tsv differs: generate the bindings again"
    );
    let committed = written(&root);
    assert_eq!(
        committed.keys().collect::<Vec<_>>(),
        output.files.keys().collect::<Vec<_>>()
    );
    for (name, text) in &output.files {
        assert!(
            committed[name] == *text,
            "{name} differs: generate the bindings again"
        );
    }
}

#[test]
#[ignore = "needs Android platforms 36 and 37.0"]
fn the_names_do_not_need_the_table() {
    let root = workspace().join("platforms/android/rnkit-android-sdk");
    let table = fs::read_to_string(root.join("api.tsv")).unwrap();
    // A platform that is generated for the first time gets the names that
    // this one has. The table only keeps them when a later platform adds to it.
    let fresh = generate_with_baseline(&platform("37.0"), Some(&platform("36")), None).unwrap();
    assert!(
        emit::table_text(&fresh.table) == table,
        "the names depend on the table of an earlier run"
    );
}

fn artifact(group: &str, name: &str, version: &str) -> PathBuf {
    let gradle = env::var_os("GRADLE_USER_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env::var_os("HOME").expect("HOME")).join(".gradle"));
    let dir = gradle
        .join("caches/modules-2/files-2.1")
        .join(group)
        .join(name)
        .join(version);
    let artifacts: Vec<_> = fs::read_dir(&dir)
        .expect("build the Android debug host to resolve the AARs")
        .map(|entry| entry.unwrap().path().join(format!("{name}-{version}.aar")))
        .filter(|path| path.is_file())
        .collect();
    assert_eq!(
        artifacts.len(),
        1,
        "expected one AAR under {}",
        dir.display()
    );
    artifacts[0].clone()
}

#[test]
#[ignore = "needs platform 37.0 and the debug host's two AARs from Gradle"]
fn libraries_match_the_public_bytecode_of_the_host() {
    let root = workspace().join("platforms/android/rnkit-android-libraries");
    let output = rnkit_codegen::android::libraries::generate(
        &platform("37.0"),
        &artifact("androidx.core", "core", "1.18.0"),
        &artifact("com.google.android.material", "material", "1.13.0"),
    )
    .unwrap();
    let table = emit::table_text(&output.table);
    assert!(
        table == fs::read_to_string(root.join("api.tsv")).unwrap(),
        "library table differs"
    );
    assert!(
        table.contains("androidx/core/graphics/ColorUtils\tmethod\tblendARGB(IIF)I\tblend_argb\t")
    );
    assert!(table.contains(
        "com/google/android/material/color/ColorRoles\tmethod\tgetAccent()I\tget_accent\t"
    ));
    for (prefix, count) in [
        ("androidx/core/", 341),
        ("com/google/android/material/", 274),
    ] {
        assert_eq!(
            output
                .table
                .iter()
                .filter(|row| row.kind == "type" && row.class.starts_with(prefix))
                .count(),
            count
        );
    }
    for hidden in [
        "com/google/android/material/shape/ShapePath\tfield\tANGLE_LEFT\t",
        "com/google/android/material/internal/BaselineLayout\ttype\t",
        "com/google/android/material/tabs/TabLayout$LabelVisibility\ttype\t",
        "androidx/core/os/ProfilingRequest\tconstructor\t",
        "androidx/core/os/ProfilingRequestBuilder\tconstructor\t",
        "androidx/core/os/BufferFillPolicy\tmethod\tgetValue$core",
    ] {
        assert!(!table.contains(hidden), "{hidden}")
    }
    assert!(table.contains(
        "androidx/core/os/ProfilingRequest\tmethod\tgetProfilingType()I\tget_profiling_type\t35\t"
    ));
    assert!(table.contains("androidx/core/graphics/ColorUtils\tmethod\tcompositeColors(II)I\tcomposite_colors_int_int\t"));
    assert!(table.contains("androidx/core/util/Pools$SimplePool\textend\t\tcrate::"));
    assert_eq!(
        output
            .table
            .iter()
            .filter(|r| r.kind == "implement" && r.rust.is_ok())
            .count(),
        107
    );
    let slider = &output.files["src/com/google/android/material/slider/impls.rs"];
    assert!(slider.contains("onValueChange(Ljava/lang/Object;FZ)"));
    assert!(
        slider
            .contains("is_instance_of::<crate::com::google::android::material::slider::Slider>()")
    );
    assert!(
        output
            .table
            .iter()
            .any(|r| r.class.ends_with("/MaterialButton")
                && r.kind == "extend"
                && r.reach == "declared")
    );
    let button = &output.files["src/com/google/android/material/button/mod.rs"];
    assert!(button.contains("j::Extends<crate::android::widget::Button> for MaterialButton"));
    assert!(button.contains("j::Extends<crate::android::view::View> for MaterialButton"));
    assert!(!table.contains("- hidden type androidx/"));
    assert!(!table.contains("androidx/appcompat/widget/AppCompatButton\ttype"));
    // Public JVM class, explicitly restricted to the library group.
    assert!(
        !table
            .lines()
            .any(|l| l.starts_with("com/google/android/material/animation/AnimationUtils\t"))
    );
    let mut files = written(&root);
    files.insert(
        "abi.tsv".into(),
        fs::read_to_string(root.join("abi.tsv")).unwrap(),
    );
    files.remove("src/lib.rs");
    let manifest = &files["Cargo.toml"];
    for feature in &output.features {
        assert!(
            manifest.contains(&format!("{feature} = []")),
            "feature missing: {feature}"
        );
    }
    assert_eq!(
        files.keys().collect::<Vec<_>>(),
        output.files.keys().collect::<Vec<_>>()
    );
    for (name, text) in &output.files {
        assert!(
            files[name] == *text,
            "{name} differs: generate the library bindings again"
        );
    }
}

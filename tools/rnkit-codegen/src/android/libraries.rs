//! Public library APIs from the two AARs verified against their sources.
//! Unlike the platform SDK, a public JVM symbol alone is insufficient.
mod references;
use super::{Api, emit, names::Names};
use crate::{Error, Result, err, zip::Archive};
pub use references::capture;
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Write,
    fs,
    path::Path,
};

struct Artifact {
    identity: &'static str,
    version: &'static str,
    package: &'static str,
}
const CORE: Artifact = Artifact {
    identity: "androidx.core_core",
    version: "1.18.0",
    package: "androidx/core/",
};
const MATERIAL: Artifact = Artifact {
    identity: "com.google.android.material_material",
    version: "1.13.0",
    package: "com/google/android/material/",
};

fn read_aar(path: &Path, source: &Artifact) -> Result<Api> {
    let data = fs::read(path)?;
    let archive = Archive::open(&data)?;
    let mut jars = archive
        .entries()
        .iter()
        .filter(|entry| entry.name == "classes.jar");
    let file = jars
        .next()
        .ok_or_else(|| Error(format!("{}: missing classes.jar", path.display())))?;
    if jars.next().is_some() {
        return err("duplicate classes.jar in AAR");
    }
    let bytes = archive.read(file)?;
    let jar = Archive::open(&bytes)?;
    let key = format!("META-INF/{}.version", source.identity);
    let version = jar
        .entries()
        .iter()
        .find(|e| e.name == key)
        .ok_or_else(|| Error(format!("{} missing {key}", path.display())))?;
    let data = jar.read(version)?;
    let found = String::from_utf8_lossy(&data);
    if found.trim() != source.version {
        return err(format!(
            "{} is {}, expected {}. Review the matching source annotations and Kotlin visibility before changing the pinned version.",
            source.identity,
            found.trim(),
            source.version
        ));
    }
    Api::read_classes(&bytes, true)
}

fn exposed(types: &BTreeMap<String, super::Type>, mut name: &str) -> bool {
    // A class file records the access of the inner type independently of
    // its enclosing types. Some owners are @RestrictTo or package-private.
    loop {
        if !types.contains_key(name)
            || matches!(
                name,
                "com/google/android/material/internal/BaselineLayout"
                    | "com/google/android/material/tabs/TabLayout$LabelVisibility"
            )
        {
            return false;
        }
        let Some((outer, _)) = name.rsplit_once('$') else {
            return true;
        };
        name = outer;
    }
}
fn public_member(owner: &str, member: &super::Member) -> bool {
    // Kotlin internal visibility in the pinned Core sources, Profiling.kt.
    // internal constructors can be public, unmarked JVM entry points.
    !matches!(
        (owner, member.name.as_str()),
        ("com/google/android/material/shape/ShapePath", "ANGLE_LEFT")
            | ("androidx/core/os/BufferFillPolicy", "getValue$core")
            | (
                "androidx/core/os/ProfilingRequest" | "androidx/core/os/ProfilingRequestBuilder",
                "<init>"
            )
    )
}

fn library_types(mut api: Api, source: &Artifact) -> Result<Api> {
    let public: BTreeSet<_> = api
        .types
        .keys()
        .filter(|name| exposed(&api.types, name))
        .cloned()
        .collect();
    api.types.retain(|name, _| public.contains(name));
    let levels = api
        .types
        .iter()
        .filter_map(|(name, ty)| Some((name.clone(), ty.since.as_ref()?.parse::<u32>().ok()?)))
        .collect::<BTreeMap<_, _>>();
    for (name, ty) in &mut api.types {
        if !name.starts_with(source.package) {
            return err(format!("unexpected library class {name}"));
        }
        ty.members.retain(|member| public_member(name, member));
        let mut minimum = 0;
        let mut ancestor = Some(name.as_str());
        while let Some(outer) = ancestor {
            minimum = minimum.max(levels.get(outer).copied().unwrap_or_default());
            ancestor = outer.rsplit_once('$').map(|(k, _)| k);
        }
        if minimum > 1 {
            ty.since = Some(minimum.to_string());
            for member in &mut ty.members {
                let own = member
                    .since
                    .as_ref()
                    .and_then(|n| n.parse::<u32>().ok())
                    .unwrap_or_default();
                member.since = Some(minimum.max(own).to_string());
            }
        }
    }
    Ok(api)
}

/// Types are always present. Each package of methods has its own feature.
fn manifest(features: &[String]) -> String {
    let mut text = String::from(
        "[package]\nname = \"rnkit-android-libraries\"\ndescription = \"Rust bindings for AndroidX Core and Material\"\nversion.workspace = true\nedition.workspace = true\nrepository.workspace = true\npublish.workspace = true\nlicense.workspace = true\nhomepage.workspace = true\nkeywords = [\"android\", \"androidx\", \"bindings\", \"material\"]\ncategories = [\"api-bindings\", \"external-ffi-bindings\"]\n\n[package.metadata.docs.rs]\ntargets = [\"aarch64-linux-android\"]\n\n[lints.rust]\nunused_must_use = \"deny\"\n\n[dependencies]\nrnkit-jni.workspace = true\nrnkit-android-sdk.workspace = true\n\n[features]\ndefault = []\nextend = [\"rnkit-android-sdk/extend\"]\nall = [\"androidx-core\", \"material\", \"extend\"]\n",
    );
    for (group, prefix) in [
        ("androidx-core", "androidx-core-"),
        ("material", "com-google-android-material-"),
    ] {
        let _ = writeln!(text, "{group} = [");
        for feature in features.iter().filter(|name| name.starts_with(prefix)) {
            let _ = writeln!(text, "    \"{feature}\",");
        }
        text.push_str("]\n");
    }
    for feature in features {
        let _ = writeln!(text, "{feature} = []");
    }
    text.push_str(
        r#"
[[package.metadata.rnkit.extension]]
schema = 1
id = "androidx.core"
when_any = ["androidx-core-*"]

[package.metadata.rnkit.extension.android]
artifacts = ["androidx.core:core:1.18.0"]
keep_classes = ["androidx.core.**"]

[[package.metadata.rnkit.extension]]
schema = 1
id = "com.google.android.material"
when_any = ["com-google-android-material-*"]

[package.metadata.rnkit.extension.android]
artifacts = ["com.google.android.material:material:1.13.0"]
keep_classes = ["com.google.android.material.**"]
"#,
    );
    text
}

pub fn generate(platform: &Path, core: &Path, material: &Path) -> Result<emit::Output> {
    let mut api = Api::read_platform(platform)?;
    let mut selected = BTreeSet::new();
    for (file, artifact) in [(core, &CORE), (material, &MATERIAL)] {
        let found = library_types(read_aar(file, artifact)?, artifact)?;
        for (name, ty) in found.types {
            if api.types.insert(name.clone(), ty).is_some() {
                return err(format!("duplicate class {name}"));
            }
            selected.insert(name);
        }
    }
    let refs = references::insert(&mut api, include_str!("libraries/references.tsv"))?;
    // Incomplete ancestry means we can offer overrides on a concrete
    // class itself, while withholding unverified inherited overrides.
    let mut incomplete = refs.skipped_base;
    loop {
        let before = incomplete.len();
        for class in &selected {
            let ty = &api.types[class];
            if ty.superclass.iter().chain(&ty.interfaces).any(|p| {
                !api.types.contains_key(p) || refs.opaque.contains(p) || incomplete.contains(p)
            }) {
                incomplete.insert(class.clone());
            }
        }
        if before == incomplete.len() {
            break;
        }
    }
    let scope = emit::Library {
        public: selected,
        opaque: refs.opaque,
        incomplete,
    };
    // Keep existing overloads stable when @RequiresApi changes the order.
    let mut previous = Names::default();
    previous.insert(
        "androidx/core/graphics/ColorUtils",
        "compositeColors(II)I",
        "composite_colors_int_int".into(),
    );
    previous.insert(
        "androidx/core/view/ContentInfoCompat",
        "partition(Landroidx/core/util/Predicate;)Landroid/util/Pair;",
        "partition_predicate".into(),
    );
    let names = Names::assign(&api, &previous);
    let mut output = emit::generate_selected(&api, &names, Some(&scope));
    output
        .files
        .insert("Cargo.toml".to_owned(), manifest(&output.features));
    output.files.insert(
        "abi.tsv".into(),
        runtime_inventory(&api, &scope, &output.table),
    );
    Ok(output)
}

/// Compact runtime inventory for the debug APK. Unlike the Rust name table
/// this records field descriptors and static dispatch, including constructors.
/// Only emitted members are checked. No platform-private symbol is looked up.
fn runtime_inventory(api: &Api, scope: &emit::Library, rows: &[emit::Row]) -> String {
    let mut text = String::from("kind\tlevel\tsignature\tparents\n");
    let known: BTreeSet<_> = rows
        .iter()
        .filter(|row| row.rust.is_ok())
        .map(|row| (row.class.as_str(), row.key.as_str()))
        .collect();
    for name in scope.public.union(&scope.opaque) {
        let ty = &api.types[name];
        let parents = ty
            .superclass
            .iter()
            .chain(&ty.interfaces)
            .filter(|s| api.types.contains_key(*s))
            .cloned()
            .collect::<Vec<_>>()
            .join(",");
        let kind = if scope.opaque.contains(name) {
            "ref"
        } else {
            "type"
        };
        let _ = writeln!(
            text,
            "{kind}\t{}\t{name}\t{parents}",
            ty.since.as_deref().unwrap_or("1")
        );
        for member in &ty.members {
            if !known.contains(&(name.as_str(), member.key().as_str())) {
                continue;
            }
            let mode = if member.is_static {
                "static"
            } else {
                "instance"
            };
            let _ = writeln!(
                text,
                "{mode}\t{}\t{}{}\t",
                member.since.as_deref().unwrap_or("1"),
                member.name,
                member.descriptor
            );
        }
    }
    text
}

/// The hidden generic base has no methods beyond these. Both public
/// listener interfaces redeclare *all* of them on Slider and RangeSlider.
/// Require the matching javac forwarder rather than exposing the base.
pub(super) fn listener(ty: &super::Type) -> Option<&str> {
    let (owner, suffix) = ty.name.rsplit_once('$')?;
    if !matches!(
        owner,
        "com/google/android/material/slider/Slider"
            | "com/google/android/material/slider/RangeSlider"
    ) {
        return None;
    }
    let (base, methods): (&str, &[(&str, &str)]) = match suffix {
        "OnChangeListener" => ("BaseOnChangeListener", &[("onValueChange", "FZ")]),
        "OnSliderTouchListener" => (
            "BaseOnSliderTouchListener",
            &[("onStartTrackingTouch", ""), ("onStopTrackingTouch", "")],
        ),
        _ => return None,
    };
    if ty.interfaces != [format!("com/google/android/material/slider/{base}")]
        || ty.members.len() != methods.len()
        || ty.bridges.len() != methods.len()
    {
        return None;
    }
    for &(name, rest) in methods {
        if ty.member(&format!("{name}(L{owner};{rest})V")).is_none()
            || !ty
                .bridges
                .iter()
                .any(|(n, desc)| n == name && desc == &format!("(Ljava/lang/Object;{rest})V"))
        {
            return None;
        }
    }
    Some(owner)
}

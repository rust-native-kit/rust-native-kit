//! The first generator case from the binding design: the same class in two
//! SDK levels. Run with `cargo test -p rnkit-codegen -- --ignored` on a machine
//! with Android platforms 33 and 36 installed.
use rnkit_codegen::android::{Api, MemberKind};
use std::path::PathBuf;

fn platform(level: u32) -> PathBuf {
    let sdk = std::env::var_os("ANDROID_HOME")
        .or_else(|| std::env::var_os("ANDROID_SDK_ROOT"))
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(std::env::var_os("HOME").expect("HOME")).join("Library/Android/sdk")
        });
    let directory = sdk.join(format!("platforms/android-{level}"));
    assert!(
        directory.join("android.jar").exists(),
        "install Android platform {level}"
    );
    directory
}

const CLASS: &str = "android/view/WindowMetrics";
const OLD: &str = "<init>(Landroid/graphics/Rect;Landroid/view/WindowInsets;)V";
const WITH_DENSITY: &str = "<init>(Landroid/graphics/Rect;Landroid/view/WindowInsets;F)V";
const DENSITY: &str = "getDensity()F";

#[test]
#[ignore = "needs Android SDK platforms 33 and 36"]
fn overloads_and_levels_are_told_apart() {
    let old = Api::read_platform(&platform(33)).unwrap();
    let new = Api::read_platform(&platform(36)).unwrap();
    let (before, after) = (&old.types[CLASS], &new.types[CLASS]);

    // The two-argument constructor stays callable and is deprecated since 34.
    assert!(before.member(OLD).is_some());
    let kept = after.member(OLD).unwrap();
    assert_eq!(kept.kind, MemberKind::Constructor);
    assert_eq!(kept.since.as_deref(), Some("30"));
    assert_eq!(kept.deprecated_in.as_deref(), Some("34"));

    // A separate overload and a method arrived in 34. Neither exists in 33.
    for key in [WITH_DENSITY, DENSITY] {
        assert!(before.member(key).is_none(), "{key} must be absent in 33");
        let added = after.member(key).unwrap();
        assert_eq!(added.since.as_deref(), Some("34"), "{key}");
        assert_eq!(added.deprecated_in, None, "{key}");
    }
    assert_eq!(
        after
            .member("getBounds()Landroid/graphics/Rect;")
            .unwrap()
            .since
            .as_deref(),
        Some("30")
    );

    let diff = old.diff(&new);
    for key in [WITH_DENSITY, DENSITY] {
        assert!(
            diff.added_members
                .contains(&(CLASS.to_owned(), key.to_owned()))
        );
    }
    assert!(!diff.removed_members.iter().any(|(owner, _)| owner == CLASS));
}

#[test]
#[ignore = "needs Android SDK platform 36"]
fn the_same_input_lists_the_same_declarations() {
    let first = Api::read_platform(&platform(36)).unwrap();
    let second = Api::read_platform(&platform(36)).unwrap();
    assert!(first.types.len() > 4000);
    assert!(first.types.iter().eq(second.types.iter()));
    assert!(first.diff(&second).added_members.is_empty());
}

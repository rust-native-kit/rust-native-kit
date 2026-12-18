//! Image paths shared by the build tool and the UI. Neither side needs a
//! registry, a filesystem lookup in the render loop, or embedded image bytes.

pub const IMAGE_LIMIT: u64 = 16 << 20;
pub const FOLDER: &str = "rnkit-images";

// Windows device names remain reserved with an extension or a trailing
// space before the first dot. Reject them on all hosts, including CI.
fn device_name(segment: &str) -> bool {
    let stem = segment.split('.').next().unwrap_or_default().trim_end();
    if ["CON", "PRN", "AUX", "NUL", "CONIN$", "CONOUT$"]
        .iter()
        .any(|name| stem.eq_ignore_ascii_case(name))
    {
        return true;
    }
    if let Some((prefix, digit)) = stem.split_at_checked(3)
        && (prefix.eq_ignore_ascii_case("COM") || prefix.eq_ignore_ascii_case("LPT"))
    {
        return matches!(
            digit,
            "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "¹" | "²" | "³"
        );
    }
    false
}

/// Prefix of an image that belongs to a library package instead of the app.
/// `crate:<package>/assets/<path>` names `assets/<path>` inside that package.
pub const PACKAGE: &str = "crate:";

/// Split `crate:<package>/assets/<path>` into the package name and the path
/// inside that package.
pub fn package_image(source: &str) -> Option<(&str, &str)> {
    let rest = source.strip_prefix(PACKAGE)?;
    let (name, path) = rest.split_once('/')?;
    let valid = !name.is_empty()
        && name.len() <= 64
        && name.starts_with(|c: char| c.is_ascii_alphabetic())
        && name
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_'));
    (valid && path.starts_with("assets/")).then_some((name, path))
}

/// Return a portable bundle path for a logical path under the app's assets/,
/// or for `crate:<package>/assets/...` inside a library package.
/// The name, including case and Unicode spelling, is the lookup key. Short
/// ASCII names work on every host and keep web URLs independent of escaping.
/// The build rejects duplicate destinations, including any hash collision.
pub fn image_path(source: &str) -> Option<String> {
    let (key, path) = match package_image(source) {
        Some((_, inner)) => (source, inner.strip_prefix("assets/")?),
        None => {
            let path = source.strip_prefix("assets/")?;
            (path, path)
        }
    };
    for segment in path.split('/') {
        if segment.is_empty()
            || segment.starts_with('.')
            || segment.ends_with('.')
            || segment.trim() != segment
            || segment.contains(['\\', ':', '*', '?', '"', '<', '>', '|', '#', '%'])
            || segment.chars().any(char::is_control)
            || device_name(segment)
        {
            return None;
        }
    }
    let (_, ext) = path.rsplit_once('.')?;
    let ext = ext.to_ascii_lowercase();
    if !matches!(ext.as_str(), "png" | "jpg" | "jpeg" | "gif" | "webp") {
        return None;
    }
    // Stable FNV-1a for a resource name. Do not use Rust's randomized
    // HashMap state or rely on a toolchain's DefaultHasher implementation.
    let hash = key.bytes().fold(0xcbf29ce484222325u64, |v, b| {
        (v ^ u64::from(b)).wrapping_mul(0x100000001b3)
    });
    Some(format!("{FOLDER}/{hash:016x}.{ext}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn asset_names_are_stable_and_do_not_expose_local_names() {
        assert_eq!(
            image_path("assets/a.jpg").as_deref(),
            Some("rnkit-images/4c079bb53aa9b7c1.jpg")
        );
        let name = image_path("assets/가을/표지 사진.PNG").unwrap();
        assert!(name.is_ascii() && name.ends_with(".png"));
        assert_ne!(image_path("assets/b/a.jpg"), image_path("assets/a.jpg"));
        assert_ne!(image_path("assets/A.jpg"), image_path("assets/a.jpg"));
        for name in [
            "assets/com10.png",
            "assets/보관함/별.jpg",
            "assets/context.png",
        ] {
            assert!(image_path(name).is_some());
        }
        for ext in ["jpeg", "jpg", "PNG", "WeBP", "gif"] {
            assert!(image_path(&format!("assets/test.{ext}")).is_some());
        }
    }

    #[test]
    fn package_images_have_their_own_names() {
        let own = image_path("crate:cards/assets/star.png").unwrap();
        assert!(own.starts_with("rnkit-images/") && own.ends_with(".png"));
        assert_ne!(Some(own.clone()), image_path("assets/star.png"));
        assert_ne!(Some(own), image_path("crate:other/assets/star.png"));
        assert_eq!(
            package_image("crate:my_cards-2/assets/a/b.jpg"),
            Some(("my_cards-2", "assets/a/b.jpg"))
        );
        for bad in [
            "crate:/assets/a.png",
            "crate:cards/a.png",
            "crate:cards/assets/../a.png",
            "crate:ca rds/assets/a.png",
            "crate:1cards/assets/a.png",
            "crate:cards/assets/a.svg",
        ] {
            assert!(image_path(bad).is_none(), "{bad}");
        }
    }

    #[test]
    fn reject_paths_urls_and_ambiguous_names() {
        for bad in [
            "",
            "assets/",
            "./assets/a.png",
            "file:///assets/a.jpg",
            "assets/../other.png",
            "assets/foo//a.gif",
            "assets/./foo.png",
            "assets/.hidden.png",
            "assets/folder./a.jpg",
            "assets/ /a.jpg",
            "assets/a.png?i=.png",
            "assets/a%2f..jpg",
            "assets/a.png\n",
            "assets/a.exe",
            "assets/C:/a.png",
            "assets/foo\\b.png",
            "assets/name.png:other.jpg",
            "assets/a.png#fake.png",
            "assets/test.svg",
            "assets/NuL.PNG",
            "assets/con .photo.jpg",
            "assets/CONOUT$.png",
            "assets/lpT2/a.jpg",
            "assets/com¹.GIF",
        ] {
            assert!(image_path(bad).is_none(), "{bad}");
        }
    }
}

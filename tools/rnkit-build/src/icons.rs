use super::{Target, android};
use anyhow::{Context, Result, ensure};
use image::{DynamicImage, ImageFormat, ImageReader, imageops};
use std::{fs, io::Cursor, path::Path};

// The kit's own icon, for an app that sets no app.icon. iOS and Android clip
// the corners of the square drawing. Elsewhere the drawing rounds its own.
const ROUND: &[u8] = include_bytes!("../assets/icon.png");
const SQUARE: &[u8] = include_bytes!("../assets/icon-square.png");
const FAVICON: &[u8] = include_bytes!("../assets/favicon.png");
// Launchers show the middle 72 of 108 units. Fit the whole drawing in there and
// continue its background color to the edge.
const ADAPTIVE: &str = r##"<?xml version="1.0" encoding="utf-8"?>
<adaptive-icon xmlns:android="http://schemas.android.com/apk/res/android">
    <background><color android:color="#0B0D14"/></background>
    <foreground><inset android:drawable="@drawable/rnkit_icon_art" android:inset="16.67%"/></foreground>
</adaptive-icon>
"##;

pub(super) fn kit() -> Result<DynamicImage> {
    Ok(image::load_from_memory_with_format(
        ROUND,
        ImageFormat::Png,
    )?)
}

/// Whether a host without app.icon names an icon in its own files. The kit's
/// icon stays out of its way.
pub(super) fn host_has_own(host: &Path, target: Target) -> bool {
    let has = |file: &str, names: &[&str]| {
        fs::read_to_string(host.join(file))
            .is_ok_and(|text| names.iter().any(|name| text.contains(name)))
    };
    match target {
        Target::Ios => has(
            "App.xcodeproj/project.pbxproj",
            &["ASSETCATALOG_COMPILER_APPICON_NAME"],
        ),
        Target::Macos => has("Info.plist", &["CFBundleIcon"]),
        Target::Web => has(
            "index.html",
            &[
                r#"rel="icon""#,
                "rel='icon'",
                "rel=icon",
                r#"rel="shortcut icon""#,
            ],
        ),
        Target::Android => android::names_icon(host),
        // The generated project file picks up rnkit.ico when it exists.
        Target::Windows => fs::read_to_string(host.join("App.csproj"))
            .is_ok_and(|text| !text.contains("rnkit.ico")),
    }
}

pub(super) fn load(path: &Path) -> Result<DynamicImage> {
    let read = || -> Result<DynamicImage> {
        let reader = ImageReader::open(path)?.with_guessed_format()?;
        ensure!(reader.format() == Some(ImageFormat::Png), "expected PNG");
        let (w, h) = reader.into_dimensions()?;
        ensure!(
            w == h && (1..=4096).contains(&w),
            "expected square PNG up to 4096 px"
        );
        Ok(ImageReader::open(path)?.with_guessed_format()?.decode()?)
    };
    read().with_context(|| format!("app.icon {}", path.display()))
}

pub(super) fn png(image: &DynamicImage, size: u32, opaque: bool) -> Result<Vec<u8>> {
    let mut out = Cursor::new(Vec::new());
    let thumb = image.resize_exact(size, size, imageops::FilterType::Lanczos3);
    if opaque {
        thumb.to_rgb8().write_to(&mut out, ImageFormat::Png)?;
    } else {
        thumb.to_rgba8().write_to(&mut out, ImageFormat::Png)?;
    }
    Ok(out.into_inner())
}

// Keep icons outside the app executable where supported. All conversion
// takes place on the build machine, with no target-side image dependency.
pub(super) fn render(image: &DynamicImage, target: Target) -> Result<(&'static str, Vec<u8>)> {
    Ok(match target {
        Target::Ios => (
            "App.xcassets/AppIcon.appiconset/AppIcon.png",
            png(image, 1024, true)?,
        ),
        Target::Android => ("res/mipmap-xxxhdpi/rnkit_icon.png", png(image, 192, false)?),
        Target::Web => ("rnkit-icon.png", png(image, 512, false)?),
        Target::Windows => {
            // A single 256 px PNG frame. ICO encodes dimension 256 as zero.
            let icon = png(image, 256, false)?;
            let mut out = vec![0, 0, 1, 0, 1, 0, 0, 0, 0, 0, 1, 0, 32, 0];
            out.extend((icon.len() as u32).to_le_bytes());
            out.extend(22u32.to_le_bytes());
            out.extend(icon);
            ("rnkit.ico", out)
        }
        Target::Macos => {
            let mut bytes = b"icns\0\0\0\0".to_vec();
            // Include the Retina slots too. Equal-sized entries can reuse the
            // encoded PNG even when AppKit picks a different logical size.
            for (size, tags) in [
                (16, [b"icp4"].as_slice()),
                (32, &[b"icp5", b"ic11"]),
                (64, &[b"ic12"]),
                (128, &[b"ic07"]),
                (256, &[b"ic08", b"ic13"]),
                (512, &[b"ic09", b"ic14"]),
                (1024, &[b"ic10"]),
            ] {
                let data = png(image, size, false)?;
                for &tag in tags {
                    bytes.extend(tag);
                    bytes.extend(((8 + data.len()) as u32).to_be_bytes());
                    bytes.extend(&data);
                }
            }
            let len = (bytes.len() as u32).to_be_bytes();
            bytes[4..8].copy_from_slice(&len);
            ("rnkit.icns", bytes)
        }
    })
}

/// Files for the kit's own icon.
pub(super) fn render_kit(target: Target) -> Result<Vec<(&'static str, Vec<u8>)>> {
    Ok(match target {
        // Already the size and opacity that the asset catalog needs.
        Target::Ios => vec![(
            "App.xcassets/AppIcon.appiconset/AppIcon.png",
            SQUARE.to_vec(),
        )],
        Target::Android => {
            let art = image::load_from_memory_with_format(SQUARE, ImageFormat::Png)?;
            vec![
                ("res/mipmap-anydpi-v26/rnkit_icon.xml", ADAPTIVE.into()),
                (
                    "res/drawable-xxxhdpi/rnkit_icon_art.png",
                    png(&art, 288, true)?,
                ),
            ]
        }
        Target::Web => vec![
            render(&kit()?, target)?,
            ("rnkit-favicon.png", FAVICON.to_vec()),
        ],
        Target::Windows => vec![render(&kit()?, target)?],
        Target::Macos => {
            // App icons on macOS keep a 100 px margin on a 1024 px canvas.
            let mut canvas = image::RgbaImage::new(1024, 1024);
            let icon = kit()?.resize_exact(824, 824, imageops::FilterType::Lanczos3);
            imageops::replace(&mut canvas, &icon.to_rgba8(), 100, 100);
            vec![render(&canvas.into(), target)?]
        }
    })
}

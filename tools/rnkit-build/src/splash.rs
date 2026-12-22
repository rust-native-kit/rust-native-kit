//! The first screen while the app starts. iOS and Android show it before any
//! code of the app runs, so it exists only as resources of the host.
use crate::{Config, Project, Target, icons};
use anyhow::{Context, Result, ensure};
use image::{DynamicImage, ImageFormat, imageops};
use serde::{Deserialize, Serialize};
use std::{io::Cursor, path::Path, path::PathBuf};

/// One color, or one for each appearance of the system.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(untagged)]
pub enum Background {
    Same(String),
    Each { light: String, dark: String },
}
impl Background {
    pub(crate) fn light(&self) -> &str {
        match self {
            Self::Same(color) | Self::Each { light: color, .. } => color,
        }
    }
    pub(crate) fn dark(&self) -> &str {
        match self {
            Self::Same(color) | Self::Each { dark: color, .. } => color,
        }
    }
}

fn default_size() -> u16 {
    160
}
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Splash {
    pub background: Background,
    /// A PNG in the middle of the screen.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image: Option<PathBuf>,
    /// The same picture for the dark appearance.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image_dark: Option<PathBuf>,
    /// The longer side of the picture in points.
    #[serde(default = "default_size")]
    pub size: u16,
}

/// The Android icon in layers, which a launcher cuts to its own shape.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct AdaptiveIcon {
    /// A square PNG of the whole layer. A launcher always shows its middle
    /// two thirds.
    pub foreground: PathBuf,
    /// A color such as `#2F55E6`, or a square PNG.
    pub background: String,
    /// One color with transparency, for themed icons and notifications.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub monochrome: Option<PathBuf>,
}

#[derive(Default)]
pub(crate) struct Pictures {
    image: Option<DynamicImage>,
    dark: Option<DynamicImage>,
    foreground: Option<DynamicImage>,
    background: Option<DynamicImage>,
    monochrome: Option<DynamicImage>,
}

pub(crate) fn color(text: &str) -> bool {
    text.strip_prefix('#')
        .is_some_and(|hex| hex.len() == 6 && hex.bytes().all(|b| b.is_ascii_hexdigit()))
}
fn picture(path: &Path, name: &str) -> Result<DynamicImage> {
    let read = || -> Result<DynamicImage> {
        let image = image::load_from_memory_with_format(&std::fs::read(path)?, ImageFormat::Png)
            .context("expected PNG")?;
        ensure!(
            image.width().max(image.height()) <= 4096,
            "expected a PNG up to 4096 px"
        );
        Ok(image)
    };
    read().with_context(|| format!("{name} {}", path.display()))
}

impl Pictures {
    pub(crate) fn read(root: &Path, config: &Config) -> Result<Self> {
        let mut all = Self::default();
        if let Some(splash) = &config.splash {
            for color_text in [splash.background.light(), splash.background.dark()] {
                ensure!(
                    color(color_text),
                    "invalid splash.background {color_text:?}. Use a color such as \"#2F55E6\""
                );
            }
            ensure!(
                (16..=400).contains(&splash.size),
                "splash.size must be between 16 and 400"
            );
            ensure!(
                splash.image.is_some() || splash.image_dark.is_none(),
                "splash.image_dark needs splash.image"
            );
            let load = |path: &Option<PathBuf>, name| {
                path.as_ref()
                    .map(|path| picture(&root.join(path), name))
                    .transpose()
            };
            all.image = load(&splash.image, "splash.image")?;
            all.dark = load(&splash.image_dark, "splash.image_dark")?;
        }
        if let Some(icon) = &config.android.icon {
            let load = |path: &Path, name: &str| {
                icons::load(&root.join(path)).with_context(|| format!("android.icon.{name}"))
            };
            all.foreground = Some(load(&icon.foreground, "foreground")?);
            if !icon.background.starts_with('#') {
                all.background = Some(load(Path::new(&icon.background), "background")?);
            } else {
                ensure!(
                    color(&icon.background),
                    "invalid android.icon.background {:?}. Use a color such as \"#2F55E6\" or a PNG",
                    icon.background
                );
            }
            all.monochrome = icon
                .monochrome
                .as_ref()
                .map(|path| load(path, "monochrome"))
                .transpose()?;
        }
        Ok(all)
    }
}

/// Fit the longer side, on a transparent canvas when it has to be larger.
fn png(image: &DynamicImage, side: u32, canvas: Option<u32>) -> Result<Vec<u8>> {
    let small = image
        .resize(side, side, imageops::FilterType::Lanczos3)
        .to_rgba8();
    let mut out = Cursor::new(Vec::new());
    if let Some(canvas) = canvas {
        let mut whole = image::RgbaImage::new(canvas, canvas);
        let (x, y) = ((canvas - small.width()) / 2, (canvas - small.height()) / 2);
        imageops::replace(&mut whole, &small, x.into(), y.into());
        whole.write_to(&mut out, ImageFormat::Png)?;
    } else {
        small.write_to(&mut out, ImageFormat::Png)?;
    }
    Ok(out.into_inner())
}

type Files = Vec<(&'static str, Vec<u8>)>;

/// Every file that this module can write, so that a build without the setting
/// removes those of the build before it.
pub(crate) const ANDROID: &[&str] = &[
    "res/values/rnkit_splash.xml",
    "res/values-night/rnkit_splash.xml",
    "res/values-v31/rnkit_splash.xml",
    "res/drawable/rnkit_splash.xml",
    "res/drawable-xxxhdpi/rnkit_splash_mark.png",
    "res/drawable-xxxhdpi/rnkit_splash_icon.png",
    "res/drawable-night-xxxhdpi/rnkit_splash_mark.png",
    "res/drawable-night-xxxhdpi/rnkit_splash_icon.png",
    "res/mipmap-anydpi-v26/rnkit_icon.xml",
    "res/drawable-xxxhdpi/rnkit_icon_front.png",
    "res/drawable-xxxhdpi/rnkit_icon_back.png",
    "res/drawable-xxxhdpi/rnkit_icon_mono.png",
    "res/drawable-xxxhdpi/rnkit_notification.png",
];
pub(crate) const IOS: &[&str] = &[
    "App.xcassets/RnkitSplash.colorset/Contents.json",
    "App.xcassets/RnkitMark.imageset/Contents.json",
    "App.xcassets/RnkitMark.imageset/mark@1x.png",
    "App.xcassets/RnkitMark.imageset/mark@2x.png",
    "App.xcassets/RnkitMark.imageset/mark@3x.png",
    "App.xcassets/RnkitMark.imageset/dark@1x.png",
    "App.xcassets/RnkitMark.imageset/dark@2x.png",
    "App.xcassets/RnkitMark.imageset/dark@3x.png",
];
pub(crate) const WEB: &[&str] = &["rnkit-splash.png", "rnkit-splash-dark.png"];

const AUTHOR: &str = r#""info":{"author":"rnkit","version":1}"#;

fn components(color: &str) -> String {
    let part = |at: usize| format!("0x{}", color[at..at + 2].to_ascii_uppercase());
    format!(
        r#"{{"color-space":"srgb","components":{{"red":"{}","green":"{}","blue":"{}","alpha":"1.000"}}}}"#,
        part(1),
        part(3),
        part(5)
    )
}

fn ios(splash: &Splash, pictures: &Pictures) -> Result<Files> {
    const DARK: &str = r#""appearances":[{"appearance":"luminosity","value":"dark"}],"#;
    let mut files: Files = vec![(
        IOS[0],
        format!(
            r#"{{{AUTHOR},"colors":[{{"idiom":"universal","color":{}}},{{{DARK}"idiom":"universal","color":{}}}]}}"#,
            components(splash.background.light()),
            components(splash.background.dark())
        )
        .into_bytes(),
    )];
    let Some(image) = &pictures.image else {
        return Ok(files);
    };
    let size = u32::from(splash.size);
    let mut entries = Vec::new();
    for scale in 1..=3_usize {
        files.push((IOS[1 + scale], png(image, size * scale as u32, None)?));
        entries.push(format!(
            r#"{{"filename":"mark@{scale}x.png","idiom":"universal","scale":"{scale}x"}}"#
        ));
        if let Some(dark) = &pictures.dark {
            files.push((IOS[4 + scale], png(dark, size * scale as u32, None)?));
            entries.push(format!(
                r#"{{{DARK}"filename":"dark@{scale}x.png","idiom":"universal","scale":"{scale}x"}}"#
            ));
        }
    }
    files.push((
        IOS[1],
        format!(r#"{{{AUTHOR},"images":[{}]}}"#, entries.join(",")).into_bytes(),
    ));
    Ok(files)
}

fn android(splash: &Splash, pictures: &Pictures, theme: &str) -> Result<Files> {
    let mark = pictures.image.is_some();
    let colors = |color: &str| {
        format!(r#"<resources><color name="rnkit_splash_background">{color}</color></resources>"#)
    };
    let theme = crate::emit::escape(theme);
    let mut files: Files = vec![
        (
            ANDROID[0],
            format!(
                r#"<resources>
    <color name="rnkit_splash_background">{}</color>
    <style name="RnkitSplashTheme" parent="{theme}">
        <item name="android:windowBackground">@drawable/rnkit_splash</item>
    </style>
</resources>"#,
                splash.background.light()
            )
            .into(),
        ),
        (ANDROID[1], colors(splash.background.dark()).into()),
        // Android 12 and later draw this screen themselves.
        (
            ANDROID[2],
            format!(
                r#"<resources>
    <style name="RnkitSplashTheme" parent="{theme}">
        <item name="android:windowSplashScreenBackground">@color/rnkit_splash_background</item>
        <item name="android:windowSplashScreenAnimatedIcon">{}</item>
    </style>
</resources>"#,
                if mark {
                    "@drawable/rnkit_splash_icon"
                } else {
                    "@android:color/transparent"
                }
            )
            .into(),
        ),
        (
            ANDROID[3],
            format!(
                r#"<layer-list xmlns:android="http://schemas.android.com/apk/res/android">
    <item><color android:color="@color/rnkit_splash_background"/></item>
{}</layer-list>"#,
                if mark {
                    "    <item><bitmap android:src=\"@drawable/rnkit_splash_mark\" android:gravity=\"center\"/></item>\n"
                } else {
                    ""
                }
            )
            .into(),
        ),
    ];
    for (image, first) in [(&pictures.image, 4), (&pictures.dark, 6)] {
        let Some(image) = image else { continue };
        let size = u32::from(splash.size);
        files.push((ANDROID[first], png(image, size * 4, None)?));
        // The system cuts a circle of 192 dp out of a canvas of 288 dp. Keep
        // the corners of the picture inside.
        let (w, h) = (f64::from(image.width()), f64::from(image.height()));
        let corner = w.hypot(h) / w.max(h);
        let fits = (192.0 / corner).floor() as u32;
        files.push((
            ANDROID[first + 1],
            png(image, size.min(fits) * 4, Some(288 * 4))?,
        ));
    }
    Ok(files)
}

fn layers(icon: &AdaptiveIcon, pictures: &Pictures) -> Result<Files> {
    // 108 dp at the density of the largest phones.
    const LAYER: u32 = 432;
    let mut files: Files = Vec::new();
    let background = if let Some(image) = &pictures.background {
        files.push((ANDROID[10], icons::png(image, LAYER, false)?));
        r#"<background android:drawable="@drawable/rnkit_icon_back"/>"#.to_owned()
    } else {
        format!(
            r#"<background><color android:color="{}"/></background>"#,
            icon.background
        )
    };
    let front = pictures.foreground.as_ref().context("missing icon layer")?;
    files.push((ANDROID[9], icons::png(front, LAYER, false)?));
    let mut mono = "";
    if let Some(image) = &pictures.monochrome {
        files.push((ANDROID[11], icons::png(image, LAYER, false)?));
        // The status bar shows 24 dp without the margin of a launcher icon.
        let edge = image.width() / 6;
        let middle = image.crop_imm(
            edge,
            edge,
            image.width() - 2 * edge,
            image.width() - 2 * edge,
        );
        files.push((ANDROID[12], icons::png(&middle, 96, false)?));
        mono = "\n    <monochrome android:drawable=\"@drawable/rnkit_icon_mono\"/>";
    }
    files.push((
        ANDROID[8],
        format!(
            r#"<?xml version="1.0" encoding="utf-8"?>
<adaptive-icon xmlns:android="http://schemas.android.com/apk/res/android">
    {background}
    <foreground android:drawable="@drawable/rnkit_icon_front"/>{mono}
</adaptive-icon>
"#
        )
        .into_bytes(),
    ));
    Ok(files)
}

impl Project {
    /// The files of the start screen and of a layered icon.
    pub(crate) fn pictures(&self, target: Target) -> Result<Files> {
        let mut files = Files::new();
        if let Some(splash) = &self.config.splash {
            files.extend(match target {
                Target::Ios => ios(splash, &self.pictures)?,
                Target::Android => {
                    let theme = crate::android::theme(self)?;
                    android(splash, &self.pictures, &theme)?
                }
                Target::Web => {
                    let side = u32::from(splash.size) * 3;
                    let mut all = Files::new();
                    for (name, image) in WEB.iter().zip([&self.pictures.image, &self.pictures.dark])
                    {
                        if let Some(image) = image {
                            all.push((*name, png(image, side, None)?));
                        }
                    }
                    all
                }
                // Neither opens a window before the app has its first frame.
                Target::Macos | Target::Windows => Files::new(),
            });
        }
        if target == Target::Android
            && let Some(icon) = &self.config.android.icon
        {
            files.extend(layers(icon, &self.pictures)?);
        }
        Ok(files)
    }

    /// What the page shows until the app has put its first view there.
    pub(crate) fn web_splash(&self) -> Option<String> {
        let splash = self.config.splash.as_ref()?;
        let rule = |color: &str, image: Option<&str>| {
            let picture = image.map_or_else(String::new, |file| {
                format!(
                    "url(\"./{file}\") center / {}px {}px no-repeat ",
                    self.splash_side(splash.size).0,
                    self.splash_side(splash.size).1
                )
            });
            format!(":root:has(#app:empty) {{ background: {picture}{color}; min-height: 100%; }}")
        };
        let light = self.pictures.image.as_ref().map(|_| WEB[0]);
        let dark = self.pictures.dark.as_ref().map(|_| WEB[1]).or(light);
        Some(format!(
            "<style>\n    {}\n    @media (prefers-color-scheme: dark) {{ {} }}\n  </style>",
            rule(splash.background.light(), light),
            rule(splash.background.dark(), dark)
        ))
    }
    fn splash_side(&self, size: u16) -> (u32, u32) {
        let size = u32::from(size);
        self.pictures.image.as_ref().map_or((size, size), |image| {
            let longest = image.width().max(image.height());
            (
                size * image.width() / longest,
                size * image.height() / longest,
            )
        })
    }
}

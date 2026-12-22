use super::{Project, Target, android, icons, permissions};
use anyhow::{Context, Result, ensure};
use std::{fs, path::Path};

pub(super) fn escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

fn plist(project: &Project, target: Target) -> Result<String> {
    let app = &project.config.app;
    let name = escape(&app.display_name);
    let mut body = format!("<key>CFBundleDisplayName</key><string>{name}</string>");
    if let Some(first) = project.config.app.languages.first() {
        let all: String = project
            .config
            .app
            .languages
            .iter()
            .map(|tag| format!("<string>{}</string>", escape(tag)))
            .collect();
        body.push_str(&format!(
            "<key>CFBundleDevelopmentRegion</key><string>{}</string><key>CFBundleLocalizations</key><array>{all}</array>",
            escape(first)
        ));
    }
    if target == Target::Macos {
        // iOS takes both from build settings, through the Info.plist that
        // Xcode writes.
        if let Some(id) = project.config.id(target) {
            body.push_str(&format!(
                "<key>CFBundleIdentifier</key><string>{id}</string>"
            ));
        }
        if let Some(build) = app.build {
            body.push_str(&format!(
                "<key>CFBundleShortVersionString</key><string>{}</string><key>CFBundleVersion</key><string>{build}</string>",
                project.plain_version()
            ));
        }
    }
    if target == Target::Ios
        && let Some(splash) = &project.config.splash
    {
        let mark = if splash.image.is_some() {
            "<key>UIImageName</key><string>RnkitMark</string>"
        } else {
            ""
        };
        body.push_str(&format!(
            "<key>UILaunchScreen</key><dict><key>UIColorName</key><string>RnkitSplash</string>{mark}</dict>"
        ));
    }
    for (key, message) in &app.usage {
        body.push_str(&format!(
            "<key>{key}</key><string>{}</string>",
            escape(message)
        ));
    }
    if target == Target::Ios && project.config.ios.high_refresh_rate {
        body.push_str("<key>CADisableMinimumFrameDurationOnPhone</key><true/>");
    }
    if target == Target::Macos {
        body.push_str(&format!("<key>CFBundleName</key><string>{name}</string>"));
        if project.adds_icon(target) {
            body.push_str("<key>CFBundleIconFile</key><string>rnkit.icns</string>");
        }
    }
    if !app.schemes.is_empty() {
        body.push_str(
            "<key>CFBundleURLTypes</key><array><dict><key>CFBundleURLSchemes</key><array>",
        );
        for scheme in &app.schemes {
            body.push_str(&format!("<string>{scheme}</string>"));
        }
        body.push_str("</array></dict></array>");
    }
    let own = match target {
        Target::Ios => &project.config.ios.plist,
        _ => &project.config.macos.plist,
    };
    for key in own.keys() {
        ensure!(
            !body.contains(&format!("<key>{}</key>", escape(key))),
            "{key} already comes from another setting in Cargo.toml"
        );
    }
    body.push_str(&permissions::entries(
        own.iter().map(|(key, value)| (key.as_str(), value)),
    ));
    Ok(permissions::document(&body))
}
/// Tell an Apple app where its own fonts are, after `emit` wrote the entries
/// of the app. iOS takes each file, and a Mac app the folder in its resources.
pub(super) fn apple_fonts(generated: &Path, target: Target, fonts: &[String]) -> Result<()> {
    if fonts.is_empty() {
        return Ok(());
    }
    let entry = if target == Target::Ios {
        let files: String = fonts
            .iter()
            .map(|file| format!("<string>{}</string>", escape(file)))
            .collect();
        format!("<key>UIAppFonts</key><array>{files}</array>")
    } else {
        format!(
            "<key>ATSApplicationFontsPath</key><string>{}</string>",
            rnkit_asset::FONT_FOLDER
        )
    };
    let path = generated.join("Info.plist");
    let text = fs::read_to_string(&path)?;
    ensure!(
        !text.contains("<key>UIAppFonts</key>")
            && !text.contains("<key>ATSApplicationFontsPath</key>"),
        "the fonts of the app come from `fonts` in Cargo.toml, not from the plist table"
    );
    let end = text.rfind("</dict>").context("unexpected Info.plist")?;
    fs::write(path, format!("{}{entry}{}", &text[..end], &text[end..]))?;
    Ok(())
}
impl Project {
    /// Capabilities from every setting that needs one.
    pub(super) fn capabilities(&self, target: Target) -> crate::Table {
        if target != Target::Ios {
            return self.config.macos.entitlements.clone();
        }
        let mut all = self.config.ios.entitlements.clone();
        if self.uses_push() {
            all.entry(crate::push::IOS.into())
                .or_insert_with(|| "development".into());
        }
        let domains = &self.config.app.domains;
        if !domains.is_empty() {
            let links = domains
                .iter()
                .map(|domain| toml::Value::String(format!("applinks:{domain}")))
                .collect();
            all.insert(
                "com.apple.developer.associated-domains".into(),
                toml::Value::Array(links),
            );
        }
        all
    }
}
/// Xcode and codesign read this. An app without capabilities has an empty one.
fn entitlements(table: &crate::Table) -> String {
    permissions::document(&permissions::entries(
        table.iter().map(|(key, value)| (key.as_str(), value)),
    ))
}

pub(super) fn web_page(project: &Project) -> Result<String> {
    let template = project.root.join("hosts/web/index.html");
    let html = fs::read_to_string(&template).with_context(|| template.display().to_string())?;
    let marker = "<!-- rnkit:head -->";
    ensure!(
        html.matches(marker).count() == 1,
        "{} needs exactly one {marker}",
        template.display()
    );
    let name = escape(&project.config.app.display_name);
    let mut head = format!(
        r#"<title>{name}</title>
  <link rel="manifest" href="./app.webmanifest">"#
    );
    if project.adds_icon(Target::Web) {
        // The kit's drawing has a bolder version for the size of a tab.
        let file = project
            .icon
            .as_ref()
            .map_or("rnkit-favicon.png", |_| "rnkit-icon.png");
        head.push_str(&format!("\n  <link rel=\"icon\" href=\"./{file}\">"));
    }
    if let Some(style) = project.web_splash() {
        head.push_str("\n  ");
        head.push_str(&style);
    }
    if let Some(web) = &project.config.web {
        let has_base = html
            .to_ascii_lowercase()
            .match_indices("<base")
            .any(|(i, _)| {
                html.as_bytes()
                    .get(i + 5)
                    .is_some_and(|c| c.is_ascii_whitespace() || *c == b'>')
            });
        ensure!(
            !has_base,
            "set a single web base in Cargo.toml or the HTML template"
        );
        head.insert_str(
            0,
            &format!("<base href=\"{}\">\n  ", escape(&web.base_path)),
        );
    }
    Ok(html.replace(marker, &head))
}

impl Project {
    /// The host provides a dedicated directory under its build output.
    /// Do not overwrite existing host resources or change unchanged mtimes.
    pub fn emit(&self, target: Target, dir: &Path) -> Result<()> {
        self.validate(target)?;
        let app = &self.config.app;
        let adds_icon = self.adds_icon(target);
        let mut files: Vec<(&str, Vec<u8>)> = Vec::new();
        let mut text = |file: &'static str, s: String| files.push((file, s.into_bytes()));
        match target {
            Target::Ios | Target::Macos => {
                text("Info.plist", plist(self, target)?);
                text("App.entitlements", entitlements(&self.capabilities(target)));
                if target == Target::Ios {
                    text("PrivacyInfo.xcprivacy", self.privacy());
                }
                if target == Target::Ios && (adds_icon || self.config.splash.is_some()) {
                    text(
                        "App.xcassets/Contents.json",
                        r#"{"info":{"author":"rnkit","version":1}}"#.into(),
                    );
                }
                if adds_icon && target == Target::Ios {
                    text("App.xcassets/AppIcon.appiconset/Contents.json",r#"{"info":{"author":"rnkit","version":1},"images":[{"filename":"AppIcon.png","idiom":"universal","platform":"ios","size":"1024x1024"}]}"#.into());
                }
            }
            Target::Android => {
                text("AndroidManifest.xml", android::manifest(self)?);
                text(
                    "res/values/rnkit.xml",
                    android::strings(&app.display_name).replace(
                        "</resources>",
                        &format!("{}</resources>", self.google_strings()?),
                    ),
                );
                if !app.languages.is_empty() {
                    let all: String = app
                        .languages
                        .iter()
                        .map(|tag| format!("<locale android:name=\"{}\"/>", escape(tag)))
                        .collect();
                    text(
                        "res/xml/rnkit_languages.xml",
                        format!(
                            "<locale-config xmlns:android=\"http://schemas.android.com/apk/res/android\">{all}</locale-config>"
                        ),
                    );
                }
            }
            Target::Web => {
                let mut manifest = serde_json::json!({"name":app.display_name,"short_name":app.display_name,"start_url":"./"});
                if adds_icon {
                    manifest["icons"] = serde_json::json!([{"src":"./rnkit-icon.png","sizes":"512x512","type":"image/png"}]);
                }
                if let Some(splash) = &self.config.splash {
                    manifest["background_color"] = splash.background.light().into();
                    manifest["display"] = "standalone".into();
                }
                text("app.webmanifest", serde_json::to_string_pretty(&manifest)?);
                text("index.html", web_page(self)?);
                text("rnkit-worker.js", include_str!("worker.js").into());
            }
            Target::Windows => {
                // An unpackaged app does not own protocol associations on this computer.
                let name = serde_json::to_string(&app.display_name)?
                    .replace('\u{2028}', "\\u2028")
                    .replace('\u{2029}', "\\u2029")
                    .replace('\u{85}', "\\u0085");
                // The host lets a link through by its scheme, and the app
                // looks at the domain.
                let web = (!app.domains.is_empty()).then_some("https");
                let schemes = app
                    .schemes
                    .iter()
                    .map(String::as_str)
                    .chain(web)
                    .map(|s| format!("\"{s}\""))
                    .collect::<Vec<_>>()
                    .join(", ");
                let window = self.config.window.unwrap_or_default();
                let (w, h) = window.size.unwrap_or_default();
                let (min_w, min_h) = window.min_size.unwrap_or_default();
                let (max_w, max_h) = window.max_size.unwrap_or_default();
                let resizable = window.resizable;
                text(
                    "RnkitApp.g.cs",
                    format!(
                        r#"// <auto-generated/>
namespace RustNativeKit;
internal static class RnkitApp {{
    internal const string DisplayName = {name};
    internal static readonly string[] Schemes = new string[] {{ {schemes} }};
    internal static readonly bool HasIcon = {};
    internal const ushort WindowWidth = {w}, WindowHeight = {h};
    internal const ushort MinWidth = {min_w}, MinHeight = {min_h};
    internal const ushort MaxWidth = {max_w}, MaxHeight = {max_h};
    internal const bool Resizable = {resizable};
}}
"#,
                        adds_icon
                    ),
                );
            }
        }
        if target == Target::Android && self.config.android.icon.is_some() {
            // Its layers follow below.
        } else if let Some(icon) = &self.icon {
            files.push(icons::render(icon, target)?);
        } else if adds_icon {
            files.extend(icons::render_kit(target)?);
        }
        files.extend(self.pictures(target)?);
        write_outputs(dir, target, &files)
    }
}

pub(super) fn write_outputs(dir: &Path, target: Target, files: &[(&str, Vec<u8>)]) -> Result<()> {
    fs::create_dir_all(dir).with_context(|| dir.display().to_string())?;
    let marker = dir.join(".rnkit-generated");
    if marker.exists() {
        ensure!(
            fs::read_to_string(&marker)? == target.name(),
            "{} belongs to another target",
            dir.display()
        );
    } else {
        ensure!(
            fs::read_dir(dir)?.next().is_none(),
            "{} is not an empty RNKit build directory",
            dir.display()
        );
        fs::write(&marker, target.name())?;
    }
    for (name, bytes) in files {
        let path = dir.join(name);
        if fs::read(&path).is_ok_and(|old| old == *bytes) {
            continue;
        }
        fs::create_dir_all(path.parent().unwrap())?;
        fs::write(&path, bytes).with_context(|| path.display().to_string())?;
    }
    // Remove only optional resources previously generated for this host.
    let optional: &[&str] = match target {
        Target::Windows => &["rnkit.ico"],
        Target::Macos => &["rnkit.icns"],
        Target::Web => &["rnkit-icon.png", "rnkit-favicon.png"],
        Target::Android => &[
            "res/mipmap-xxxhdpi/rnkit_icon.png",
            "res/mipmap-anydpi-v26/rnkit_icon.xml",
            "res/drawable-xxxhdpi/rnkit_icon_art.png",
        ],
        Target::Ios => &[
            "App.xcassets/AppIcon.appiconset/AppIcon.png",
            "App.xcassets/AppIcon.appiconset/Contents.json",
            "App.xcassets/Contents.json",
        ],
    };
    let pictures = match target {
        Target::Android => crate::splash::ANDROID,
        Target::Ios => crate::splash::IOS,
        Target::Web => crate::splash::WEB,
        Target::Macos | Target::Windows => &[],
    };
    for &name in optional.iter().chain(pictures) {
        let path = dir.join(name);
        if !files.iter().any(|(n, _)| *n == name) && path.is_file() {
            fs::remove_file(path)?;
        }
    }
    Ok(())
}

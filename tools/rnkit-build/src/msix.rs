//! Windows owns package identity, version, capabilities and any additional
//! extensions. Only the display name, protocol entries and icons come from RNKit.
use crate::{App, Project, Target, emit, icons};
use anyhow::{Context, Result, ensure};
use std::{fs, path::Path};

pub(super) fn preview_identity(name: &str) -> String {
    // Scaffold names are ASCII. Distinguish foo_bar from foo-bar. Identity
    // names are limited to 50 characters including our development prefix.
    let id = format!("RNKit.{}", name.to_ascii_lowercase().replace('_', "."));
    if id.len() <= 50 {
        return id;
    }
    // FNV-1a is just a stable suffix for long development names.
    let hash = id.bytes().fold(0xcbf29ce484222325_u64, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x100000001b3)
    });
    format!("{}-{hash:016x}", &id[..33])
}

fn render(template: &str, app: &App, identity: &[(&str, String)]) -> Result<String> {
    let xml = roxmltree::Document::parse(template)?;
    let mut markers = xml.descendants().filter(|node| {
        node.is_comment() && node.text().is_some_and(|s| s.trim() == "rnkit:protocols")
    });
    let marker = markers.next().context("missing <!-- rnkit:protocols -->")?;
    let extensions = marker
        .parent_element()
        .filter(|n| n.tag_name().name() == "Extensions")
        .context("place <!-- rnkit:protocols --> inside application Extensions")?;
    ensure!(markers.next().is_none(), "duplicate rnkit:protocols marker");
    let mut manifest = template.to_owned();
    if app.schemes.is_empty()
        && app.domains.is_empty()
        && !extensions.children().any(|n| n.is_element())
    {
        // Empty Extensions is invalid. Preserve any app-specific siblings.
        manifest.replace_range(extensions.range(), "");
    } else {
        let handlers = app.schemes.iter().map(|scheme| {
            format!(r#"<uap:Extension Category="windows.protocol"><uap:Protocol Name="{}" /></uap:Extension>"#, emit::escape(scheme))
        }).chain((!app.domains.is_empty()).then(|| {
            let hosts: String = app.domains.iter().map(|domain| {
                format!(r#"<uap3:Host Name="{}" />"#, emit::escape(domain))
            }).collect();
            format!(r#"<uap3:Extension xmlns:uap3="http://schemas.microsoft.com/appx/manifest/uap/windows10/3" Category="windows.appUriHandler"><uap3:AppUriHandler>{hosts}</uap3:AppUriHandler></uap3:Extension>"#)
        })).collect::<Vec<_>>().join("\n        ");
        manifest.replace_range(marker.range(), &handlers);
    }
    let manifest = manifest.replace("__RNKIT_DISPLAY_NAME__", &emit::escape(&app.display_name));
    replace(manifest, identity)
}

/// Cargo.toml decides these values of the host's template. Everything around
/// them stays as the person wrote it.
fn replace(mut manifest: String, values: &[(&str, String)]) -> Result<String> {
    for (name, value) in values {
        let xml = roxmltree::Document::parse(&manifest)?;
        let range = if *name == "PublisherDisplayName" {
            let node = xml
                .descendants()
                .find(|n| n.tag_name().name() == *name)
                .and_then(|n| n.first_child())
                .context("missing PublisherDisplayName")?;
            node.range()
        } else {
            xml.descendants()
                .find(|n| n.tag_name().name() == "Identity")
                .and_then(|n| n.attribute_node(*name))
                .with_context(|| format!("missing {name} of Identity"))?
                .range_value()
        };
        manifest.replace_range(range, &emit::escape(value));
    }
    Ok(manifest)
}

/// Windows lists a packaged app under its privacy settings by these entries.
/// The schema wants them after all other capabilities.
fn allow(mut manifest: String, devices: &[&str]) -> Result<String> {
    let xml = roxmltree::Document::parse(&manifest)?;
    let Some(all) = xml
        .descendants()
        .find(|n| n.tag_name().name() == "Capabilities")
    else {
        return Ok(manifest);
    };
    let known = |device: &str| {
        all.children().any(|n| {
            n.tag_name().name() == "DeviceCapability" && n.attribute("Name") == Some(device)
        })
    };
    let added: String = devices
        .iter()
        .filter(|device| !known(device))
        .map(|device| format!("  <DeviceCapability Name=\"{device}\" />\n  "))
        .collect();
    let end = manifest[..all.range().end].rfind("</");
    if let Some(end) = end.filter(|end| *end > all.range().start) {
        manifest.insert_str(end, &added);
    }
    Ok(manifest)
}

fn identity(project: &Project) -> Vec<(&'static str, String)> {
    let windows = &project.config.windows;
    let mut all = Vec::new();
    if let Some(id) = project.config.id(Target::Windows) {
        all.push(("Name", id.to_owned()));
    }
    if let Some(publisher) = &windows.publisher {
        all.push(("Publisher", publisher.clone()));
    }
    if let Some(name) = &windows.publisher_name {
        all.push(("PublisherDisplayName", name.clone()));
    }
    if project.config.app.build.is_some() {
        // The Store keeps the fourth number for itself.
        all.push(("Version", format!("{}.0", project.plain_version())));
    }
    all
}

pub(super) fn stage(project: &Project, host: &Path, generated: &Path) -> Result<()> {
    let path = host.join("Package.template.xml");
    let template = fs::read_to_string(&path).with_context(|| {
        format!("missing or unreadable {}. Merge the Windows host from a new rnkit init project to use --windows-msix", path.display())
    })?;
    let xml = render(&template, &project.config.app, &identity(project))
        .with_context(|| path.display().to_string())?;
    let devices: Vec<_> = [
        ("microphone", "microphone"),
        ("camera", "webcam"),
        ("location", "location"),
    ]
    .into_iter()
    .filter(|(name, _)| {
        project
            .config
            .permissions
            .get(*name)
            .is_some_and(|asked| !matches!(asked, crate::Permission::Used(false)))
    })
    .map(|(_, device)| device)
    .collect();
    let xml = allow(xml, &devices).with_context(|| path.display().to_string())?;
    let fallback;
    let icon = if let Some(icon) = &project.icon {
        icon
    } else {
        // The MSIX schema requires all three images.
        fallback = icons::kit()?;
        &fallback
    };
    emit::write_outputs(
        &generated.join("msix"),
        Target::Windows,
        &[
            ("Package.appxmanifest", xml.into_bytes()),
            ("Square44x44Logo.png", icons::png(icon, 44, false)?),
            ("Square150x150Logo.png", icons::png(icon, 150, false)?),
            ("StoreLogo.png", icons::png(icon, 50, false)?),
        ],
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{Rgba, RgbaImage};
    use tempfile::tempdir;

    const HOST: &str = include_str!("../templates/hosts/windows/Package.template.xml");

    #[test]
    fn package_identity_is_stable_and_fits_the_windows_limit() {
        assert_eq!(preview_identity("Ledger_app"), "RNKit.ledger.app");
        let prefix = "app".repeat(21);
        let first = preview_identity(&format!("{prefix}1"));
        assert_eq!(first.len(), 50);
        assert_eq!(first, preview_identity(&format!("{prefix}1")));
        assert_ne!(first, preview_identity(&format!("{prefix}2")));
    }

    #[test]
    fn packaged_resources_follow_app_metadata_without_editing_the_host() {
        let dir = tempdir().unwrap();
        let host = dir.path().join("hosts/windows");
        fs::create_dir_all(&host).unwrap();
        let template = host.join("Package.template.xml");
        let input = HOST
            .replace("__MSIX_ID__", "Reader.MyBooks")
            .replace("CN=RNKit Preview", "CN=Books");
        fs::write(&template, &input).unwrap();
        let metadata = dir.path().join("Cargo.toml");
        let cfg = r#"[package]
name = "reader"
version = "0.1.0"
[package.metadata.rnkit]
targets = ["windows"]
[package.metadata.rnkit.app]
display_name = '애랑 & <Kit> "A" <!-- rnkit:protocols -->'
"#;
        let custom = Rgba([37, 50, 126, 255]);
        RgbaImage::from_pixel(32, 32, custom)
            .save(dir.path().join("app.png"))
            .unwrap();
        fs::write(
            &metadata,
            format!("{cfg}schemes=['read-me','open+book']\nicon='app.png'\n"),
        )
        .unwrap();
        let generated = dir.path().join("generated");
        let assets = generated.join("msix");
        let manifest = assets.join("Package.appxmanifest");
        let new = Project::read(&metadata).unwrap();
        stage(&new, &host, &generated).unwrap();
        let first = fs::read_to_string(&manifest).unwrap();
        let xml = roxmltree::Document::parse(&first).unwrap();
        let find = |name: &str| {
            xml.descendants()
                .find(|n| n.tag_name().name() == name)
                .unwrap()
        };
        assert_eq!(find("Identity").attribute("Publisher"), Some("CN=Books"));
        assert_eq!(
            find("VisualElements").attribute("DisplayName"),
            Some(new.config.app.display_name.as_str())
        );
        let schemes: Vec<_> = xml
            .descendants()
            .filter(|n| n.tag_name().name() == "Protocol")
            .map(|n| n.attribute("Name").unwrap())
            .collect();
        assert_eq!(schemes, ["read-me", "open+book"]);
        for (file, size) in [
            ("Square44x44Logo.png", 44),
            ("Square150x150Logo.png", 150),
            ("StoreLogo.png", 50),
        ] {
            let image = image::open(assets.join(file)).unwrap().to_rgba8();
            assert_eq!(image.dimensions(), (size, size));
            assert_eq!(*image.get_pixel(1, 1), custom);
        }
        fs::write(&metadata, cfg).unwrap();
        let plain = Project::read(&metadata).unwrap();
        stage(&plain, &host, &generated).unwrap();
        assert_eq!(fs::read_to_string(template).unwrap(), input);
        assert!(
            !fs::read_to_string(manifest)
                .unwrap()
                .contains("<Extensions")
        );
        let logo = image::open(assets.join("StoreLogo.png"))
            .unwrap()
            .to_rgba8();
        assert_ne!(*logo.get_pixel(1, 1), custom);

        let marker = "<!-- rnkit:protocols -->";
        let custom_xml =
            format!("<uap:Extension Category=\"windows.fileTypeAssociation\"/>{marker}");
        let result = render(&HOST.replace(marker, &custom_xml), &plain.config.app, &[]).unwrap();
        assert!(result.contains("windows.fileTypeAssociation"));
        assert!(!result.contains("windows.protocol"));
        for replacement in ["".into(), marker.repeat(2)] {
            assert!(render(&HOST.replace(marker, &replacement), &plain.config.app, &[]).is_err());
        }
    }
}

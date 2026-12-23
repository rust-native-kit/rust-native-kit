//! Extend an existing generated app without regenerating its sources.
use super::{Target, check_conflicts, check_name, host_files, profile_settings, write_files};
use anyhow::{Context, Result, ensure};
use std::{fs, io::Write, path::Path};
use toml_edit::{DocumentMut, Item, Table, value};

fn add_platform_dependency(doc: &mut DocumentMut, root: &Path) -> Result<()> {
    let deps = doc
        .get_mut("workspace")
        .and_then(|v| v.get_mut("dependencies"))
        .and_then(Item::as_table_like_mut)
        .context("expected [workspace.dependencies]")?;
    if deps.contains_key("rnkit-platform") {
        return Ok(());
    }
    let kit = deps
        .get("rust-native-kit")
        .context("missing workspace dependency rust-native-kit")?;
    let spec = if let Some(s) = kit.as_str() {
        value(s)
    } else {
        let mut fields = toml_edit::InlineTable::new();
        for field in ["version", "registry", "git", "rev", "branch", "tag"] {
            if let Some(s) = kit.get(field).and_then(Item::as_str) {
                fields.insert(field, s.into());
            }
        }
        if let Some(dir) = kit.get("path").and_then(Item::as_str) {
            let path = Path::new(dir)
                .parent()
                .context("expected the SDK facade path")?
                .join("rnkit-platform");
            ensure!(
                root.join(&path).join("Cargo.toml").is_file(),
                "cannot find the iOS host dependency rnkit-platform in this SDK. Add it to workspace.dependencies first"
            );
            let raw = path.to_str().context("expected a UTF-8 path")?;
            #[cfg(windows)]
            let raw = raw.replace('\\', "/");
            fields.insert("path", raw.into());
        }
        ensure!(
            ["path", "version", "git"]
                .iter()
                .any(|k| fields.contains_key(k)),
            "add rnkit-platform to workspace.dependencies for this custom SDK"
        );
        value(fields)
    };
    deps.insert("rnkit-platform", spec);
    Ok(())
}

fn append_profile(doc: &mut DocumentMut, settings: &str) -> Result<()> {
    if settings.is_empty() {
        return Ok(());
    }
    let defaults = settings.parse::<DocumentMut>()?;
    // Only insert missing profile sections. An app may have its own
    // codegen or symbol settings, including settings for targets added later.
    for path in [
        &["profile", "rnkit-web"][..],
        &["profile", "dev", "package", "rnkit-windows-sdk"],
        &["profile", "dev", "package", "rnkit-android-sdk"],
    ] {
        let Some((key, parents)) = path.split_last() else {
            continue;
        };
        let Some(item) = path
            .iter()
            .try_fold(defaults.as_item(), |node, k| node.get(k))
        else {
            continue;
        };
        let mut dest = doc.as_table_mut();
        for p in parents {
            if !dest.contains_key(p) {
                let mut table = Table::new();
                table.set_implicit(true);
                dest.insert(p, Item::Table(table));
            }
            dest = dest
                .get_mut(p)
                .and_then(Item::as_table_mut)
                .context("expected a Cargo profile table")?;
        }
        if !dest.contains_key(key) {
            dest.insert(key, item.clone());
        }
    }
    Ok(())
}

/// Add editable hosts to a workspace produced by init. No Cargo or platform
/// tool is executed. An already selected target is a no-op. The next regular
/// Cargo build resolves the new hosts in the existing lockfile.
pub fn add_targets(manifest: &Path, targets: &[Target]) -> Result<Vec<Target>> {
    ensure!(!targets.is_empty(), "specify the platforms to add");
    let manifest = std::path::absolute(manifest)?;
    let root = manifest.parent().context("missing app directory")?;
    let meta = manifest.symlink_metadata()?;
    ensure!(meta.is_file(), "expected a regular app Cargo.toml");
    // Keep concurrent additions from replacing another command's targets.
    let _hosts = crate::locks::manifest(root, true)?;
    let original = fs::read_to_string(&manifest)?;
    let mut doc = original
        .parse::<DocumentMut>()
        .context("invalid app Cargo.toml")?;
    let app = crate::Project::read(&manifest)?;
    let name = doc
        .get("package")
        .and_then(|v| v.get("name"))
        .and_then(Item::as_str)
        .context("expected a package name")?
        .to_owned();
    check_name(&name)?;
    let mut added = Vec::new();
    for &t in targets {
        if !app.config().targets.contains(&t) && !added.contains(&t) {
            added.push(t)
        }
    }
    if added.is_empty() {
        return Ok(added);
    }
    let files = host_files(&added, &name);
    check_conflicts(root, &files, &[])?;
    let selected = doc
        .get_mut("package")
        .and_then(|v| v.get_mut("metadata"))
        .and_then(|v| v.get_mut("rnkit"))
        .and_then(|v| v.get_mut("targets"))
        .and_then(Item::as_array_mut)
        .context("expected package.metadata.rnkit.targets")?;
    for t in &added {
        selected.push(t.name());
    }
    let members = doc
        .get_mut("workspace")
        .and_then(|v| v.get_mut("members"))
        .and_then(Item::as_array_mut)
        .context("expected workspace.members in the app Cargo.toml")?;
    for t in &added {
        let member = format!("hosts/{}", t.name());
        if !members
            .iter()
            .any(|m| matches!(m.as_str(), Some("hosts/*")) || m.as_str() == Some(&member))
        {
            members.push(member);
        }
    }
    if added.contains(&Target::Android) && app.config().android.shrink.is_none() {
        let rnkit = doc["package"]["metadata"]["rnkit"]
            .as_table_like_mut()
            .context("expected RNKit metadata")?;
        if !rnkit.contains_key("android") {
            rnkit.insert("android", toml_edit::Item::Table(toml_edit::Table::new()));
        }
        let settings = rnkit
            .get_mut("android")
            .and_then(Item::as_table_like_mut)
            .context("expected Android settings")?;
        settings.insert("shrink", toml_edit::value(true));
    }
    // A new Android host can use the network, like a new app.
    if added.contains(&Target::Android) && !app.config().permissions.contains_key("internet") {
        let rnkit = doc["package"]["metadata"]["rnkit"]
            .as_table_like_mut()
            .context("expected RNKit metadata")?;
        if !rnkit.contains_key("permissions") {
            rnkit.insert(
                "permissions",
                toml_edit::Item::Table(toml_edit::Table::new()),
            );
        }
        rnkit
            .get_mut("permissions")
            .and_then(Item::as_table_like_mut)
            .context("expected a table of permissions")?
            .insert("internet", toml_edit::value(true));
    }
    if added.contains(&Target::Ios) {
        add_platform_dependency(&mut doc, root)?;
    }
    append_profile(&mut doc, &profile_settings(&added))?;
    let mut updated = doc.to_string();
    if original.contains("\r\n") {
        updated = updated.replace("\r\n", "\n").replace('\n', "\r\n");
    }
    let mut pending = tempfile::NamedTempFile::new_in(root)?;
    pending.write_all(updated.as_bytes())?;
    pending.as_file().set_permissions(meta.permissions())?;
    pending.as_file().sync_all()?;
    // Read back the proposed manifest before writing any host files.
    crate::Project::read(pending.path())?;
    write_files(root, files, || {
        ensure!(
            manifest.symlink_metadata()?.is_file() && fs::read_to_string(&manifest)? == original,
            "Cargo.toml changed while adding hosts. Retry with the updated file"
        );
        replace(pending, &manifest).context("cannot update Cargo.toml")
    })?;
    Ok(added)
}

/// Windows refuses to replace a file while another program reads it, which
/// takes a moment at most.
fn replace(mut file: tempfile::NamedTempFile, path: &Path) -> std::io::Result<()> {
    let mut tries = if cfg!(windows) { 20 } else { 0 };
    loop {
        match file.persist(path) {
            Ok(_) => return Ok(()),
            Err(refused)
                if tries > 0 && refused.error.kind() == std::io::ErrorKind::PermissionDenied =>
            {
                tries -= 1;
                file = refused.file;
                std::thread::sleep(std::time::Duration::from_millis(50));
            }
            Err(refused) => return Err(refused.error),
        }
    }
}

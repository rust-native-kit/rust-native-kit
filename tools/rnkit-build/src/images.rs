//! Keep packaged images outside executable code. Hosts copy a flat set of
//! files into their resource directory. Only names derived from the declared
//! inputs are written. Changing a source does not rename it.
use anyhow::{Context, Result, ensure};
use rnkit_asset::{FOLDER, IMAGE_LIMIT, PACKAGE, image_path};
use std::{
    collections::BTreeMap,
    fs::{self, File},
    io::{Read, Write},
    path::{Path, PathBuf},
};

/// What a build copies into the app besides code: images and fonts. Each
/// output name leads to the package directory and the path inside it.
#[derive(Debug, Clone, Default)]
pub(crate) struct Images {
    files: BTreeMap<String, (PathBuf, PathBuf)>,
    pub(crate) fonts: crate::fonts::Fonts,
}

pub(crate) fn open(root: &Path, source: &Path, limit: u64) -> Result<File> {
    let mut path = root.to_path_buf();
    let mut parts = source.iter().peekable();
    while let Some(part) = parts.next() {
        path.push(part);
        let meta = path.symlink_metadata()?;
        ensure!(
            !meta.is_symlink(),
            "symlink in image path {}",
            path.display()
        );
        if parts.peek().is_none() {
            ensure!(meta.is_file(), "expected a file");
            ensure!(meta.len() <= limit, "file exceeds {} MiB", limit >> 20);
        }
    }
    Ok(File::open(path)?)
}

fn valid_type(name: &str, bytes: &[u8]) -> bool {
    match name.rsplit_once('.').map(|(_, ext)| ext) {
        Some("png") => bytes.starts_with(b"\x89PNG\r\n\x1a\n"),
        Some("jpg" | "jpeg") => bytes.starts_with(b"\xff\xd8\xff"),
        Some("gif") => bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a"),
        Some("webp") => bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(&b"WEBP"[..]),
        _ => false,
    }
}

fn generated(name: &str) -> bool {
    let Some((key, ext)) = name.split_once('.') else {
        return false;
    };
    key.len() == 16
        && key.bytes().all(|c| c.is_ascii_hexdigit())
        && matches!(ext, "png" | "jpg" | "jpeg" | "gif" | "webp")
}

// A web server or another user of a desktop bundle may read the deployed
// files under a different account. Replace old private copies atomically.
fn distributable(file: &fs::Metadata) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        file.permissions().mode() & 0o777 == 0o644
    }
    #[cfg(not(unix))]
    {
        let _ = file;
        true
    }
}

impl Images {
    pub(crate) fn read(root: &Path, paths: &[String]) -> Result<Self> {
        let mut images = Self::default();
        for path in paths {
            images.add(root, path, path).with_context(|| {
                format!(
                    "invalid app.images entry {path:?}, use assets/ followed by a PNG, JPEG, GIF or WebP path"
                )
            })?;
        }
        Ok(images)
    }

    /// Images a library package lists under `[package.metadata.rnkit] images`.
    /// Its code names them with `asset!("assets/...")`.
    pub(crate) fn package(&mut self, name: &str, root: &Path, paths: &[String]) -> Result<()> {
        for path in paths {
            let logical = format!("{PACKAGE}{name}/{path}");
            self.add(root, &logical, path).with_context(|| {
                format!(
                    "invalid image {path:?} of package {name}, use assets/ followed by a PNG, JPEG, GIF or WebP path"
                )
            })?;
        }
        Ok(())
    }

    fn add(&mut self, root: &Path, logical: &str, path: &str) -> Result<()> {
        let output = image_path(logical).context("invalid image path")?;
        ensure!(path.starts_with("assets/"), "invalid image path");
        let name = output.rsplit('/').next().unwrap();
        let source = PathBuf::from(path);
        let mut header = [0; 12];
        open(root, &source, IMAGE_LIMIT)
            .and_then(|mut file| Ok(file.read_exact(&mut header)?))
            .with_context(|| format!("cannot read image {}", root.join(path).display()))?;
        ensure!(
            valid_type(name, &header),
            "image type does not match its name {path}"
        );
        ensure!(
            self.files
                .insert(name.to_owned(), (root.to_owned(), source))
                .is_none(),
            "duplicate destination for image {logical}"
        );
        Ok(())
    }

    /// Whether the app gets a folder of its own files next to the code.
    pub(crate) fn any(&self) -> bool {
        !self.files.is_empty() || self.fonts.any()
    }

    /// Copy the images and the fonts below `base`, each into its folder.
    pub(crate) fn stage(&self, base: &Path) -> Result<()> {
        stage(
            base,
            FOLDER,
            &self.files,
            IMAGE_LIMIT,
            valid_type,
            generated,
        )?;
        self.fonts.stage(base)
    }
}

// Check all existing names before touching anything. The directory is
// reserved for the build. Avoid changing timestamps for identical bytes.
pub(crate) fn stage(
    base: &Path,
    folder: &str,
    files: &BTreeMap<String, (PathBuf, PathBuf)>,
    limit: u64,
    valid: fn(&str, &[u8]) -> bool,
    generated: fn(&str) -> bool,
) -> Result<()> {
    let dir = base.join(folder);
    ensure!(
        !base.is_symlink() && !dir.is_symlink(),
        "refusing output symlink {}",
        dir.display()
    );
    let mut stale = Vec::new();
    if dir.try_exists()? {
        for item in fs::read_dir(&dir)? {
            let item = item?;
            let name = item.file_name();
            let name = name.to_str().context("invalid output name")?;
            ensure!(
                item.file_type()?.is_file() && generated(name),
                "unexpected file in generated directory {}",
                item.path().display()
            );
            if !files.contains_key(name) {
                stale.push(item.path());
            }
        }
    } else if !files.is_empty() {
        fs::create_dir_all(&dir)?;
    } else {
        return Ok(());
    }
    // Keep peak memory independent of the total size of the bundle.
    for (name, (root, path)) in files {
        let mut bytes = Vec::new();
        open(root, path, limit)?
            .take(limit + 1)
            .read_to_end(&mut bytes)?;
        ensure!(
            bytes.len() as u64 <= limit && valid(name, &bytes),
            "invalid file {}",
            path.display()
        );
        let output = dir.join(name);
        if output.try_exists()?
            && let meta = output.metadata()?
            && distributable(&meta)
            && meta.len() == bytes.len() as u64
            && fs::read(&output)? == bytes
        {
            continue;
        }
        let mut file = tempfile::NamedTempFile::new_in(&dir)?;
        file.write_all(&bytes)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            file.as_file()
                .set_permissions(fs::Permissions::from_mode(0o644))?;
        }
        file.persist(output)?;
    }
    for file in stale {
        fs::remove_file(file)?;
    }
    if files.is_empty() {
        fs::remove_dir(dir)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Plan, Project, Target};
    use std::time::SystemTime;

    fn sample(dir: &Path) -> Project {
        let source = dir.join("assets/표지/아침 하늘.png");
        fs::create_dir_all(source.parent().unwrap()).unwrap();
        image::DynamicImage::new_rgb8(4, 3).save(&source).unwrap();
        fs::copy(&source, dir.join("assets/private.png")).unwrap();
        fs::write(
            dir.join("Cargo.toml"),
            r#"
[package.metadata.rnkit]
targets = ["macos", "ios", "windows", "android", "web"]
[package.metadata.rnkit.app]
display_name = "Pictures"
images = ["assets/표지/아침 하늘.png"]
"#,
        )
        .unwrap();
        Project::read(&dir.join("Cargo.toml")).unwrap()
    }

    #[test]
    fn only_declared_images_ship_and_removed_files_disappear() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let project = sample(root);
        let resources = root.join("out");
        project.images.stage(&resources).unwrap();
        let logical = &project.config.app.images[0];
        let file = resources.join(image_path(logical).unwrap());
        let path = root.join(logical);
        assert_eq!(fs::read(&file).unwrap(), fs::read(&path).unwrap());
        assert_eq!(fs::read_dir(resources.join(FOLDER)).unwrap().count(), 1);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(file.metadata().unwrap().permissions().mode() & 0o777, 0o644);
            fs::set_permissions(&file, fs::Permissions::from_mode(0o600)).unwrap();
            project.images.stage(&resources).unwrap();
            assert_eq!(file.metadata().unwrap().permissions().mode() & 0o777, 0o644);
        }
        fs::File::options()
            .write(true)
            .open(&file)
            .unwrap()
            .set_modified(SystemTime::UNIX_EPOCH)
            .unwrap();
        let time = file.metadata().unwrap().modified().unwrap();
        project.images.stage(&resources).unwrap();
        assert_eq!(file.metadata().unwrap().modified().unwrap(), time);
        image::DynamicImage::new_rgb8(3, 4).save(&path).unwrap();
        project.images.stage(&resources).unwrap();
        assert_eq!(fs::read(&file).unwrap(), fs::read(&path).unwrap());
        let none = Images::read(root, &[]).unwrap();
        let unknown = resources.join(FOLDER).join("notes.txt");
        fs::write(&unknown, "leave this alone").unwrap();
        assert!(none.stage(&resources).is_err());
        assert!(file.exists());
        fs::remove_file(unknown).unwrap();
        none.stage(&resources).unwrap();
        assert!(!resources.join(FOLDER).exists());
        assert!(path.exists());
    }

    #[test]
    fn images_enable_packaging_without_installing_native_extensions() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let project = sample(root);
        fs::create_dir_all(root.join("hosts/windows")).unwrap();
        fs::write(
            root.join("hosts/windows/App.csproj"),
            include_str!("../templates/hosts/windows/App.csproj"),
        )
        .unwrap();
        let out = root.join("out");
        let ext = out.join("generated/extensions");
        Plan::new(Target::Windows).stage(&project, &out).unwrap();
        let xml = fs::read_to_string(ext.join("Extensions.props")).unwrap();
        roxmltree::Document::parse(&xml).unwrap();
        assert!(xml.contains("rnkit-images") && xml.contains("CopyToPublishDirectory"));
        assert!(!xml.contains("RNKIT_EXTENSIONS"));
        assert!(!ext.join("src/RnkitExtensions.g.cs").exists());
        Plan::new(Target::Android).stage(&project, &out).unwrap();
        assert!(
            fs::read_to_string(ext.join("extensions.gradle"))
                .unwrap()
                .contains("assets.srcDir")
        );
        assert!(!ext.join("Extensions.props").exists());
    }

    #[test]
    fn reject_missing_mislabeled_duplicate_and_oversized_images() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let project = sample(root);
        let a = project.config.app.images[0].clone();
        assert!(Images::read(root, &[a.clone(), a.clone()]).is_err());
        assert!(Images::read(root, &["assets/missing.png".into()]).is_err());
        assert!(Images::read(root, &["assets/../cover.jpg".into()]).is_err());
        fs::write(root.join(&a), b"ordinary text in a png").unwrap();
        assert!(Project::read(&root.join("Cargo.toml")).is_err());
        assert!(project.images.stage(&root.join("new")).is_err());
        let file = File::create(root.join(&a)).unwrap();
        file.set_len(IMAGE_LIMIT + 1).unwrap();
        assert!(Images::read(root, &[a]).is_err());
        assert!(valid_type("x.jpg", b"\xff\xd8\xff\x00"));
        assert!(valid_type("x.webp", b"RIFF\x01\x02\x03\x04WEBP"));
        assert!(valid_type("x.gif", b"GIF89a"));
    }

    #[test]
    #[cfg(unix)]
    fn refuse_linked_sources_and_destinations() {
        use std::os::unix::fs::symlink;
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let project = sample(root);
        let input = root.join(&project.config.app.images[0]);
        let output = root.join("public");
        fs::create_dir(&output).unwrap();
        symlink(root.join("assets"), output.join(FOLDER)).unwrap();
        assert!(project.images.stage(&output).is_err());
        assert!(input.exists());
        fs::remove_file(&input).unwrap();
        symlink(root.join("assets/private.png"), input).unwrap();
        assert!(project.images.stage(&root.join("new")).is_err());
        assert!(Project::read(&root.join("Cargo.toml")).is_err());
        symlink(root.join("assets/표지"), root.join("assets/linked")).unwrap();
        assert!(Images::read(root, &["assets/linked/아침 하늘.png".into()]).is_err());
    }
}

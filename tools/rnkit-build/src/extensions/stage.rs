//! Only stage selected files. Every output is below an owned directory and
//! stale generated files are removed on the build which disables the feature.
use super::{Plan, Project, Provider, Target};
use anyhow::{Context, Result, ensure};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Component, Path},
};

// Native project files use source directories and glob imports. Do not
// silently compile untracked inputs, even if the extension is now disabled.
fn check_contents(dir: &Path, owned: &BTreeSet<&str>, prefix: &str) -> Result<()> {
    for file in fs::read_dir(dir)? {
        let file = file?;
        let ty = file.file_type()?;
        let relative = format!(
            "{prefix}{}",
            file.file_name()
                .to_str()
                .context("invalid extension output name")?
        );
        if ty.is_dir() {
            check_contents(&file.path(), owned, &format!("{relative}/"))?;
        } else {
            ensure!(
                ty.is_file() && (relative == ".rnkit-files" || owned.contains(relative.as_str())),
                "unexpected native input {}. Move the file out of generated extension sources",
                file.path().display()
            );
        }
    }
    Ok(())
}
#[derive(Default)]
pub(super) struct Tree(BTreeMap<String, Vec<u8>>);
impl Tree {
    pub(super) fn add(&mut self, path: &str, data: impl Into<Vec<u8>>) -> Result<()> {
        ensure!(
            self.0.insert(path.to_owned(), data.into()).is_none(),
            "generated file collision {path}"
        );
        Ok(())
    }
    pub(super) fn save(self, dir: &Path) -> Result<()> {
        ensure!(!dir.is_symlink(), "refusing symlink {}", dir.display());
        if self.0.is_empty() && !dir.exists() {
            return Ok(());
        }
        fs::create_dir_all(dir)?;
        let owner = dir.join(".rnkit-files");
        ensure!(!owner.is_symlink(), "invalid extension marker");
        let old = if owner.is_file() {
            fs::read_to_string(&owner)?
        } else {
            ensure!(
                fs::read_dir(dir)?.next().is_none(),
                "{} is not a Kit extension output directory",
                dir.display()
            );
            String::new()
        };
        let old = old.lines().collect::<BTreeSet<_>>();
        // Even a manually edited list cannot remove outside the staging
        // directory or write through a symbolic link.
        let path = |s: &str| -> Result<std::path::PathBuf> {
            ensure!(
                !s.is_empty() && !s.contains(['\r', '\n']),
                "invalid extension path"
            );
            let mut path = dir.to_owned();
            for part in Path::new(s).components() {
                ensure!(
                    matches!(part, Component::Normal(_)),
                    "invalid staged path {s:?}"
                );
                path.push(part);
                ensure!(!path.is_symlink(), "refusing symlink {}", path.display());
            }
            Ok(path)
        };
        for s in &old {
            path(s)?;
        }
        check_contents(dir, &old, "")?;
        for s in self.0.keys() {
            ensure!(
                !path(s)?.exists() || old.contains(s.as_str()),
                "unowned file {s} in {}",
                dir.display()
            );
        }
        let listed = self
            .0
            .keys()
            .map(String::as_str)
            .collect::<Vec<_>>()
            .join("\n");
        // Record pending file names before touching them, so an interrupted
        // write can be retried without treating its outputs as user files.
        let pending = old
            .iter()
            .copied()
            .chain(self.0.keys().map(String::as_str))
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect::<Vec<_>>()
            .join("\n");
        save(&owner, pending.as_bytes())?;
        for file in old {
            if !self.0.contains_key(file) {
                let file = path(file)?;
                if file.is_file() {
                    fs::remove_file(file)?
                }
            }
        }
        for (file, bytes) in self.0 {
            let file = path(&file)?;
            fs::create_dir_all(file.parent().context("extension directory")?)?;
            save(&file, &bytes)?;
        }
        save(&owner, listed.as_bytes())
    }
}
fn save(path: &Path, data: &[u8]) -> Result<()> {
    ensure!(!path.is_symlink(), "refusing symlink {}", path.display());
    if !fs::read(path).is_ok_and(|old| old == data) {
        fs::write(path, data).with_context(|| path.display().to_string())?
    }
    Ok(())
}

impl Plan {
    #[cfg(test)]
    pub(crate) fn stage(&self, project: &Project, out: &Path) -> Result<()> {
        self.stage_with(project, &project.images, out)
    }
    /// `images` are the app's images together with those of its packages.
    /// System libraries that the packages need. Cargo cannot pass them on in
    /// a static library, so the final link has to name them.
    pub(crate) fn frameworks(&self) -> BTreeSet<&str> {
        self.installed
            .iter()
            .flat_map(|package| &package.inputs.frameworks)
            .map(String::as_str)
            .collect()
    }

    pub(crate) fn stage_with(
        &self,
        project: &Project,
        images: &crate::images::Images,
        out: &Path,
    ) -> Result<()> {
        let mut files = Tree::default();
        let mut swift = Vec::new();
        let mut artifacts = BTreeSet::new();
        let mut entries = Vec::new();
        let apple = matches!(self.target, Target::Ios | Target::Macos);
        for (i, package) in self.installed.iter().enumerate() {
            for (j, source) in package.inputs.sources.iter().enumerate() {
                let file = package.source(source)?;
                let name = if apple {
                    // The Swift compiler requires distinct base names.
                    let name = format!("M{i}_{j}_{}", source.rsplit('/').next().unwrap());
                    swift.push(name.clone());
                    name
                } else {
                    format!("src/{}/{source}", package.id)
                };
                files.add(&name, fs::read(file)?)?;
            }
            if let Some(entry) = &package.inputs.entry {
                entries.push((package.id.as_str(), entry.as_str()));
            }
            artifacts.extend(package.inputs.artifacts.iter().map(String::as_str));
        }
        let generated = out.join("generated");
        let mut dir = generated.join("extensions");
        match self.target {
            Target::Macos | Target::Ios if !self.installed.is_empty() => {
                if !entries.is_empty() {
                    files.add(
                        "Register.swift",
                        super::native::apple(self.target, &entries),
                    )?;
                    swift.push("Register.swift".into());
                }
                files.add("swift.list", swift.join("\n"))?;
                files.add(
                    "frameworks.list",
                    self.frameworks().into_iter().collect::<Vec<_>>().join("\n"),
                )?;
            }
            Target::Web => {
                let site = out.join("site");
                dir = site.join("rnkit-extensions");
                let mut html = crate::emit::web_page(project)?;
                if !entries.is_empty() {
                    files.add("register.js", super::native::web(&entries))?;
                    // This module is deferred. It is installed before the app module.
                    html=html.replacen("</head>","  <script type=\"module\" src=\"./rnkit-extensions/register.js\"></script>\n</head>",1);
                    ensure!(
                        html.contains("./rnkit-extensions/register.js"),
                        "web extensions need a closing </head> in the host"
                    );
                }
                // A browser learns from a style sheet where each face of a
                // font of the app is.
                let sheet = site.join("rnkit-fonts.css");
                if images.fonts.any() {
                    save(&sheet, images.fonts.css().as_bytes())?;
                    html = html.replacen(
                        "</head>",
                        "  <link rel=\"stylesheet\" href=\"./rnkit-fonts.css\">\n</head>",
                        1,
                    );
                    ensure!(
                        html.contains("./rnkit-fonts.css"),
                        "fonts need a closing </head> in the host"
                    );
                } else if sheet.is_file() {
                    std::fs::remove_file(sheet)?;
                }
                save(&site.join("index.html"), html.as_bytes())?;
            }
            Target::Android => {
                if !entries.is_empty() {
                    files.add("src/RnkitExtensions.kt", super::native::android(&entries))?;
                    let base = crate::android::manifest(project)?;
                    let mut member = String::from(
                        r#"<provider android:name="dev.rnkit.generated.ExtensionProvider" android:authorities="${applicationId}.rnkit.extensions" android:exported="false"/>"#,
                    );
                    for package in &self.installed {
                        member.push_str(&package.inputs.members(&base));
                    }
                    let manifest =
                        base.replacen("</application>", &format!("{member}</application>"), 1);
                    save(&generated.join("AndroidManifest.xml"), manifest.as_bytes())?;
                }
                // Gradle reads plain coordinates. Extension metadata cannot inject Gradle code.
                if !self.installed.is_empty() || project.configure_gradle() || images.any() {
                    let mut rules = String::from(include_str!("rnkit.pro"));
                    let keep = self
                        .installed
                        .iter()
                        .flat_map(|p| p.inputs.keep_classes.iter())
                        .collect::<BTreeSet<_>>();
                    for class in keep {
                        rules.push_str(&format!("-keep class {class} {{ *; }}\n"));
                    }
                    files.add("rnkit.pro", rules)?;
                    files.add(
                        "dependencies.txt",
                        artifacts.into_iter().collect::<Vec<_>>().join("\n"),
                    )?;
                    files.add("extensions.gradle", include_str!("extensions.gradle"))?;
                }
            }
            Target::Windows if !self.installed.is_empty() || images.any() => {
                let host = project.root.join("hosts/windows");
                ensure!(
                    fs::read_to_string(host.join("App.csproj"))?.contains("Extensions.props"),
                    "add the extension import from the current Windows host template"
                );
                let mut props = String::from("<Project>");
                if !self.installed.is_empty() {
                    ensure!(
                        fs::read_to_string(host.join("Program.cs"))?
                            .contains("RnkitExtensions.Attach"),
                        "add the extension startup hook from the current Windows host template"
                    );
                    props.push_str("<PropertyGroup><DefineConstants>$(DefineConstants);RNKIT_EXTENSIONS</DefineConstants></PropertyGroup><ItemGroup>\n");
                    for artifact in artifacts {
                        let (name, version) =
                            artifact.split_once(':').context("Windows package")?;
                        props.push_str(&format!(
                            "  <PackageReference Include=\"{name}\" Version=\"[{version}]\" />\n"
                        ));
                    }
                    props.push_str("  <Compile Include=\"$(MSBuildThisFileDirectory)src/**/*.cs\" Link=\"Ext/%(RecursiveDir)%(Filename)%(Extension)\" />\n</ItemGroup>");
                    files.add("src/RnkitExtensions.g.cs", super::native::windows(&entries))?;
                }
                if images.any() {
                    props.push_str(r#"<ItemGroup>
  <Content Include="$(RnkitGenerated)/assets/rnkit-images/*" Link="rnkit-images/%(Filename)%(Extension)" CopyToOutputDirectory="PreserveNewest" CopyToPublishDirectory="PreserveNewest" />
  <Content Include="$(RnkitGenerated)/assets/rnkit-fonts/*" Link="rnkit-fonts/%(Filename)%(Extension)" CopyToOutputDirectory="PreserveNewest" CopyToPublishDirectory="PreserveNewest" />
</ItemGroup>"#);
                }
                props.push_str("</Project>\n");
                files.add("Extensions.props", props)?;
            }
            _ => {}
        }
        files.save(&dir)?;
        // Never put a dependency graph or local paths under the published web root.
        save(
            &out.join("extensions.json"),
            &serde_json::to_vec_pretty(self)?,
        )
    }
}

impl super::Inputs {
    /// Entries for the application. Cargo.toml of the app wins over a value
    /// with the same name.
    fn members(&self, manifest: &str) -> String {
        let mut all = String::new();
        for service in &self.services {
            let action = service.action.as_ref().map_or_else(String::new, |action| {
                format!(r#"<intent-filter><action android:name="{action}"/></intent-filter>"#)
            });
            all.push_str(&format!(
                r#"<service android:name="{}" android:exported="false">{action}</service>"#,
                service.name
            ));
        }
        for Provider { name, authority } in &self.providers {
            all.push_str(&format!(
                r#"<provider android:name="{name}" android:authorities="${{applicationId}}.{authority}" android:exported="false" android:grantUriPermissions="true"/>"#
            ));
        }
        for (name, value) in &self.meta_data {
            if !manifest.contains(&format!(r#"<meta-data android:name="{name}""#)) {
                all.push_str(&format!(
                    r#"<meta-data android:name="{name}" android:value="{}"/>"#,
                    crate::emit::escape(value)
                ));
            }
        }
        all
    }
}

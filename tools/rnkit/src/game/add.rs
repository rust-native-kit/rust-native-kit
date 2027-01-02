//! Integrate the SDK with an existing package without creating a second
//! workspace or copying a demo. Cargo only reads patches at the root.
use super::{Args, Command, Context, Kit, Path, PathBuf, Result, ValueEnum, ensure, fs};
use anyhow::bail;
use std::io::Write;
use toml_edit::{Array, DocumentMut, InlineTable, Item, Table, TableLike, Value};

#[derive(Args)]
pub(super) struct Add {
    /// A Cargo package directory or its Cargo.toml (including a workspace member).
    #[arg(long, default_value = ".")]
    project: PathBuf,
    /// An RNKit view, a standalone window, or the rules without a window. A
    /// package without the engine gets a view, and another one keeps what it has.
    #[arg(long, value_enum)]
    host: Option<Host>,
    /// A package without the engine gets 2d, and another one keeps what it has.
    #[arg(long, value_enum)]
    dimension: Option<Dimensions>,
    /// Enable Rapier for the requested dimensions.
    #[arg(long)]
    physics: bool,
    /// Include the native output mixer.
    #[arg(long)]
    audio: bool,
    /// Connections for playing together: WebSocket, UDP and everything on Tokio.
    #[arg(long)]
    net: bool,
    /// The same with QUIC, which is as fast as UDP and encrypted.
    #[arg(long)]
    quic: bool,
    /// Show the dependency and patch edits without writing either manifest.
    #[arg(long)]
    dry_run: bool,
}
#[derive(Clone, Copy, ValueEnum, PartialEq)]
enum Host {
    Native,
    Window,
    Headless,
}
#[derive(Clone, Copy, ValueEnum, PartialEq)]
enum Dimensions {
    #[value(name = "2d")]
    Flat,
    #[value(name = "3d")]
    Deep,
    Both,
}
struct Manifest {
    path: PathBuf,
    original: String,
    doc: DocumentMut,
}
impl Manifest {
    fn read(path: &Path) -> Result<Self> {
        let path = path
            .canonicalize()
            .with_context(|| format!("read {}", path.display()))?;
        let original = fs::read_to_string(&path)?;
        let doc = original
            .parse()
            .with_context(|| format!("parse {}", path.display()))?;
        Ok(Self {
            path,
            original,
            doc,
        })
    }
    fn root(&self) -> &Path {
        self.path.parent().expect("absolute manifest path")
    }
    fn serialized(&self) -> String {
        let data = self.doc.to_string();
        if self.original.contains("\r\n") {
            data.replace("\r\n", "\n").replace('\n', "\r\n")
        } else {
            data
        }
    }
    fn staged(&self, data: &str) -> Result<tempfile::NamedTempFile> {
        let mut tmp = tempfile::NamedTempFile::new_in(self.root())?;
        tmp.as_file()
            .set_permissions(fs::metadata(&self.path)?.permissions())?;
        tmp.write_all(data.as_bytes())?;
        tmp.as_file().sync_all()?;
        Ok(tmp)
    }
}
pub(super) fn workspace(path: &Path) -> Result<PathBuf> {
    let manifest = path.to_str().context("non-UTF8 manifest path")?;
    let root = Command::new("cargo")
        .current_dir(path.parent().unwrap())
        .args([
            "locate-project",
            "--workspace",
            "--message-format",
            "plain",
            "--manifest-path",
            manifest,
        ])
        .output()
        .context("locate Cargo workspace")?;
    ensure!(
        root.status.success(),
        "cargo locate-project failed: {}",
        String::from_utf8_lossy(&root.stderr)
    );
    Ok(PathBuf::from(std::str::from_utf8(&root.stdout)?.trim()).canonicalize()?)
}
fn nested<'a>(
    mut table: &'a mut dyn TableLike,
    components: &[&str],
) -> Result<&'a mut dyn TableLike> {
    for &key in components {
        if !table.contains_key(key) {
            let mut child = Table::new();
            child.set_implicit(true);
            table.insert(key, Item::Table(child));
        }
        table = table
            .get_mut(key)
            .and_then(Item::as_table_like_mut)
            .with_context(|| format!("expected [{key}] in Cargo.toml"))?;
    }
    Ok(table)
}
fn child<'a>(doc: &'a DocumentMut, names: &[&str]) -> Option<&'a Item> {
    let mut item = doc.as_item();
    for &key in names {
        item = item.get(key)?;
    }
    Some(item)
}
fn local<'a>(pkg: &'a Manifest, root: &'a Manifest, name: &str) -> Option<(&'a Path, &'a Item)> {
    let item = child(&pkg.doc, &["dependencies", name])?;
    if item.get("workspace").and_then(Item::as_bool) == Some(true) {
        Some((
            root.root(),
            child(&root.doc, &["workspace", "dependencies", name])?,
        ))
    } else {
        Some((pkg.root(), item))
    }
}
fn declared_path(base: &Path, dep: &Item) -> Option<PathBuf> {
    base.join(dep.get("path")?.as_str()?).canonicalize().ok()
}
/// Locate the SDK backing a project even when the caller is working outside
/// the checkout. Follow only the declared path and Cargo's workspace inheritance.
/// Which kit a project depends on.
#[derive(Debug, PartialEq)]
pub(super) enum Used {
    Checkout(PathBuf),
    /// By version, from crates.io.
    Published,
    Unknown,
}
pub(super) fn project_kit(project: &Path) -> Result<Used> {
    let Some(dir) = (if project.is_dir() {
        Some(project)
    } else {
        project.parent()
    }) else {
        return Ok(Used::Unknown);
    };
    let Some(manifest) = dir
        .ancestors()
        .map(|p| p.join("Cargo.toml"))
        .find(|p| p.is_file())
    else {
        return Ok(Used::Unknown);
    };
    let package = Manifest::read(&manifest)?;
    let inherited = ["rnkit-game", "rust-native-kit"].iter().any(|name| {
        child(&package.doc, &["dependencies", name, "workspace"]).and_then(Item::as_bool)
            == Some(true)
    });
    let workspace = if inherited {
        Some(Manifest::read(&workspace(&package.path)?)?)
    } else {
        None
    };
    Ok(used(&package, workspace.as_ref().unwrap_or(&package)))
}

fn used(package: &Manifest, root: &Manifest) -> Used {
    if let Some(path) = sdk_from_dependencies(package, root) {
        return Used::Checkout(path);
    }
    let dep = ["rnkit-game", "rust-native-kit"]
        .iter()
        .find_map(|name| local(package, root, name));
    match dep {
        // A path that is not a checkout stays an error of the one who asks.
        Some((_, dep)) if dep.get("path").is_none() && dep.get("git").is_none() => Used::Published,
        _ => Used::Unknown,
    }
}
fn sdk_from_dependencies(package: &Manifest, root: &Manifest) -> Option<PathBuf> {
    ["rnkit-game", "rust-native-kit"].iter().find_map(|name| {
        let (base, dep) = local(package, root, name)?;
        let path = declared_path(base, dep)?;
        if path.file_name()? != *name || path.parent()?.file_name()? != "crates" {
            return None;
        }
        let kit = path.parent()?.parent()?;
        kit.join("crates/rnkit-game/Cargo.toml")
            .is_file()
            .then(|| kit.to_owned())
    })
}
fn verify_source(base: &Path, dep: &Item, name: &str, expected: &Path) -> Result<()> {
    ensure!(
        declared_path(base, dep).as_deref() == Some(expected),
        "{name} already has another source. Keep one SDK checkout for the UI and game. Expected {}",
        expected.display()
    );
    Ok(())
}
fn add_path(table: &mut dyn TableLike, name: &str, path: &Path, base: &Path) -> Result<()> {
    if let Some(item) = table.get(name) {
        return verify_source(base, item, name, path);
    }
    let mut dep = InlineTable::new();
    let path = path.strip_prefix(base).unwrap_or(path);
    dep.insert(
        "path",
        Value::from(path.to_str().context("non-UTF8 SDK path")?),
    );
    table.insert(name, Item::Value(Value::InlineTable(dep)));
    Ok(())
}
impl Add {
    /// `fresh` is a package that does not name the engine yet.
    fn features(&self, fresh: bool) -> Result<Vec<&'static str>> {
        let mut all = vec![];
        let host = self.host.or(fresh.then_some(Host::Native));
        let dimension = self.dimension.or(fresh.then_some(Dimensions::Flat));
        match host {
            Some(Host::Native) => all.push("native"),
            Some(Host::Window) => all.push("window"),
            Some(Host::Headless) => {
                ensure!(!self.audio, "rules without a window have no output device")
            }
            None => {}
        }
        let flat = matches!(dimension, Some(Dimensions::Flat | Dimensions::Both));
        let deep = matches!(dimension, Some(Dimensions::Deep | Dimensions::Both));
        if host != Some(Host::Headless) {
            if flat {
                all.push("2d");
            }
            if deep {
                all.push("3d");
            }
        }
        if self.physics {
            ensure!(
                dimension.is_some(),
                "Name the kind of physics: --physics --dimension 2d, 3d or both"
            );
        }
        if self.physics && flat {
            all.push("physics2d");
        }
        if self.physics && deep {
            all.push("physics3d");
        }
        if self.audio {
            all.push("audio");
        }
        if self.net {
            all.push("net");
        }
        if self.quic {
            all.push("quic");
        }
        Ok(all)
    }
    pub(super) fn run(&self, kit: Option<PathBuf>) -> Result<()> {
        let manifest = if self.project.is_dir() {
            self.project.join("Cargo.toml")
        } else {
            self.project.clone()
        };
        ensure!(
            manifest
                .file_name()
                .is_some_and(|name| name == "Cargo.toml"),
            "choose a package directory or its Cargo.toml"
        );
        let mut package = Manifest::read(&manifest)?;
        ensure!(
            package.doc.contains_key("package"),
            "pass --project with a member package, not a virtual workspace"
        );
        let workspace_path = workspace(&package.path)?;
        let mut parent = (workspace_path != package.path)
            .then(|| Manifest::read(&workspace_path))
            .transpose()?;
        let root = parent.as_ref().unwrap_or(&package);
        let native = local(&package, root, "rust-native-kit");
        let kit = match (kit, used(&package, root)) {
            (None, Used::Checkout(path)) => Kit::find(Some(path))?,
            (None, Used::Published) => Kit::Published,
            (kit, _) => Kit::find(kit)?,
        };
        // An app with versions from crates.io gets the game the same way.
        let sources = match &kit {
            Kit::Checkout(path) => Some(path.as_path()),
            Kit::Published => None,
        };
        let sdk = sources
            .map(|kit| kit.join("crates/rnkit-game").canonicalize())
            .transpose()
            .context("missing crates/rnkit-game")?;
        if matches!(self.host, None | Some(Host::Native))
            && let (Some((base, dep)), Some(kit)) = (native, sources)
        {
            verify_source(
                base,
                dep,
                "rust-native-kit",
                &kit.join("crates/rust-native-kit").canonicalize()?,
            )?;
        }
        let existing = local(&package, root, "rnkit-game");
        let features = self.features(existing.is_none())?;
        if let Some((base, game)) = existing {
            if let Some(sdk) = &sdk {
                verify_source(base, game, "rnkit-game", sdk)?;
            }
            if self.host == Some(Host::Headless) {
                let rendered = |item: &Item| {
                    item.get("features")
                        .and_then(Item::as_array)
                        .is_some_and(|v| {
                            v.iter().any(|k| {
                                matches!(
                                    k.as_str(),
                                    Some("2d" | "3d" | "window" | "native" | "audio")
                                )
                            })
                        })
                };
                if game.get("default-features").and_then(Item::as_bool) != Some(false)
                    || rendered(game)
                    || child(&package.doc, &["dependencies", "rnkit-game"]).is_some_and(rendered)
                {
                    eprintln!(
                        "Keeping the existing rnkit-game features. Use a separate package to exclude rendering and device output."
                    );
                }
            }
            ensure!(
                game.get("optional").and_then(Item::as_bool) != Some(true),
                "rnkit-game is already optional. Enable the feature in the owning package"
            );
        }
        let fresh = existing.is_none();
        let base = package.root().to_owned();
        let deps = nested(package.doc.as_table_mut(), &["dependencies"])?;
        if fresh {
            match &sdk {
                Some(sdk) => add_path(deps, "rnkit-game", sdk, &base)?,
                None => {
                    let version = concat!("=", env!("CARGO_PKG_VERSION"));
                    let mut dep = InlineTable::new();
                    dep.insert("version", Value::from(version));
                    deps.insert("rnkit-game", Item::Value(Value::InlineTable(dep)));
                }
            }
        }
        let game = deps
            .get_mut("rnkit-game")
            .and_then(Item::as_table_like_mut)
            .context("expected a local rnkit-game dependency table")?;
        if fresh {
            game.insert("default-features", toml_edit::value(false));
        }
        if !features.is_empty() {
            if !game.contains_key("features") {
                game.insert("features", toml_edit::value(Array::new()));
            }
            let old = game
                .get_mut("features")
                .and_then(Item::as_array_mut)
                .context("expected a feature list")?;
            for &feature in &features {
                if !old.iter().any(|v| v.as_str() == Some(feature)) {
                    old.push(feature);
                }
            }
        }
        if self.host != Some(Host::Headless)
            && let Some(kit) = sources
        {
            let root = parent.as_mut().unwrap_or(&mut package);
            let base = root.root().to_owned();
            let patches = nested(root.doc.as_table_mut(), &["patch", "crates-io"])?;
            for krate in [
                "bevy_render",
                "bevy_shader",
                "bevy_sprite_render",
                "wgpu-hal",
            ] {
                if krate == "bevy_sprite_render" && self.dimension == Some(Dimensions::Deep) {
                    continue;
                }
                let path = kit.join("vendor/game").join(krate);
                ensure!(
                    path.join("Cargo.toml").is_file(),
                    "missing {}",
                    path.display()
                );
                add_path(patches, krate, &path.canonicalize()?, &base)?;
            }
        }
        let mut edits: Vec<_> = parent
            .iter()
            .chain([&package])
            .filter_map(|manifest| {
                let data = manifest.serialized();
                (manifest.original != data).then_some((manifest, data))
            })
            .collect();
        if edits.is_empty() {
            println!("rnkit-game is already configured");
            return Ok(());
        }
        for (manifest, _) in &edits {
            println!(
                "{} {}",
                if self.dry_run {
                    "Would update"
                } else {
                    "Updating"
                },
                manifest.path.display()
            );
            if self.dry_run {
                println!("{}", preview(&manifest.doc)?);
            }
        }
        if !self.dry_run {
            commit(&mut edits)?;
        }
        println!("rnkit-game features requested [{}]", features.join(", "));
        Ok(())
    }
}

fn preview(manifest: &DocumentMut) -> Result<DocumentMut> {
    let mut doc = DocumentMut::new();
    if let Some(game) = child(manifest, &["dependencies", "rnkit-game"]) {
        nested(doc.as_table_mut(), &["dependencies"])?.insert("rnkit-game", game.clone());
    }
    if let Some(patches) = child(manifest, &["patch", "crates-io"]) {
        nested(doc.as_table_mut(), &["patch"])?.insert("crates-io", patches.clone());
    }
    Ok(doc)
}

// Stage every replacement and rollback first. If another tool edits a file
// while preparing the plan, do not silently overwrite it.
fn commit(edits: &mut [(&Manifest, String)]) -> Result<()> {
    let mut prepared = Vec::new();
    for (file, text) in edits.iter() {
        text.parse::<DocumentMut>()
            .context("validate updated Cargo.toml")?;
        prepared.push((*file, file.staged(text)?, file.staged(&file.original)?));
    }
    let mut written: Vec<(&Manifest, tempfile::NamedTempFile)> = Vec::new();
    for (file, next, backup) in prepared {
        let result = (|| -> Result<()> {
            ensure!(
                fs::read_to_string(&file.path)? == file.original,
                "{} changed while adding the SDK",
                file.path.display()
            );
            next.persist(&file.path).map_err(|e| e.error)?;
            Ok(())
        })();
        if let Err(reason) = result {
            for (previous, old) in written.into_iter().rev() {
                if fs::read_to_string(&previous.path).ok().as_deref()
                    != Some(previous.serialized().as_str())
                {
                    bail!(
                        "{reason}. {} changed concurrently. Review its SDK patches",
                        previous.path.display()
                    );
                }
                old.persist(&previous.path)
                    .map_err(|e| e.error)
                    .context("restore workspace manifest")?;
            }
            return Err(reason);
        }
        written.push((file, backup));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    const BASE: &str = "[package]\nname='integrator'\nversion='0.1.0'\nedition='2024'\n";
    fn kit() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .canonicalize()
            .unwrap()
    }
    fn project(folder: &Path) {
        fs::create_dir_all(folder.join("src")).unwrap();
        fs::write(folder.join("src/lib.rs"), "// existing code\n").unwrap();
        fs::write(folder.join("Cargo.toml"), BASE).unwrap();
    }
    fn add(path: &Path) -> Add {
        Add {
            project: path.to_owned(),
            dimension: Some(Dimensions::Flat),
            host: Some(Host::Native),
            physics: false,
            audio: false,
            net: false,
            quic: false,
            dry_run: false,
        }
    }
    #[test]
    fn one_more_feature_leaves_the_others_of_a_game_alone() {
        let dir = tempfile::tempdir().unwrap();
        let game = dir.path().join("deep");
        let (kit, deep) = (Kit::Published, crate::game::Dimension::Deep);
        crate::game::init(&kit, &game, deep, crate::game::Template::Single, 60).unwrap();
        let mut args = add(&game);
        (args.host, args.dimension, args.net) = (None, None, true);
        for _ in 0..2 {
            args.run(None).unwrap();
            let file = Manifest::read(&game.join("Cargo.toml")).unwrap();
            let features = &file.doc["dependencies"]["rnkit-game"]["features"];
            let features: Vec<_> = features.as_array().unwrap().iter().collect();
            assert_eq!(features.len(), 1, "{features:?}");
            assert_eq!(features[0].as_str(), Some("net"));
        }
        (args.net, args.physics) = (false, true);
        assert!(
            args.run(None)
                .unwrap_err()
                .to_string()
                .contains("--dimension")
        );
    }
    #[test]
    fn dry_run_idempotent_and_additive() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path();
        let toml = path.join("Cargo.toml");
        project(path);
        let mut args = add(path);
        args.dry_run = true;
        args.run(Some(kit())).unwrap();
        assert_eq!(fs::read_to_string(&toml).unwrap(), BASE);
        args.dry_run = false;
        args.run(Some(kit())).unwrap();
        let first = fs::read_to_string(&toml).unwrap();
        assert!(first.contains("bevy_sprite_render"));
        args.run(Some(kit())).unwrap();
        assert_eq!(fs::read_to_string(&toml).unwrap(), first);
        args.dimension = Some(Dimensions::Deep);
        args.physics = true;
        args.audio = true;
        args.run(Some(kit())).unwrap();
        let file = Manifest::read(&toml).unwrap();
        let game = &file.doc["dependencies"]["rnkit-game"];
        assert_eq!(game["default-features"].as_bool(), Some(false));
        let features: Vec<_> = game["features"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(Value::as_str)
            .collect();
        assert_eq!(features, ["native", "2d", "3d", "physics3d", "audio"]);
        assert_eq!(
            fs::read_to_string(path.join("src/lib.rs")).unwrap(),
            "// existing code\n"
        );
    }
    #[test]
    fn only_root_owns_patches_and_members_keep_comments() {
        let dir = tempfile::tempdir().unwrap();
        let member = dir.path().join("app");
        let parent = dir.path().join("Cargo.toml");
        project(&member);
        let rn = kit().join("crates/rust-native-kit");
        let game = kit().join("crates/rnkit-game");
        fs::write(&parent,format!("[workspace]\nmembers=['app']\n[workspace.dependencies]\nrust-native-kit={{ path = {} }}\nrnkit-game={{path = {}, default-features=false}}\n",Value::from(rn.to_str().unwrap()),Value::from(game.to_str().unwrap()))).unwrap();
        let toml = member.join("Cargo.toml");
        fs::write(&toml,format!("{BASE}\n# custom integration\n[dependencies]\nrust-native-kit.workspace = true\nrnkit-game = {{workspace=true}} # local\n")).unwrap();
        add(&member).run(None).unwrap();
        let file = Manifest::read(&toml).unwrap();
        assert!(file.original.contains("# custom integration"));
        assert!(file.original.contains("# local"));
        let dep = &file.doc["dependencies"]["rnkit-game"];
        assert_eq!(dep["workspace"].as_bool(), Some(true));
        assert!(dep.get("path").is_none());
        assert!(!file.doc.contains_key("patch"));
        let file = Manifest::read(&parent).unwrap();
        assert_eq!(file.doc["patch"]["crates-io"].as_table().unwrap().len(), 4);
    }
    #[test]
    fn conflicting_patch_does_not_write_member_or_root() {
        let dir = tempfile::tempdir().unwrap();
        let app = dir.path().join("client");
        project(&app);
        let root = dir.path().join("Cargo.toml");
        let before =
            "[workspace]\nmembers=['client']\n[patch.crates-io]\nwgpu-hal={path='../different'}\n";
        fs::write(&root, before).unwrap();
        assert!(
            add(&app)
                .run(Some(kit()))
                .unwrap_err()
                .to_string()
                .contains("wgpu-hal")
        );
        assert_eq!(fs::read_to_string(&root).unwrap(), before);
        assert_eq!(fs::read_to_string(app.join("Cargo.toml")).unwrap(), BASE);
    }
    #[test]
    fn preview_is_valid_cargo_syntax_for_both_dependency_and_patches() {
        let before:DocumentMut="[dependencies]\nrnkit-game={path='kit'}\n[patch.crates-io]\nbevy_shader={path='patch'}".parse().unwrap();
        let shown = preview(&before).unwrap().to_string();
        let after: DocumentMut = shown.parse().unwrap();
        assert_eq!(
            after["dependencies"]["rnkit-game"]["path"].as_str(),
            Some("kit")
        );
        assert_eq!(
            after["patch"]["crates-io"]["bevy_shader"]["path"].as_str(),
            Some("patch")
        );
    }
    #[test]
    fn headless_rules_have_no_patches_or_renderer() {
        let dir = tempfile::tempdir().unwrap();
        project(dir.path());
        let mut rules = add(dir.path());
        rules.host = Some(Host::Headless);
        rules.dimension = Some(Dimensions::Both);
        rules.physics = true;
        rules.run(Some(kit())).unwrap();
        let file = Manifest::read(&dir.path().join("Cargo.toml")).unwrap();
        assert!(!file.doc.contains_key("patch"));
        assert!(!file.original.contains("\"native\""));
        assert!(file.original.contains("physics2d") && file.original.contains("physics3d"));
    }
}

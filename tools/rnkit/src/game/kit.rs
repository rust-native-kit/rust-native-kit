//! Where the engine and its tools come from. Work on the kit itself uses the
//! sources in its checkout. Everybody else has the packages of crates.io, and
//! the tools are installed from there the first time that they are needed.
use super::*;

/// Packages that a project or a tool can name.
const TOOLS: [&str; 5] = [
    "rnkit-studio",
    "rnkit-game-build",
    "rnkit-game-profiler",
    "rnkit-asset-compiler",
    "rnkit-shader-compiler",
];
/// What the kit changes in Bevy and wgpu. Only a checkout has the sources. The
/// engine also works with the packages as they are.
const PATCHES: [&str; 4] = [
    "bevy_render",
    "bevy_shader",
    "bevy_sprite_render",
    "wgpu-hal",
];
const VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(super) enum Kit {
    Checkout(PathBuf),
    Published,
}
impl Kit {
    pub(super) fn find(path: Option<PathBuf>) -> Result<Self> {
        if let Some(path) = path {
            ensure!(
                path.join("crates/rnkit-game/Cargo.toml").is_file(),
                "missing crates/rnkit-game in the checkout at {}",
                path.display()
            );
            return Ok(Self::Checkout(path.canonicalize()?));
        }
        let near = std::env::current_dir()?;
        let near = near.ancestors().find(|p| {
            p.join("crates/rnkit-game/Cargo.toml").is_file()
                && p.join("crates/rust-native-kit").is_dir()
        });
        let found = near.map(Path::to_owned).or_else(rnkit_api::sdk_root);
        let found = found.filter(|p| p.join("crates/rnkit-game/Cargo.toml").is_file());
        Ok(match found {
            Some(path) => Self::Checkout(path.canonicalize()?),
            None => Self::Published,
        })
    }
    /// The kit that a project already uses comes first.
    pub(super) fn of(path: Option<PathBuf>, project: &Path) -> Result<Self> {
        if path.is_some() {
            return Self::find(path);
        }
        match add::project_kit(project)? {
            add::Used::Checkout(path) => Self::find(Some(path)),
            add::Used::Published => Ok(Self::Published),
            add::Used::Unknown => Self::find(None),
        }
    }
    /// For samples and checks of the kit itself, which are not published.
    pub(super) fn folder(&self) -> Result<&Path> {
        match self {
            Self::Checkout(path) => Ok(path),
            Self::Published => anyhow::bail!(
                "This needs the sources of Rust Native Kit. Run it in a checkout, or pass --kit-path. To work on a game, name its directory with --project"
            ),
        }
    }
    fn place(&self, package: &str) -> Option<PathBuf> {
        let Self::Checkout(path) = self else {
            return None;
        };
        let folder = if TOOLS.contains(&package) {
            "tools"
        } else {
            "crates"
        };
        Some(path.join(folder).join(package))
    }
    /// `path = "…"` or `version = "…"` for a line in Cargo.toml.
    pub(super) fn source(&self, package: &str) -> Result<String> {
        let Some(path) = self.place(package) else {
            return Ok(format!("version = \"={VERSION}\""));
        };
        let path = path.to_str().context("non-UTF8 SDK path")?;
        Ok(format!("path = {}", toml_edit::Value::from(path)))
    }
    /// The table `[patch.crates-io]` with its heading, or nothing.
    pub(super) fn patches(&self) -> Result<String> {
        let Self::Checkout(path) = self else {
            return Ok(String::new());
        };
        let mut all = String::from("[patch.crates-io]\n");
        for name in PATCHES {
            let dir = path.join("vendor/game").join(name);
            let dir = toml_edit::Value::from(dir.to_str().context("non-UTF8 SDK path")?);
            all.push_str(&format!("{name} = {{ path = {dir} }}\n"));
        }
        Ok(all)
    }
    /// Whether a checkout has all that a project will name.
    pub(super) fn check(&self) -> Result<()> {
        let Self::Checkout(path) = self else {
            return Ok(());
        };
        let parts = PATCHES.map(|name| format!("vendor/game/{name}"));
        for part in parts
            .iter()
            .map(String::as_str)
            .chain(["crates/rnkit-game"])
        {
            ensure!(
                path.join(part).join("Cargo.toml").is_file(),
                "missing {part} in the checkout at {}",
                path.display()
            );
        }
        Ok(())
    }
    /// A command that takes the arguments of a tool. `cargo` are options for
    /// building it from a checkout.
    pub(super) fn tool(&self, name: &str, cargo: &[&str]) -> Result<Command> {
        match self {
            Self::Checkout(path) => {
                let mut command = Command::new("cargo");
                command
                    .current_dir(path)
                    .args(["run", "--locked"])
                    .args(cargo)
                    .args(["-p", name, "--"]);
                Ok(command)
            }
            Self::Published => Ok(Command::new(finished(&home()?, name)?)),
        }
    }
}
pub(super) fn home() -> Result<PathBuf> {
    if let Some(dir) = std::env::var_os("RNKIT_HOME").filter(|v| !v.is_empty()) {
        return Ok(dir.into());
    }
    let home = std::env::home_dir().context("Set RNKIT_HOME to a directory for the tools")?;
    Ok(home.join(".rnkit"))
}
/// The finished tool if there is a download, or one that Cargo builds here.
fn finished(home: &Path, name: &str) -> Result<PathBuf> {
    // Nothing to fetch when Cargo made it before.
    let built = home.join("tools").join(VERSION).join("bin");
    let built = built.join(format!("{name}{}", std::env::consts::EXE_SUFFIX));
    if built.is_file() {
        return Ok(built);
    }
    match super::app::tool(home, name) {
        Ok(program) => Ok(program),
        Err(error) => {
            eprintln!("No finished {name} to download: {error:#}");
            installed(home, name, install)
        }
    }
}
/// Each version has its own tools, so an old project keeps working.
fn installed(
    home: &Path,
    name: &str,
    install: impl FnOnce(&Path, &str) -> Result<()>,
) -> Result<PathBuf> {
    let root = home.join("tools").join(VERSION);
    let program = root
        .join("bin")
        .join(format!("{name}{}", std::env::consts::EXE_SUFFIX));
    if program.is_file() {
        return Ok(program);
    }
    fs::create_dir_all(&root)?;
    // Two commands at once must not build the same tool twice.
    let lock = fs::File::create(root.join(format!("{name}.lock")))?;
    lock.lock()?;
    if !program.is_file() {
        eprintln!("Building {name} {VERSION} once. This takes a few minutes.");
        install(&root, name)?;
        ensure!(program.is_file(), "missing {}", program.display());
    }
    Ok(program)
}
fn install(root: &Path, name: &str) -> Result<()> {
    let status = Command::new("cargo")
        .args(["install", "--locked", "--root"])
        .arg(root)
        .args(["--version", &format!("={VERSION}"), name])
        .status()
        .context("launch cargo")?;
    ensure!(
        status.success(),
        "Could not install {name} {VERSION}. Check the connection and run the command again"
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tool_is_installed_once_for_each_version() -> Result<()> {
        let home = tempfile::tempdir()?;
        let mut times = 0;
        let mut ask = || {
            installed(home.path(), "rnkit-game-build", |root, name| {
                times += 1;
                fs::create_dir_all(root.join("bin"))?;
                let name = format!("{name}{}", std::env::consts::EXE_SUFFIX);
                fs::write(root.join("bin").join(name), "")?;
                Ok(())
            })
        };
        let first = ask()?;
        assert_eq!(ask()?, first);
        assert!(first.to_str().unwrap().contains(VERSION));
        assert_eq!(times, 1);
        let fail = installed(home.path(), "rnkit-studio", |_, _| anyhow::bail!("offline"));
        assert!(fail.is_err());
        Ok(())
    }
    #[test]
    fn a_published_kit_names_versions_and_no_folders() -> Result<()> {
        let kit = Kit::Published;
        assert_eq!(
            kit.source("rnkit-game")?,
            format!("version = \"={VERSION}\"")
        );
        assert!(kit.patches()?.is_empty() && kit.folder().is_err());
        let here = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let kit = Kit::find(Some(here))?;
        // The separator and the quotes depend on the system.
        let path = kit.source("rnkit-studio")?;
        let parts: Vec<_> = path
            .split(['/', '\\', '"', '\''])
            .filter(|p| !p.is_empty())
            .collect();
        assert!(parts.ends_with(&["tools", "rnkit-studio"]), "{path}");
        assert_eq!(kit.patches()?.lines().count(), 5);
        Ok(())
    }
    /// The tool cannot read files of another package once it is published.
    #[test]
    fn presets_are_the_ones_of_the_scene_package() {
        let theirs =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../crates/rnkit-game-scene/presets");
        let ours = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/game/presets");
        for file in fs::read_dir(ours).unwrap() {
            let file = file.unwrap();
            let same = fs::read(theirs.join(file.file_name())).unwrap();
            assert!(
                fs::read(file.path()).unwrap() == same,
                "{:?}",
                file.file_name()
            );
        }
    }
    #[test]
    fn a_project_can_be_made_without_the_sources() -> Result<()> {
        let home = tempfile::tempdir()?;
        for (name, dimension, template) in [
            ("flat", Dimension::Flat, Template::Single),
            ("deep", Dimension::Deep, Template::Single),
            (
                "walk",
                Dimension::Flat,
                Template::Player {
                    touch: true,
                    tiles: true,
                    land: false,
                },
            ),
        ] {
            let dir = home.path().join(name);
            init(&Kit::Published, &dir, dimension, template, 60)?;
            let text = fs::read_to_string(dir.join("Cargo.toml"))?;
            let toml: toml_edit::DocumentMut = text.parse()?;
            let engine = &toml["dependencies"]["rnkit-game"];
            assert_eq!(
                engine["version"].as_str(),
                Some(format!("={VERSION}").as_str())
            );
            assert!(
                engine.get("path").is_none() && toml.get("patch").is_none(),
                "{text}"
            );
            assert_eq!(Kit::of(None, &dir)?, Kit::Published);
        }
        assert!(
            init(
                &Kit::Published,
                &home.path().join("old"),
                Dimension::Flat,
                Template::Sample,
                60
            )
            .is_err()
        );
        Ok(())
    }
}

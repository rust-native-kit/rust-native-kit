//! What the first window of Studio offers: the projects that were open before
//! and new ones. It has no interface, so that it can be checked without one.
use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

/// Where the kit keeps what belongs to the person and not to a project.
pub fn home() -> Result<PathBuf> {
    if let Some(dir) = env::var_os("RNKIT_HOME").filter(|v| !v.is_empty()) {
        return Ok(dir.into());
    }
    let home = env::home_dir().context("Set RNKIT_HOME to a directory for Studio")?;
    Ok(home.join(".rnkit"))
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Recent {
    pub path: PathBuf,
    pub name: String,
    /// `2d` or `3d`
    pub dimension: String,
    /// Seconds since 1970.
    pub opened: u64,
}

/// The newest comes first. A file that cannot be read counts as empty: it must
/// never keep somebody from opening a project.
#[derive(Clone, Debug)]
pub struct Recents {
    file: PathBuf,
    pub all: Vec<Recent>,
}
impl Recents {
    const MOST: usize = 30;
    pub fn load(home: &Path) -> Self {
        let file = home.join("studio/recent.json");
        let all = fs::read(&file)
            .ok()
            .and_then(|bytes| serde_json::from_slice::<Vec<Recent>>(&bytes).ok())
            .unwrap_or_default();
        Self { file, all }
    }
    /// The ones that still have a project. A drive that is not connected now
    /// keeps its place in the file.
    pub fn present(&self) -> Vec<Recent> {
        let here = |r: &&Recent| r.path.join("game.json").is_file();
        self.all.iter().filter(here).cloned().collect()
    }
    pub fn opened(&mut self, project: &Path) -> Result<()> {
        let path = plain(
            project
                .canonicalize()
                .with_context(|| format!("No project at {}", project.display()))?,
        );
        let text = fs::read(path.join("game.json"))
            .with_context(|| format!("No game.json in {}", path.display()))?;
        let game: serde_json::Value = serde_json::from_slice(&text)?;
        let word = |key: &str| game[key].as_str().map(str::to_owned);
        let folder = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        let entry = Recent {
            name: word("title").filter(|t| !t.is_empty()).unwrap_or(folder),
            dimension: word("dimension").unwrap_or_else(|| "3d".into()),
            opened: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs(),
            path,
        };
        self.all.retain(|r| r.path != entry.path);
        self.all.insert(0, entry);
        self.all.truncate(Self::MOST);
        let dir = self.file.parent().context("Missing directory")?;
        fs::create_dir_all(dir)?;
        rnkit_game::save::atomic_write(&self.file, &serde_json::to_vec_pretty(&self.all)?)?;
        Ok(())
    }
}

/// A path as people write it. Windows answers with `\\?\C:\Games`, which
/// other tools do not take.
fn plain(path: PathBuf) -> PathBuf {
    #[cfg(windows)]
    if let Some(rest) = path.to_str().and_then(|p| p.strip_prefix(r"\\?\"))
        && rest.as_bytes().get(1) == Some(&b':')
    {
        return rest.into();
    }
    path
}

/// `Today`, `Yesterday`, `5 days ago`, `3 weeks ago`.
pub fn when(opened: u64, now: u64) -> String {
    const DAY: u64 = 24 * 60 * 60;
    match now.saturating_sub(opened) / DAY {
        0 => "Today".into(),
        1 => "Yesterday".into(),
        days @ 2..=13 => format!("{days} days ago"),
        days @ 14..=59 => format!("{} weeks ago", days / 7),
        days => format!("{} months ago", days / 30),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Character,
    Landscape,
    Platformer,
    Tiles,
    TwoPlayers,
    Empty,
}
impl Kind {
    pub const ALL: [Self; 6] = [
        Self::Character,
        Self::Landscape,
        Self::Platformer,
        Self::Tiles,
        Self::TwoPlayers,
        Self::Empty,
    ];
    pub const fn title(self) -> &'static str {
        match self {
            Self::Character => "3D character",
            Self::Landscape => "3D landscape",
            Self::Platformer => "2D platformer",
            Self::Tiles => "2D tiles",
            Self::TwoPlayers => "Two players",
            Self::Empty => "Empty",
        }
    }
    pub const fn detail(self) -> &'static str {
        match self {
            Self::Character => "Walks and jumps on a floor",
            Self::Landscape => "Hills, grass and a lake",
            Self::Platformer => "Runs, jumps and dashes",
            Self::Tiles => "A floor that you paint",
            Self::TwoPlayers => "Shared rules and a server",
            Self::Empty => "One shape, nothing decided",
        }
    }
    /// Whether a stick and buttons for phones make sense.
    pub const fn touch(self) -> bool {
        !matches!(self, Self::TwoPlayers | Self::Empty)
    }
    fn flags(self) -> &'static [&'static str] {
        match self {
            Self::Character => &["--dimension", "3d", "--player"],
            Self::Landscape => &["--dimension", "3d", "--player", "--landscape"],
            Self::Platformer => &["--dimension", "2d", "--player"],
            Self::Tiles => &["--dimension", "2d", "--player", "--tiles"],
            Self::TwoPlayers => &["--dimension", "3d", "--multiplayer"],
            Self::Empty => &["--dimension", "3d"],
        }
    }
}

/// What a project looks like, for its picture in the list. It is a guess from
/// the files, and a project that says nothing counts as an ordinary character.
pub fn kind_of(project: &Path, dimension: &str) -> Kind {
    const ENOUGH: u64 = 8 << 20;
    if project.join("server/Cargo.toml").is_file() {
        return Kind::TwoPlayers;
    }
    let scene = project.join("scenes/main.scene");
    let small = fs::metadata(&scene).is_ok_and(|file| file.len() <= ENOUGH);
    let text = if small {
        fs::read_to_string(&scene).unwrap_or_default()
    } else {
        String::new()
    };
    let has = |component: &str| text.contains(&format!("\"rnkit.{component}\""));
    match dimension {
        "2d" if has("tilemap") || has("tile_map") => Kind::Tiles,
        "2d" => Kind::Platformer,
        _ if has("terrain") => Kind::Landscape,
        _ if text.is_empty() || has("character") => Kind::Character,
        _ => Kind::Empty,
    }
}

/// The folder for a name. Cargo takes Latin letters and digits only, so a name
/// in another script gets a plain one. The game shows the name as written.
pub fn folder(parent: &Path, name: &str) -> PathBuf {
    let mut plain = String::new();
    for c in name.trim().chars() {
        if c.is_ascii_alphanumeric() {
            plain.push(c.to_ascii_lowercase());
        } else if !plain.is_empty() && !plain.ends_with('-') {
            plain.push('-');
        }
    }
    plain.truncate(48);
    let plain = plain.trim_end_matches('-');
    let plain = match plain.chars().next() {
        None => "my-game".to_owned(),
        Some(c) if c.is_ascii_alphabetic() => plain.to_owned(),
        Some(_) => format!("game-{plain}"),
    };
    let first = parent.join(&plain);
    if !first.exists() {
        return first;
    }
    (2..)
        .map(|n| parent.join(format!("{plain}-{n}")))
        .find(|dir| !dir.exists())
        .unwrap_or(first)
}

/// The folder for new games.
pub fn games() -> Result<PathBuf> {
    Ok(env::home_dir()
        .context("Choose a folder for the project")?
        .join("Games"))
}

/// The command line tool that opened this window, or the one it remembered.
pub fn cli(home: &Path) -> PathBuf {
    let given = env::var_os("RNKIT_CLI").map(PathBuf::from);
    let kept = || {
        let text = fs::read_to_string(home.join("studio/cli")).ok()?;
        Some(PathBuf::from(text.trim_end()))
    };
    given
        .or_else(kept)
        .filter(|path| path.is_file())
        .unwrap_or_else(|| "rnkit".into())
}

/// Make a project with the same command that a person would type.
pub fn create(cli: &Path, parent: &Path, name: &str, kind: Kind, touch: bool) -> Result<PathBuf> {
    let name = name.trim();
    ensure!(!name.is_empty(), "Enter a name for the game");
    ensure!(name.chars().count() <= 80, "Choose a shorter name");
    fs::create_dir_all(parent)
        .with_context(|| format!("Cannot make the folder {}", parent.display()))?;
    let dir = folder(parent, name);
    let mut command = Command::new(cli);
    command.args(["game", "init"]).arg(&dir).args(kind.flags());
    if touch && kind.touch() {
        command.arg("--touch");
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // CREATE_NO_WINDOW: no console flashes over Studio.
        command.creation_flags(0x0800_0000);
    }
    let output = match command.stdin(Stdio::null()).output() {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            bail!("The rnkit command is missing. Run `cargo install rnkit --locked` and try again")
        }
        other => other.with_context(|| format!("Cannot run {}", cli.display()))?,
    };
    ensure!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr).trim()
    );
    let file = dir.join("game.json");
    let mut game: serde_json::Value = serde_json::from_slice(&fs::read(&file)?)?;
    game["title"] = name.into();
    let mut text = serde_json::to_string_pretty(&game)?;
    text.push('\n');
    fs::write(file, text)?;
    Ok(dir)
}

/// Check a folder that somebody picked, before the window changes.
pub fn existing(dir: &Path) -> Result<PathBuf> {
    ensure!(
        dir.join("game.json").is_file(),
        "{} has no game.json. Choose the folder of a game",
        dir.display()
    );
    Ok(dir.to_owned())
}

pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or(Duration::ZERO)
        .as_secs()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn project(root: &Path, name: &str, title: &str) -> PathBuf {
        let dir = root.join(name);
        fs::create_dir_all(&dir).unwrap();
        let game = serde_json::json!({"title": title, "dimension": "2d"});
        fs::write(dir.join("game.json"), game.to_string()).unwrap();
        plain(dir.canonicalize().unwrap())
    }
    #[test]
    fn the_last_project_comes_first_and_only_once() -> Result<()> {
        let home = tempfile::tempdir()?;
        let (a, b) = (
            project(home.path(), "a", "달빛 항구"),
            project(home.path(), "b", ""),
        );
        let mut list = Recents::load(home.path());
        for dir in [&a, &b, &a] {
            list.opened(dir)?;
        }
        let again = Recents::load(home.path());
        let names: Vec<_> = again.present().iter().map(|r| r.name.clone()).collect();
        assert_eq!(names, ["달빛 항구", "b"]);
        assert_eq!(again.all[0].path, a);
        // One that is away is not shown, and comes back with its drive.
        fs::rename(&a, home.path().join("away"))?;
        assert_eq!(again.present().len(), 1);
        fs::rename(home.path().join("away"), &a)?;
        assert_eq!(again.present().len(), 2);
        fs::write(home.path().join("studio/recent.json"), "{broken")?;
        assert!(Recents::load(home.path()).all.is_empty());
        Ok(())
    }
    #[test]
    fn a_name_in_any_script_gets_a_folder_that_cargo_takes() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let named = |name| {
            let path = folder(dir.path(), name);
            path.file_name().unwrap().to_str().unwrap().to_owned()
        };
        assert_eq!(named("Moon Cat!"), "moon-cat");
        assert_eq!(named("  달빛  "), "my-game");
        assert_eq!(named("2048"), "game-2048");
        assert_eq!(named("../../etc"), "etc");
        fs::create_dir(dir.path().join("moon-cat"))?;
        assert_eq!(named("Moon Cat"), "moon-cat-2");
        Ok(())
    }
    #[test]
    fn days_are_told_in_words() {
        let day = 24 * 60 * 60;
        for (ago, word) in [
            (0, "Today"),
            (1, "Yesterday"),
            (5, "5 days ago"),
            (21, "3 weeks ago"),
        ] {
            assert_eq!(when(100 * day, (100 + ago) * day + 9), word);
        }
        assert_eq!(when(10, 5), "Today", "a clock that was turned back");
    }
    /// Needs the command line tool: RNKIT_CLI=target/debug/rnkit
    #[test]
    #[ignore]
    fn every_kind_is_made_and_gets_its_own_picture() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let cli = PathBuf::from(env::var_os("RNKIT_CLI").context("RNKIT_CLI")?);
        for kind in Kind::ALL {
            let made = create(
                &cli,
                dir.path(),
                &format!("달 {}", kind.title()),
                kind,
                true,
            )?;
            let game: serde_json::Value =
                serde_json::from_slice(&fs::read(made.join("game.json"))?)?;
            assert_eq!(game["title"], format!("달 {}", kind.title()));
            let dimension = game["dimension"].as_str().unwrap();
            assert_eq!(kind_of(&made, dimension), kind, "{}", made.display());
            crate::Project::open(&made)?;
        }
        Ok(())
    }
}

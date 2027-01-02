//! The default project depends on the root SDK. The gallery is only read
//! when the user explicitly requests its older source distribution.
use super::{Action, Dimension, Kit};
#[path = "linked.rs"]
mod linked;
use anyhow::{Context, Result, ensure};
use clap::Args;
use serde_json::json;
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};

pub(super) fn game_root(path: &Path) -> Option<PathBuf> {
    let dir = if path
        .file_name()
        .is_some_and(|n| n == "game.json" || n == "Cargo.toml")
        && path.is_file()
    {
        path.parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new("."))
    } else {
        path
    };
    dir.join("game.json").is_file().then(|| dir.to_owned())
}

impl Action {
    /// Only inspect the requested directory. Never walk up into an unrelated
    /// workspace or turn an explicit package / SDK test into a game launch.
    pub(super) fn select_project(&mut self, cwd: &Path) -> Result<()> {
        let (project, required) = match self {
            Self::Test(crate::game::TestArgs {
                project,
                vendor: false,
                check,
                input_script,
                headless,
                ..
            }) => (
                project,
                check.is_some() || input_script.is_some() || *headless,
            ),
            Self::Build { project, .. } => (project, false),
            Self::Profile(crate::game::ProfileArgs {
                project,
                measurement,
                ..
            }) => (project, !measurement.is_default()),
            Self::Server(server) => {
                let required = server.needs_project();
                (&mut server.project, required)
            }
            _ => return Ok(()),
        };
        if project.is_some() {
            return Ok(());
        }
        let marker = cwd.join("game.json");
        if marker
            .try_exists()
            .with_context(|| format!("Check {}", marker.display()))?
        {
            ensure!(marker.is_file(), "Expected a file at {}", marker.display());
            ensure!(
                cwd.join("Cargo.toml").is_file(),
                "Found {} but no Cargo.toml. Run from your game folder or pass --project PATH.",
                marker.display()
            );
            *project = Some(cwd.to_owned());
        } else {
            ensure!(
                !required,
                "These options need a game.json project. Run from your game folder or pass --project PATH."
            );
        }
        Ok(())
    }
}

#[derive(Args)]
pub(super) struct Studio {
    /// Project directory, game.json, Cargo.toml, .scene or .prefab file. Defaults to this folder.
    #[arg(long)]
    pub project: Option<PathBuf>,
    /// Compile this trusted project's ProjectScene and enable Run game.
    #[arg(long, conflicts_with = "sample")]
    with_game: bool,
    /// Join the project's loopback server when Run game starts (default port 7777).
    #[arg(long,requires="with_game",conflicts_with_all=["check","build_host"],num_args=0..=1,default_missing_value="7777",value_parser=clap::value_parser!(u16).range(1..))]
    connect: Option<u16>,
    /// Run Studio with a local server and one companion game window. Implies --play.
    #[arg(long, requires="with_game", conflicts_with_all=["connect", "build_host","check","sample"])]
    pair: bool,
    #[command(flatten)]
    settings: super::pair::Settings,
    /// Enter the linked game as soon as Studio opens. Stop returns to editing.
    #[arg(long, requires = "with_game", conflicts_with_all = ["build_host","check"])]
    play: bool,
    /// Override the camera stored in game.json.
    #[arg(long)]
    dimension: Option<Dimension>,
    /// Override the preview rate without editing game.json.
    #[arg(long,value_parser=["60","120"])]
    hz: Option<String>,
    /// Validate the document and run a second of simulation without a GPU.
    #[arg(long)]
    check: bool,
    /// Build desktop files and print their location without opening Studio.
    #[arg(long, conflicts_with_all = ["sample", "create", "recover", "import_assets", "check"])]
    build_host: bool,
    /// Create the first document in an existing project.
    #[arg(long, conflicts_with = "recover")]
    create: bool,
    /// Restore the recovery copy as an undoable edit.
    #[arg(long)]
    recover: bool,
    /// Check and reimport the project's asset manifest.
    #[arg(long)]
    import_assets: bool,
    /// Open the legacy sample-specific map editor.
    #[arg(long,conflicts_with_all=["check","create","recover","import_assets","dimension","hz"])]
    pub sample: bool,
}
impl Studio {
    pub fn run(&self, path: Option<PathBuf>) -> Result<()> {
        let project = std::path::absolute(self.project.as_deref().unwrap_or(Path::new(".")))?;
        let kit = Kit::of(path.clone(), &project)?;
        let session = if self.pair {
            let root = game_root(&project).context("For --pair select the project directory containing game.json. Both players start with scenes/main.scene.")?;
            Some(super::pair::Session::build(&root, path, &self.settings)?)
        } else {
            None
        };
        // The host of Windows is a library of its own, which an installed Studio
        // cannot build. The one that is linked with a game can.
        let linked = cfg!(windows) && kit == Kit::Published && !self.check;
        let mut c = if self.with_game || linked {
            linked::build(&kit, &project, self.check)?
        } else {
            let options: &[&str] = if self.check {
                &["--no-default-features"]
            } else {
                &["--profile", "play"]
            };
            kit.tool("rnkit-studio", options)?
        };
        if let Some(port) = self.connect {
            super::server::connect(&mut c, &project, port)?;
        }
        c.arg("--project").arg(project);
        if let Some(d) = self.dimension {
            c.args([
                "--dimension",
                match d {
                    Dimension::Flat => "2d",
                    Dimension::Deep => "3d",
                },
            ]);
        }
        if let Some(hz) = &self.hz {
            c.arg("--hz").arg(hz);
        }
        for (on, flag) in [
            (self.check, "--check"),
            (self.play || self.pair, "--play"),
            (self.build_host, "--build-host"),
            (self.create, "--create"),
            (self.recover, "--recover"),
            (self.import_assets, "--import-assets"),
        ] {
            if on {
                c.arg(flag);
            }
        }
        if let Some(session) = session {
            return session.run(Some(c), &[]);
        }
        ensure!(
            c.status().context("launch RNKit Studio")?.success(),
            "Studio exited with an error"
        );
        Ok(())
    }
}

/// Studio with the list of projects, or with the one that is named.
pub(super) fn start(project: Option<PathBuf>, path: Option<PathBuf>) -> Result<()> {
    let kit = Kit::find(path)?;
    let args = match project {
        Some(dir) => vec![
            "--project".into(),
            std::path::absolute(dir)?.into_os_string(),
        ],
        None => vec!["--start".into()],
    };
    let cli = std::env::current_exe()?;
    if kit == Kit::Published {
        let home = super::kit::home()?;
        match super::app::find(&home) {
            Ok(program) => {
                // An icon that is missing is no reason to keep Studio closed.
                if let Err(error) = super::app::register(&home, &program) {
                    eprintln!("Studio has no icon among the applications: {error:#}");
                }
                fs::write(home.join("studio/cli"), cli.as_os_str().as_encoded_bytes())?;
                return super::app::open(&program, &args);
            }
            // Its Windows window is a library that only a checkout can build.
            Err(error) if cfg!(windows) => return Err(error.context("Cannot download Studio")),
            Err(error) => eprintln!("No finished Studio to download: {error:#}\nBuilding it here."),
        }
    }
    let mut studio = kit.tool("rnkit-studio", &["--profile", "play"])?;
    // Studio makes projects with this same program.
    studio.env("RNKIT_CLI", cli).args(args);
    ensure!(
        studio.status().context("launch RNKit Studio")?.success(),
        "Studio exited with an error"
    );
    Ok(())
}

pub(super) struct Starter<'a> {
    pub kit: &'a Kit,
    pub name: &'a str,
    pub library: &'a str,
    pub bundle: &'a str,
    pub manifest: &'a str,
    pub dimension: &'a str,
    pub template: super::Template,
    pub net_sdk: Option<&'a str>,
    pub presenter: &'a str,
    pub hz: u32,
}
impl Starter<'_> {
    pub fn create(self, dir: &Path) -> Result<()> {
        let Self {
            kit,
            name,
            library,
            bundle,
            manifest,
            dimension,
            presenter,
            net_sdk,
            template,
            hz,
        } = self;
        let (player, touch, tiles, land) = match template {
            super::Template::Player { touch, tiles, land } => (true, touch, tiles, land),
            _ => (false, false, false, false),
        };
        ensure!(matches!(hz, 60 | 120), "Choose a 60 or 120 Hz simulation");
        ensure!(
            library.len() <= 96 && bundle.len() <= 155,
            "Choose a shorter package name"
        );
        let (shape, title, axis) = if dimension == "2d" {
            ("rectangle", "Rectangle", [0., 0., 0.45])
        } else {
            ("box", "Box", [0., 0.45, 0.])
        };
        let mut doc = json!({
            "version":1,"name":name,"next_id":2,"nodes":{
                "1":{"name":title,"components":{
                    "rnkit.primitive":{"shape":shape,"color":[73,198,182]},
                    "rnkit.velocity":{"linear":[0,0,0],"angular":axis}
                }}
            }
        });
        if dimension == "3d" && !player {
            doc["nodes"]["2"] = json!({
                "name":"Ground", "local":{"translation":[0,-0.6,0],"scale":[10,0.2,10]},
                "components":{"rnkit.primitive":{"shape":"box","color":[126,142,112],"roughness":235}}
            });
            doc["next_id"] = 3.into();
        }
        if player {
            // Both Studio and the public Edit API use this SDK's preset.
            let variant = match (tiles, land) {
                (true, _) => "tiles",
                (_, true) => "land",
                _ => dimension,
            };
            // The same files as in rnkit-game-scene, which a test compares.
            let preset = match variant {
                "tiles" => include_str!("presets/player-tiles.scene"),
                "land" => include_str!("presets/player-land.scene"),
                "2d" => include_str!("presets/player-2d.scene"),
                _ => include_str!("presets/player-3d.scene"),
            };
            doc = serde_json::from_str(preset)?;
            doc["name"] = name.into();
            if touch {
                let preset: serde_json::Value =
                    serde_json::from_str(include_str!("presets/touch.scene"))?;
                let mut next = doc["next_id"]
                    .as_u64()
                    .context("Missing next_id in player preset")?;
                for n in preset["nodes"]
                    .as_object()
                    .context("Missing nodes in touch controls")?
                    .values()
                {
                    let w = &n["components"]["rnkit.widget"];
                    if w["kind"] == "button" && w["action"] == 2 && dimension == "3d" {
                        continue;
                    }
                    let key = next.to_string();
                    ensure!(
                        doc["nodes"].get(&key).is_none(),
                        "Invalid next_id in player preset"
                    );
                    doc["nodes"][key] = n.clone();
                    next = next.checked_add(1).context("Invalid player preset ID")?;
                }
                doc["next_id"] = next.into();
            }
        } else if net_sdk.is_some() {
            doc = super::server::document(name, shape);
        }
        // A new 3D game starts with a sky, its light and a finished picture.
        let nodes = doc["nodes"].as_object().context("Missing nodes")?;
        let has = |key: &str| nodes.values().any(|n| !n["components"][key].is_null());
        if dimension == "3d" && !has("rnkit.environment") && !has("rnkit.picture") {
            let id = doc["next_id"].as_u64().context("Missing next_id")?;
            doc["nodes"][id.to_string()] = json!({
                "name":"World", "components":{
                    "rnkit.environment":{"sky":true}, "rnkit.picture":{}
                }
            });
            doc["next_id"] = (id + 1).into();
        }
        let config = json!({"version":1,"package":name,"title":name,"library":library,
            "bundle_id":bundle,"assets":"assets.json","dimension":dimension,"simulation_hz":hz,"android":{}});
        let assets = json!({"version":1,"assets":[{"id":"main","source":"scenes/main.scene","kind":"scene"}]});
        let pack = format!("{}_PACK", name.to_ascii_uppercase().replace('-', "_"));
        let source = super::server::scene_source(include_str!("common.rs.in"), net_sdk.is_some())
            .replace("__PRESENTER__", presenter.trim_end())
            .replace("__PACK_KEY__", &pack);
        let build = include_str!("project-build.rs.in")
            .replace("__PACK_KEY__", &pack)
            .replace("__DIMENSION__", dimension);
        let main = format!(
            "#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = \"windows\")]\nfn main() -> rnkit_game::bevy::app::AppExit {{ {library}::run() }}\n"
        );
        let mut defaults = vec!["scene-window".to_owned()];
        if player {
            defaults.push(format!("scene-physics{dimension}"));
        }
        if touch && dimension == "3d" || net_sdk.is_some() {
            defaults.push("scene-ui".into());
        }
        let cargo = format!(
            "{manifest}\n[[bin]]\nname = \"{name}\"\npath = \"src/main.rs\"\nrequired-features = [\"scene-window\"]\n\n[features]\ndefault = {defaults:?}\nscene-window = [\"rnkit-game/window\", \"rnkit-game/{dimension}\"]\nscene-source = []\npackaged = []\nqa-replay = []\nscene-audio = [\"rnkit-game/audio\"]\nscene-ui = [\"rnkit-game/2d\"]\nscene-physics2d = [\"rnkit-game/physics2d\"]\nscene-physics3d = [\"rnkit-game/physics3d\"]\n\n[build-dependencies]\nserde_json = \"1\"\n"
        );
        let readme = include_str!("project.md.in")
            .replace("__NAME__", name)
            .replace("__DIMENSION__", &dimension.to_ascii_uppercase())
            .replace(
                "__SPRITES__",
                if dimension == "2d" {
                    concat!(include_str!("project-sprites.md.in"), "\n")
                } else {
                    ""
                },
            )
            .replace("__CELL_TICKS__", &(hz / 12).to_string())
            .replace("__HZ__", &hz.to_string())
            .replace(
                "__ROOM__",
                if net_sdk.is_some() {
                    include_str!("multiplayer/readme.md.in")
                } else if player {
                    include_str!("project-player.md.in")
                } else {
                    include_str!("project-motion.md.in")
                }
                .trim_end(),
            )
            .replace("__CONTROLS__", if dimension == "2d" {
                "Move with **A/D** or **←/→**. Dash with **J** or **Left Shift**."
            } else {
                "Move with **WASD** or the **arrow keys**."
            })
            .replace("__FLOOR__", if player {
                "Create a **Dynamic ball** using **Create** or command search. Move it two units to the right to clear the player. Use the existing Floor."
            } else {
                "Use **Create** or command search to add **Fixed floor** and **Dynamic ball** in the same view."
            })
            .replace("__TILES__", if tiles {
                "Select **Floor** in the 2D scene and press **B**. Drag to extend the floor. **1** and **2** are solid. **3** and **4** paint decorations. Press **D** and drag to cut a gap. Undo restores one stroke. Press **Esc** to finish, then **Play** to check your jump. Keep the cells under Player until you are ready to change the spawn point.\n\n"
            } else { "" })
            .replace("__TOUCH__", if touch {
                "Drag **Move** on the left and tap **Jump** with a second finger. In Edit mode, select each HUD node to move or resize it. Use Studio's phone previews to check safe areas."
            } else {
                "To add a movement stick and action buttons, choose **Create → Add touch controls** in Studio and save. For direct Cargo runs with a 3D HUD, enable `scene-ui`."
            })
            .replace("__NODE__", title);
        let pretty = |v: &serde_json::Value| -> Result<String> {
            Ok(serde_json::to_string_pretty(v)? + "\n")
        };
        let mut files = vec![("tests/replay.rs", super::replay::source(library))];
        if player {
            files.push(("checks/walk.input.json", pretty(&walk_script(hz, touch))?));
            files.push((
                "tests/walk.rs",
                include_str!("project-walk.rs.in")
                    .replace("__LIB__", library)
                    .replace(
                        "__SPACE__",
                        if dimension == "2d" {
                            "Planar"
                        } else {
                            "Spatial"
                        },
                    ),
            ));
        }
        if let Some(sdk) = net_sdk {
            super::server::starter(name, dimension, sdk, &mut files);
        }
        files.extend([
            ("Cargo.toml",cargo),("game.json",pretty(&config)?),("assets.json",pretty(&assets)?),
            ("scenes/main.scene",pretty(&doc)?),("src/lib.rs",source),("src/main.rs",main),("build.rs",build),
            ("README.md",readme),(".gitignore","/target/\n/server/data/\n*.scene.recovery\n*.scene.editing\n*.prefab.recovery\n*.prefab.editing\n".into()),
            ("rust-toolchain.toml","[toolchain]\nchannel = \"1.97.1\"\nprofile = \"minimal\"\n".into()),
        ]);
        // Keep a new project's dependencies aligned with the installed SDK.
        // A first build without a populated Cargo cache can resolve normally.
        if let Kit::Checkout(kit) = kit
            && kit.join("Cargo.lock").is_file()
        {
            match starter_lock(kit, &files) {
                Ok(lock) => files.push(("Cargo.lock", lock)),
                Err(error) => eprintln!(
                    "SDK lock seed unavailable ({error}). Cargo will resolve dependencies on the first build."
                ),
            }
        }
        // A collision must leave the existing project intact, even if a
        // second init races this one.
        fs::create_dir(dir).with_context(|| format!("create new directory {}", dir.display()))?;
        for (path, contents) in files {
            let path = dir.join(path);
            fs::create_dir_all(path.parent().unwrap())?;
            let mut f = fs::File::create_new(&path)?;
            std::io::Write::write_all(&mut f, contents.as_bytes())?;
        }
        println!(
            "Created {dimension} RNKit project at {}. Run rnkit game studio --project \"{}\" --with-game and press Run game. See README.md for editing and profiling.",
            dir.display(),
            dir.display()
        );
        if player {
            let keys = if dimension == "2d" {
                "A/D to walk, Shift to dash"
            } else {
                "WASD to walk"
            };
            println!(
                "Player ready. {keys}, Space to jump. Select Player in Studio to tune speed, jump height and the follow camera."
            );
            if tiles {
                println!(
                    "Select Floor in 2D and press B to paint, D to erase, Esc to finish. Press Play to test the changed ground."
                );
            }
            println!(
                "In the project folder run rnkit game test --headless --check walk. To measure the same input on screen run rnkit game profile --input-script checks/walk.input.json."
            );
        }
        if net_sdk.is_some() {
            println!(
                "Run rnkit game server --project \"{}\" --check to verify both clients.",
                dir.display()
            );
        }
        Ok(())
    }
}

/// Resolve only the manifests in an isolated directory. No game or build
/// script runs during init. Never copy an unpruned workspace lock or rewrite
/// a project's existing choices. Offline failure leaves a normal unlocked app.
fn starter_lock(kit: &Path, files: &[(&str, String)]) -> Result<String> {
    let temp = tempfile::tempdir()?;
    let root = temp.path();
    fs::copy(kit.join("Cargo.lock"), root.join("Cargo.lock"))?;
    for (name, contents) in files {
        let manifest = name.ends_with("Cargo.toml");
        if !manifest && !name.ends_with(".rs") {
            continue;
        }
        let file = root.join(name);
        fs::create_dir_all(file.parent().context("starter files directory")?)?;
        fs::write(file, if manifest { contents.as_str() } else { "" })?;
    }
    let output = Command::new("cargo")
        .current_dir(kit)
        .args(["tree", "--offline", "--depth", "0", "--manifest-path"])
        .arg(root.join("Cargo.toml"))
        .output()
        .context("run offline Cargo dependency resolution")?;
    ensure!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
            .lines()
            .find(|s| s.starts_with("error:"))
            .unwrap_or("local registry cache incomplete")
    );
    fs::read_to_string(root.join("Cargo.lock")).context("read generated game lock")
}

/// Walk both ways without permanently leaving the floor. Touch projects
/// exercise actual safe-area widget hit tests, including a two-finger jump.
fn walk_script(hz: u32, touch: bool) -> serde_json::Value {
    let edge = hz / 8;
    let run = hz - 3 * edge;
    let mut steps = Vec::with_capacity(8);
    for direction in [1, -1] {
        steps.push(json!({"ticks": edge}));
        if touch {
            let at = [74 + direction * 51, -74];
            steps.push(json!({"ticks":edge,"pointers":[{"id":1,"phase":"down","at":at}]}));
            steps.push(json!({"ticks":run,"pointers":[
                {"id":2,"phase":"down","at":[-50,-50]},
                {"id":2,"phase":"up","at":[-50,-50]}
            ]}));
            steps.push(json!({"ticks":edge,"pointers":[{"id":1,"phase":"up","at":at}]}));
        } else {
            steps.push(json!({"ticks":edge,"direction":[direction,0]}));
            steps.push(json!({"ticks":run,"direction":[direction,0],"action":true}));
            steps.push(json!({"ticks":edge}));
        }
    }
    json!({"version":1,"hz":hz,"repeat":true,"steps":steps})
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{add, init};
    use toml_edit::DocumentMut;

    fn selection(dir: &Path, args: &str) -> Result<Option<PathBuf>> {
        use crate::game::Options;
        use clap::FromArgMatches;
        let cmd = Options::augment_args(clap::Command::new("game"));
        let matches =
            cmd.try_get_matches_from(std::iter::once("game").chain(args.split_whitespace()))?;
        let mut action = Options::from_arg_matches(&matches)?.action;
        action.select_project(dir)?;
        Ok(match action {
            Action::Server(s) => s.project,
            Action::Build { project, .. }
            | Action::Test(crate::game::TestArgs { project, .. })
            | Action::Profile(crate::game::ProfileArgs { project, .. }) => project,
            _ => panic!("unexpected action"),
        })
    }

    #[test]
    fn selecting_one_check_requires_a_project_and_excludes_sdk_flags() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let root = dir.path();
        assert!(selection(root, "test --check walk").is_err());
        assert!(selection(root, "test --headless").is_err());
        assert!(selection(root, "test --input-script saved.json").is_err());
        fs::write(root.join("Cargo.toml"), "")?;
        fs::write(root.join("game.json"), "{}")?;
        assert_eq!(selection(root, "test --check walk")?.as_deref(), Some(root));
        assert_eq!(
            selection(root, "test --headless --check walk")?.as_deref(),
            Some(root)
        );
        assert_eq!(
            selection(
                root,
                "test --input-script saved.json --expect Jumps=1 --expect Hits=2"
            )?
            .as_deref(),
            Some(root)
        );
        for flags in [
            "--vendor",
            "--check walk",
            "--full",
            "--expect Missing",
            "--expect Jumps=-1",
        ] {
            assert!(
                selection(root, &format!("test --input-script saved.json {flags}")).is_err(),
                "{flags}"
            );
        }
        assert!(selection(root, "test --expect Jumps=1").is_err());
        assert!(selection(root, "test --install-replay").is_err());
        assert!(selection(root, "test --headless --full").is_err());
        assert!(selection(root, "test --check walk --vendor").is_err());
        assert!(selection(root, "test --full --check walk").is_err());
        Ok(())
    }

    #[cfg(any(target_os = "macos", windows))]
    #[test]
    fn local_desktop_and_native_platform_names_work_in_both_commands() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let (native, other) = if cfg!(windows) {
            ("windows", "macos")
        } else {
            ("macos", "windows")
        };
        for name in ["desktop", native] {
            for cmd in ["build", "profile"] {
                assert_eq!(
                    selection(dir.path(), &format!("{cmd} --target {name} --project game"))?,
                    Some(PathBuf::from("game"))
                );
            }
        }
        assert!(selection(dir.path(), &format!("profile --target {other}")).is_err());
        Ok(())
    }

    #[test]
    fn commands_agree_on_the_current_game_and_never_scan_parents() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let root = tmp.path().join("내 게임");
        let sub = root.join("other");
        fs::create_dir_all(&sub)?;
        fs::write(root.join("game.json"), "{}")?;
        let err = selection(&root, "test").unwrap_err();
        assert!(err.to_string().contains("Cargo.toml"));
        assert_eq!(
            selection(&root, "test --project my-folder")?,
            Some(PathBuf::from("my-folder"))
        );
        fs::write(root.join("Cargo.toml"), "")?;
        for args in ["test", "build --target android", "profile", "server"] {
            assert_eq!(
                selection(&root, args)?.as_deref(),
                Some(root.as_path()),
                "{args}"
            );
            assert_eq!(selection(&sub, args)?, None, "{args}");
            assert_eq!(
                selection(&root, &format!("{args} --project my-folder"))?,
                Some(PathBuf::from("my-folder"))
            );
        }
        for args in [
            "profile --verify-motion --frames 330",
            "server --check",
            "server --ticks 2 --port 7821",
            "server --optimized",
        ] {
            assert_eq!(
                selection(&root, args)?.as_deref(),
                Some(root.as_path()),
                "{args}"
            );
            assert!(
                selection(&sub, args)
                    .unwrap_err()
                    .to_string()
                    .contains("--project PATH")
            );
        }
        assert_eq!(selection(&root, "test --vendor")?, None);
        Ok(())
    }

    #[test]
    fn independent_starters_share_the_scene_and_require_no_gallery() -> Result<()> {
        let scratch = tempfile::tempdir()?;
        let kit = scratch.path().join("local sdk");
        for folder in [
            "crates/rnkit-game",
            "vendor/game/bevy_render",
            "vendor/game/bevy_shader",
            "vendor/game/bevy_sprite_render",
            "vendor/game/wgpu-hal",
        ] {
            let lib = kit.join(folder);
            fs::create_dir_all(&lib)?;
            fs::write(lib.join("Cargo.toml"), "")?;
        }
        for (d, dimension, hz, shape) in [
            (Dimension::Flat, "2d", 60, "rectangle"),
            (Dimension::Flat, "2d", 120, "rectangle"),
            (Dimension::Deep, "3d", 120, "box"),
        ] {
            let dir = scratch.path().join(format!("test-{dimension}-{hz}"));
            init(
                &Kit::Checkout(kit.clone()),
                &dir,
                d,
                super::super::Template::Single,
                hz,
            )?;
            let read = |file: &str| fs::read_to_string(dir.join(file));
            let manifest = read("Cargo.toml")?.parse::<DocumentMut>()?;
            assert_eq!(manifest["dependencies"].as_table().unwrap().len(), 1);
            assert_eq!(
                manifest["features"]["scene-window"][1].as_str().unwrap(),
                format!("rnkit-game/{dimension}")
            );
            assert_eq!(
                manifest["features"]["scene-audio"][0].as_str(),
                Some("rnkit-game/audio")
            );
            assert_eq!(
                manifest["features"]["scene-ui"][0].as_str(),
                Some("rnkit-game/2d")
            );
            for dim in ["2d", "3d"] {
                let key = format!("scene-physics{dim}");
                assert_eq!(
                    manifest["features"][&key][0].as_str().unwrap(),
                    format!("rnkit-game/physics{dim}")
                );
            }
            let config: serde_json::Value = serde_json::from_str(&read("game.json")?)?;
            assert_eq!(config["simulation_hz"], hz);
            let assets: serde_json::Value = serde_json::from_str(&read("assets.json")?)?;
            let path = assets["assets"][0]["source"].as_str().unwrap();
            let scene: serde_json::Value = serde_json::from_str(&read(path)?)?;
            assert_eq!(
                scene["nodes"]["1"]["components"]["rnkit.primitive"]["shape"],
                shape
            );
            let guide = read("README.md")?;
            assert!(!guide.contains("__SPRITES__") && !guide.contains("__CELL_TICKS__"));
            let source = read("src/lib.rs")?;
            assert_eq!(guide.contains("**Add image**"), dimension == "2d");
            assert!(source.contains("streaming::packed_sprites"));
            assert!(!source.contains("__PACK_KEY__"));
            if dimension == "2d" {
                assert!(guide.contains(&format!("takes {} ticks.", hz / 12)));
            }
            assert!(
                source.contains(path)
                    && source.contains("ScenePlayer")
                    && source.contains("SceneSounds::clips_from_bundle")
                    && source.contains("SceneSounds::clips_from_project")
                    && !source.contains("__PACK_KEY__")
                    && !source.contains("__PRESENTER__")
            );
            for input in ["", "game.json", "Cargo.toml", path] {
                assert_eq!(
                    add::project_kit(&dir.join(input))?,
                    add::Used::Checkout(kit.canonicalize()?)
                );
            }
            let none = scratch.path().join("override");
            assert!(Kit::of(Some(none), &dir).is_err(), "not a checkout");
            fs::write(dir.join(path), "edits")?;
            assert!(
                init(
                    &Kit::Checkout(kit.clone()),
                    &dir,
                    d,
                    super::super::Template::Single,
                    hz
                )
                .is_err()
            );
            assert_eq!(read(path)?, "edits");
        }
        Ok(())
    }
}

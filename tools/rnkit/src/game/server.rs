//! Explicitly invoked, trusted Cargo projects only. The legacy sample
//! remains available outside a game directory.
use super::{project::game_root, resolve_lock};
use anyhow::{Context, Result, ensure};
use clap::Args;
use std::{
    path::{Path, PathBuf},
    process::Command,
};

#[derive(Args)]
pub(super) struct Server {
    /// Trusted multiplayer project or its game.json. Defaults to the current game.
    #[arg(long)]
    pub project: Option<PathBuf>,
    /// Run two local clients, reconnect one, verify both views and exit.
    #[arg(long)]
    check: bool,
    /// Simulate gameplay packet delay, jitter/loss or a 250ms outage. Works with --check and live play.
    #[arg(long, value_parser = ["delay", "unstable", "outage"])]
    network: Option<String>,
    /// Serve in real time until this many ticks have completed.
    #[arg(long, conflicts_with="check",value_parser=clap::value_parser!(u64).range(1..))]
    ticks: Option<u64>,
    /// Save --check or --ticks results in a new JSON file.
    #[arg(long)]
    report: Option<PathBuf>,
    /// Loopback UDP port (default 7777). A check uses a free port automatically.
    #[arg(long,conflicts_with="check",value_parser=clap::value_parser!(u16).range(1..))]
    port: Option<u16>,
    /// Take encrypted connections from other computers, with a saved position
    /// for every player. Give an address to listen on only one network.
    #[arg(long, conflicts_with_all=["check","network","report","port"], num_args=0..=1, default_missing_value="0.0.0.0:7777")]
    online: Option<std::net::SocketAddr>,
    /// Folder for the online server's key and saves (default server/data).
    #[arg(long, requires = "online")]
    data: Option<PathBuf>,
    /// Use the project's optimized play profile instead of its development build.
    #[arg(long)]
    optimized: bool,
}
pub(super) fn server_manifest(project: &Path) -> Result<PathBuf> {
    let path = game_root(project)
        .with_context(|| format!("expected game.json in {}", project.display()))?;
    let manifest = path.join("server/Cargo.toml");
    ensure!(
        path.join("Cargo.toml").is_file() && manifest.is_file(),
        "no server/Cargo.toml in {}. Create a separate project with rnkit game init my-room --multiplayer or add a server package here.",
        path.display()
    );
    Ok(manifest)
}
pub(super) fn new_report(path: Option<&Path>) -> Result<Option<PathBuf>> {
    let report = path.map(std::path::absolute).transpose()?;
    if let Some(path) = &report {
        ensure!(
            !path.try_exists()?,
            "{} already exists. Choose a new --report file.",
            path.display()
        );
        ensure!(
            path.parent().is_some_and(Path::is_dir),
            "create the parent directory for {}",
            path.display()
        );
    }

    Ok(report)
}

impl Server {
    pub(super) fn needs_project(&self) -> bool {
        self.check
            || self.network.is_some()
            || self.ticks.is_some()
            || self.report.is_some()
            || self.port.is_some()
            || self.optimized
            || self.online.is_some()
    }

    pub fn run(&self, project: &Path) -> Result<()> {
        ensure!(
            self.check || self.ticks.is_some() || self.report.is_none(),
            "choose --check or --ticks to finish a server report"
        );
        let manifest = server_manifest(project)?.canonicalize()?;
        let server = manifest.parent().context("locate server directory")?;
        let report = new_report(self.report.as_deref())?;
        resolve_lock(server)?;
        let mut cmd = Command::new("cargo");
        cmd.current_dir(server)
            .env_remove("RUSTUP_TOOLCHAIN")
            .args(["run", "--locked", "--manifest-path"])
            .arg(&manifest);
        if self.optimized {
            cmd.args(["--profile", "play"]);
        }
        cmd.arg("--");
        if self.check {
            cmd.arg("--check");
        } else if let Some(address) = self.online {
            cmd.arg("--online").arg(address.to_string());
            if let Some(data) = &self.data {
                cmd.arg("--data").arg(std::path::absolute(data)?);
            }
            if let Some(ticks) = self.ticks {
                cmd.arg("--ticks").arg(ticks.to_string());
            }
        } else {
            cmd.arg("--port").arg(self.port.unwrap_or(7777).to_string());
            if let Some(ticks) = self.ticks {
                cmd.arg("--ticks").arg(ticks.to_string());
            }
        }
        if let Some(profile) = &self.network {
            cmd.arg("--network").arg(profile);
        }
        if let Some(path) = report {
            cmd.arg("--report").arg(path);
        }
        let status = cmd
            .status()
            .with_context(|| format!("start {}", manifest.display()))?;
        if !status.success() {
            if self.network.is_some() {
                eprintln!(
                    "Older projects may need --network support in server/src/main.rs. Compare with a fresh 'rnkit game init room-check --multiplayer' and keep your project rules."
                );
            }
            return Err(super::sync::failure(
                server,
                &format!("project server failed ({status}) in {}", server.display()),
            ));
        }
        Ok(())
    }
}
pub fn connect(cmd: &mut Command, project: &Path, port: u16) -> Result<()> {
    let root = project
        .ancestors()
        .find(|dir| dir.join("game.json").is_file())
        .unwrap_or(project);
    server_manifest(root)?;
    cmd.env("RNKIT_GAME_PORT", port.to_string());
    Ok(())
}

pub fn document(name: &str, shape: &str) -> serde_json::Value {
    use serde_json::json;
    let actor = |name: &str, x: f32, color: [u8; 3]| {
        json!({
            "name":name,
            "local":{"translation":[x,0,0]},
            "components":{"rnkit.primitive":{"shape":shape, "color":color}}
        })
    };
    json!({
        "version":1,"name":name,"next_id":4,
        "nodes":{
            "1":actor("Player 1",-1.25,[73,198,182]),
            "2":actor("Player 2",1.25,[255,173,72]),
            "3":{
                "name":"Connection","components":{"rnkit.widget":{
                    "kind":"label","label":"Solo   /   WASD or arrow keys","action":0,
                    "enabled":true,"layer":1,"anchor":[0.5,0],"pivot":[0.5,0],
                    "offset":[0,16],"stretch":[0,0],"size":[272,42],"children":"overlay",
                    "padding":0,"gap":8,"clip":true,"fill":[24,32,46],"accent":[66,199,180],
                    "text_color":[243,249,255],"font_size":15,"opacity":1,"radius":8,"value":1
                }}
            }
        }
    })
}

pub fn scene_source(source: &str, multiplayer: bool) -> String {
    let field = |s: &'static str| if multiplayer { s } else { "" };
    source
        .replace("__ROOM_MODULE__", field("mod multiplayer;\n\n"))
        .replace("__ROOM_WINDOW__\n", field("        if desktop { multiplayer::preview_window(window); }\n"))
        .replace("__ROOM_PREVIEW__", field("    if desktop && let Err(error) = multiplayer::watch_preview(&mut app) {\n        eprintln!(\"Cannot start two-window preview ({error})\");\n        return AppExit::error();\n    }\n"))
        .replace(
            "__LEVEL_STEP__",
            // The server decides when a shared room changes its level.
            if multiplayer {
                ""
            } else {
                "        // Entered a body with a Level exit.\n        if let Some((_, exit)) = self.player.level_exit() {\n            self.curtain.close(&exit.level, exit.change());\n        }\n        if let Some(level) = self.curtain.step(Self::TICK_RATE)\n            && let Err(error) = self.open_level(&level)\n        {\n            eprintln!(\"Cannot open level {level}. {error}\");\n        }\n"
            },
        )
        .replace("__ROOM_FIELD__\n", field("    room: multiplayer::Room,\n"))
        .replace(
            "__ROOM_INIT__",
            field("            room: multiplayer::Room::new(doc)?,\n"),
        )
        .replace(
            "__ROOM_COUNTERS__",
            field("        self.room.counters(values);\n"),
        )
        .replace(
            "__ROOM_STEP__",
            field("        self.room.step(&mut self.player, ctx.input);\n"),
        )
}

pub fn starter(name: &str, dimension: &str, sdk: &str, files: &mut Vec<(&'static str, String)>) {
    let manifest = |suffix: &str, feature: &str| {
        format!(
            r#"[package]
name = "{name}-{suffix}"
version = "0.1.0"
edition = "2024"
publish = false

[dependencies]
rnkit-game = {{ {sdk}, default-features = false, features = ["{feature}"] }}
"#
        )
    };
    let server = format!(
        "{}game-rules = {{ path = \"../rules\", package = \"{name}-rules\" }}\nserde = {{ version = \"1\", features = [\"derive\"] }}\nserde_json = \"1\"\n",
        manifest("server", "net-online")
    );
    let rules = format!(
        "{}serde = {{ version = \"1\", features = [\"derive\"] }}\n",
        manifest("rules", "net")
    );
    let offset = match dimension {
        "2d" => "vec3(x, -y, 0.)",
        _ => "vec3(x, 0., y)",
    };
    files.extend([
        ("server/Cargo.toml", server),
        ("rules/Cargo.toml", rules),
        (
            "src/preview.rs",
            include_str!("multiplayer/preview.rs.in").into(),
        ),
        (
            "server/src/main.rs",
            include_str!("multiplayer/server.rs.in").to_owned(),
        ),
        (
            "rules/src/lib.rs",
            include_str!("multiplayer/rules.rs.in").to_owned(),
        ),
        (
            "src/multiplayer.rs",
            include_str!("multiplayer/client.rs.in").replace("__OFFSET__", offset),
        ),
    ]);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{Dimension, Options, Template, init};
    use std::fs;
    use toml_edit::DocumentMut;

    #[test]
    fn one_opt_in_supports_pair_checks_and_play_in_both_hosts() {
        let cli = || Options::augment_args(clap::Command::new("game"));
        for args in [
            "init room --multiplayer --dimension 3d --hz 120",
            "server",
            "server --check",
            "run --pair",
            "run --pair --network unstable --report summary.json",
            "studio --with-game --pair",
            "studio --with-game --pair --network delay",
            "server --network delay",
            "server --check --network unstable --report test.json",
            "server --ticks 200 --network outage",
            "server --project . --check --report result.json",
            "server --project . --port 7820 --ticks 180",
            "demo --project . --connect",
            "studio --project . --with-game --play --connect 7801",
        ] {
            let args = std::iter::once("game").chain(args.split_whitespace());
            cli().try_get_matches_from(args).unwrap();
        }
        for args in [
            "init room --multiplayer --with-studio",
            "server --project . --port 0",
            "run --network unstable",
            "run --pair --build-only",
            "run --pair --connect",
            "run --report summary.json",
            "studio --pair",
            "studio --with-game --pair --connect",
            "studio --with-game --pair --check",
            "studio --with-game --pair --build-host",
            "server --network slow",
            "server --network",
            "server --check --network delay --network unstable",
            "server --project . --check --ticks 60",
            "server --project . --check --port 7777",
            "studio --project . --connect",
            "demo --connect",
            "demo --project . --connect 65536",
            "demo --project . --connect --race",
        ] {
            assert!(
                cli()
                    .try_get_matches_from(std::iter::once("game").chain(args.split_whitespace()))
                    .is_err(),
                "{args}"
            );
        }
    }

    #[test]
    fn generated_clients_and_headless_servers_share_rules_with_consistent_dimensions() -> Result<()>
    {
        let dir = tempfile::tempdir()?;
        let kit = dir.path().join("local sdk");
        for sub in [
            "crates/rnkit-game",
            "vendor/game/bevy_render",
            "vendor/game/bevy_shader",
            "vendor/game/bevy_sprite_render",
            "vendor/game/wgpu-hal",
        ] {
            fs::create_dir_all(kit.join(sub))?;
            fs::write(kit.join(sub).join("Cargo.toml"), "")?;
        }
        for (dimension, tag, offset) in [
            (Dimension::Flat, "2d", "vec3(x, -y, 0.)"),
            (Dimension::Deep, "3d", "vec3(x, 0., y)"),
        ] {
            let root = dir.path().join(format!("play-{tag}"));
            init(
                &super::super::Kit::Checkout(kit.clone()),
                &root,
                dimension,
                Template::Multiplayer,
                120,
            )?;
            let read = |name: &str| fs::read_to_string(root.join(name));
            let main = read("Cargo.toml")?.parse::<DocumentMut>()?;
            assert_eq!(main["workspace"]["members"].as_array().unwrap().len(), 2);
            let name = format!("play-{tag}-rules");
            for member in ["rules", "server"] {
                let cfg = read(&format!("{member}/Cargo.toml"))?.parse::<DocumentMut>()?;
                let game = &cfg["dependencies"]["rnkit-game"];
                assert_eq!(game["default-features"].as_bool(), Some(false));
                assert_eq!(game["features"].as_array().unwrap().len(), 1);
                let feature = if member == "server" {
                    "net-online"
                } else {
                    "net"
                };
                assert_eq!(game["features"][0].as_str(), Some(feature));
                if member == "server" {
                    assert_eq!(
                        cfg["dependencies"]["game-rules"]["package"].as_str(),
                        Some(name.as_str())
                    );
                }
            }
            assert_eq!(
                main["dependencies"]["game-rules"]["package"].as_str(),
                Some(name.as_str())
            );
            let src = read("src/lib.rs")?;
            assert!(
                src.find("self.room.step(").unwrap()
                    < src.find("self.player.step_context(").unwrap()
            );
            let client = read("src/multiplayer.rs")?;
            assert!(client.contains(r#"doc.find("Player 1")?"#) && client.contains("queue_local"));
            assert!(!client.contains("NodeId(1)"));
            assert!(read("src/multiplayer.rs")?.contains(offset));
            assert!(!read("src/lib.rs")?.contains("__ROOM"));
            let server = read("server/src/main.rs")?;
            for method in ["check_pair", "check_network", "with_network"] {
                assert!(server.contains(method));
            }
            assert!(read("README.md")?.contains("--check --network unstable"));
            assert!(server_manifest(&root.join("game.json"))?.is_file());
            fs::write(root.join("rules/src/lib.rs"), "edited")?;
            assert!(
                init(
                    &super::super::Kit::Checkout(kit.clone()),
                    &root,
                    dimension,
                    Template::Multiplayer,
                    60
                )
                .is_err()
            );
            assert_eq!(read("rules/src/lib.rs")?, "edited");
        }
        Ok(())
    }
}

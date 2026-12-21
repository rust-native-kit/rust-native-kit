//! Files that teach a coding assistant this kit and connect it to the app.
use crate::{Project, Target};
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use std::{fs, path::Path};

/// Between these lines the guide belongs to the kit. The rest is the app's.
const START: &str = "<!-- rnkit guide: `rnkit ai` rewrites the lines below -->";
const END: &str = "<!-- end of the rnkit guide -->";
const POINTER: &str = "@AGENTS.md\n";
/// Claude Code reads the first file, and Cursor the second.
const CONNECTIONS: [&str; 2] = [".mcp.json", ".cursor/mcp.json"];

/// The guide of a new app. The lines above the mark introduce this app.
pub(crate) fn guide(introduced: &str, target: Target) -> String {
    let at = introduced.find("## ").unwrap_or(0);
    let (head, kit) = introduced.split_at(at);
    let kit = kit.trim_end().replace("__FIRST__", target.name());
    format!("{head}{START}\n\n{kit}\n\n{END}\n")
}
fn connection() -> Value {
    json!({"command": "rnkit", "args": ["mcp"]})
}
fn connections() -> String {
    let all = json!({"mcpServers": {"rnkit": connection()}});
    serde_json::to_string_pretty(&all).expect("a settings file") + "\n"
}
/// What a new app gets next to its guide.
pub(crate) fn new_files() -> Vec<(&'static str, String)> {
    let mut files = vec![("CLAUDE.md", POINTER.to_owned())];
    files.extend(CONNECTIONS.map(|path| (path, connections())));
    files
}

fn write(root: &Path, name: &str, old: Option<&str>, new: &str) -> Result<String> {
    if old == Some(new) {
        return Ok(format!("{name} is up to date"));
    }
    let path = root.join(name);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(&path, new).with_context(|| format!("write {name}"))?;
    let verb = if old.is_some() { "Updated" } else { "Added" };
    Ok(format!("{verb} {name}"))
}
fn read(root: &Path, name: &str) -> Result<Option<String>> {
    let path = root.join(name);
    if !path.try_exists()? {
        return Ok(None);
    }
    Ok(Some(
        fs::read_to_string(path).with_context(|| format!("read {name}"))?,
    ))
}

/// Add or refresh the guide and the connections of an app. Lines that the
/// person wrote stay where they are.
pub fn assistant_files(manifest: &Path) -> Result<Vec<String>> {
    let manifest = manifest.canonicalize()?;
    let root = manifest.parent().context("missing app directory")?;
    let project = Project::read(&manifest)?;
    let name = root
        .file_name()
        .map_or("app".into(), |n| n.to_string_lossy());
    let fresh = guide(
        &include_str!("../templates/ai.md")
            .replace("__NAME__", &name)
            .replace("__ENTRY__", "src/lib.rs")
            .replace("__INTRO__", "Screens are the functions marked `#[screen]`."),
        project.first_build(),
    );
    let old = read(root, "AGENTS.md")?;
    let new = match &old {
        None => fresh,
        Some(text) => {
            let part = &fresh[fresh.find(START).expect("the mark")..];
            match (text.find(START), text.find(END)) {
                (Some(from), Some(to)) if from < to => {
                    let rest = text[to + END.len()..].trim_start_matches('\n');
                    let gap = if rest.is_empty() { "" } else { "\n" };
                    format!("{}{part}{gap}{rest}", &text[..from])
                }
                _ => format!("{}\n\n{part}", text.trim_end()),
            }
        }
    };
    let mut done = vec![write(root, "AGENTS.md", old.as_deref(), &new)?];

    let old = read(root, "CLAUDE.md")?;
    let new = match &old {
        None => POINTER.to_owned(),
        Some(text) if text.contains("AGENTS.md") => text.clone(),
        Some(text) => format!("{}\n\n{POINTER}", text.trim_end()),
    };
    done.push(write(root, "CLAUDE.md", old.as_deref(), &new)?);

    for path in CONNECTIONS {
        let old = read(root, path)?;
        let new = match &old {
            None => connections(),
            Some(text) => {
                let mut all: Value = serde_json::from_str(text)
                    .with_context(|| format!("{path} is not valid JSON. Fix it first."))?;
                ensure!(all.is_object(), "{path} must hold a JSON object");
                let servers = &mut all["mcpServers"];
                if servers.is_null() {
                    *servers = json!({});
                }
                ensure!(
                    servers.is_object(),
                    "mcpServers in {path} must be an object"
                );
                if servers["rnkit"].is_null() {
                    servers["rnkit"] = connection();
                    serde_json::to_string_pretty(&all)? + "\n"
                } else {
                    text.clone()
                }
            }
        };
        done.push(write(root, path, old.as_deref(), &new)?);
    }
    Ok(done)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refreshed_commands_follow_the_app_targets() {
        let dir = tempfile::tempdir().unwrap();
        let manifest = dir.path().join("Cargo.toml");
        for target in ["web", "android", "ios", "macos", "windows"] {
            fs::write(
                &manifest,
                format!("[package]\nname='notes'\n[package.metadata.rnkit]\ntargets=['{target}']\n[package.metadata.rnkit.app]\ndisplay_name='Reader'\n"),
            )
            .unwrap();
            assistant_files(&manifest).unwrap();
            let guide = fs::read_to_string(dir.path().join("AGENTS.md")).unwrap();
            assert!(guide.contains(&format!("rnkit check --target {target} --json")));
            assert!(guide.contains(&format!("rnkit dev {target}`")));
            assert!(!guide.contains("__FIRST__"));
            if target != "web" {
                assert!(!guide.contains("rnkit dev web"));
            }
        }
    }

    #[test]
    fn a_refresh_keeps_what_the_person_wrote() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let manifest = root.join("Cargo.toml");
        fs::write(
            &manifest,
            "[package]\nname='notes'\n[package.metadata.rnkit]\ntargets=['web']\n[package.metadata.rnkit.app]\ndisplay_name='Reader'\n",
        )
        .unwrap();
        let text = |name: &str| fs::read_to_string(root.join(name)).unwrap();
        fs::write(root.join("AGENTS.md"), "Our own rules.\n").unwrap();
        fs::write(root.join("CLAUDE.md"), "Speak Korean.\n").unwrap();
        fs::write(
            root.join(".mcp.json"),
            r#"{"mcpServers":{"other":{"command":"x"}}}"#,
        )
        .unwrap();
        assistant_files(&manifest).unwrap();
        assert!(text("AGENTS.md").starts_with("Our own rules.\n\n<!-- rnkit"));
        assert_eq!(text("CLAUDE.md"), "Speak Korean.\n\n@AGENTS.md\n");
        let settings: Value = serde_json::from_str(&text(".mcp.json")).unwrap();
        assert_eq!(settings["mcpServers"]["other"]["command"], "x");
        assert_eq!(settings["mcpServers"]["rnkit"]["args"][0], "mcp");

        let edited = text("AGENTS.md").replace("## Rules", "## Old") + "\nAfter it.\n";
        fs::write(root.join("AGENTS.md"), edited).unwrap();
        assistant_files(&manifest).unwrap();
        let now = text("AGENTS.md");
        assert!(now.contains("## Rules") && !now.contains("## Old"));
        assert!(now.starts_with("Our own rules.") && now.ends_with("\nAfter it.\n"));
        let again = assistant_files(&manifest).unwrap();
        assert!(
            again.iter().all(|line| line.ends_with("up to date")),
            "{again:?}"
        );

        fs::write(root.join(".mcp.json"), "{").unwrap();
        assert!(assistant_files(&manifest).is_err());
        assert_eq!(text(".mcp.json"), "{");
    }
}

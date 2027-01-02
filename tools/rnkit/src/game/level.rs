//! Add a scene to a project and to its asset list in one step. Nothing is
//! compiled, and an existing scene or list entry is never replaced.
use super::project::game_root;
use anyhow::{Context, Result, ensure};
use clap::Args;
use serde_json::{Value, json};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};

#[derive(Args)]
pub(super) struct Level {
    /// ID of the new scene, for example cave. Omit it to list the levels.
    name: Option<String>,
    /// Game directory or game.json.
    #[arg(long, default_value = ".")]
    project: PathBuf,
    /// Start with a copy of this level instead of an empty scene.
    #[arg(long, value_name = "LEVEL", requires = "name")]
    from: Option<String>,
}

fn valid(name: &str) -> bool {
    let word = |b: u8| b.is_ascii_lowercase() || b.is_ascii_digit();
    !name.is_empty()
        && name.len() <= 64
        && name.bytes().all(|b| word(b) || b == b'-' || b == b'_')
        && name.bytes().next().is_some_and(word)
}

struct List {
    path: PathBuf,
    data: Value,
}
impl List {
    fn open(root: &Path) -> Result<Self> {
        let config: Value =
            serde_json::from_slice(&fs::read(root.join("game.json"))?).context("read game.json")?;
        let name = config["assets"]
            .as_str()
            .context("game.json names no asset list. Add \"assets\": \"assets.json\" first.")?;
        let path = root.join(name);
        let data = serde_json::from_slice(
            &fs::read(&path).with_context(|| format!("open {}", path.display()))?,
        )
        .with_context(|| format!("read {}", path.display()))?;
        let list = Self { path, data };
        ensure!(
            list.data["version"] == 1 && list.data["assets"].is_array(),
            "Expected a version 1 asset list in {}",
            list.path.display()
        );
        Ok(list)
    }
    fn assets(&self) -> &[Value] {
        self.data["assets"].as_array().map_or(&[], Vec::as_slice)
    }
    fn scenes(&self) -> impl Iterator<Item = (&str, &str)> {
        self.assets()
            .iter()
            .filter(|a| a["kind"] == "scene")
            .filter_map(|a| Some((a["id"].as_str()?, a["source"].as_str()?)))
    }
}

impl Level {
    pub(super) fn run(&self) -> Result<()> {
        let root = game_root(&self.project).with_context(|| {
            format!(
                "No game.json in {}. Choose a project with --project.",
                self.project.display()
            )
        })?;
        let mut list = List::open(&root)?;
        let Some(name) = &self.name else {
            for (id, source) in list.scenes() {
                println!("{id}  {source}");
            }
            return Ok(());
        };
        ensure!(
            valid(name),
            "Use lowercase letters, digits, - and _ for a level name, for example cave-2."
        );
        ensure!(
            !list.assets().iter().any(|a| a["id"] == name.as_str()),
            "The asset list already has {name}. Choose another name."
        );
        let folder = list.path.parent().context("asset list folder")?.to_owned();
        let source = format!("scenes/{name}.scene");
        let file = folder.join(&source);
        let mut scene = match &self.from {
            Some(from) => {
                let (_, source) = list
                    .scenes()
                    .find(|(id, _)| id == from)
                    .with_context(|| format!("No level named {from}. Run rnkit game level."))?;
                serde_json::from_slice(&fs::read(folder.join(source))?)
                    .with_context(|| format!("read {source}"))?
            }
            None => json!({"version":1,"name":name,"next_id":1,"nodes":{}}),
        };
        scene["name"] = name.as_str().into();
        fs::create_dir_all(file.parent().context("scenes folder")?)?;
        let mut out =
            fs::File::create_new(&file).with_context(|| format!("create {}", file.display()))?;
        writeln!(out, "{}", serde_json::to_string_pretty(&scene)?)?;
        list.data["assets"]
            .as_array_mut()
            .context("asset list")?
            .push(json!({"id": name, "source": source, "kind": "scene"}));
        // The new list appears whole or not at all.
        let saved = (|| -> Result<()> {
            let mut temp = tempfile::NamedTempFile::new_in(&folder)?;
            writeln!(temp, "{}", serde_json::to_string_pretty(&list.data)?)?;
            temp.as_file()
                .set_permissions(fs::metadata(&list.path)?.permissions())?;
            temp.persist(&list.path)?;
            Ok(())
        })();
        if saved.is_err() {
            let _ = fs::remove_file(&file);
        }
        saved.with_context(|| format!("update {}", list.path.display()))?;
        println!("Created {}", file.display());
        println!(
            "Edit it with rnkit game studio --project \"{}\"",
            file.display()
        );
        println!(
            "To get there, give a sensor body a Level exit with Open level set to {name}, or call open_level(\"{name}\")."
        );
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn add(root: &Path, name: &str, from: Option<&str>) -> Result<()> {
        Level {
            name: Some(name.into()),
            project: root.into(),
            from: from.map(Into::into),
        }
        .run()
    }

    #[test]
    fn new_levels_are_listed_and_nothing_existing_changes() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let root = dir.path();
        assert!(add(root, "cave", None).is_err());
        fs::create_dir(root.join("scenes"))?;
        fs::write(
            root.join("game.json"),
            r#"{"version":1,"assets":"assets.json"}"#,
        )?;
        fs::write(
            root.join("assets.json"),
            r#"{"version":1,"assets":[{"id":"main","source":"scenes/main.scene","kind":"scene"},{"id":"ding","source":"ding.ogg","kind":"audio"}]}"#,
        )?;
        let main = r#"{"version":1,"name":"game","next_id":2,"nodes":{"1":{"name":"Box"}}}"#;
        fs::write(root.join("scenes/main.scene"), main)?;
        add(root, "cave", None)?;
        add(root, "tower", Some("main"))?;
        let list = List::open(root)?;
        let names: Vec<_> = list.scenes().map(|s| s.0).collect();
        assert_eq!(names, ["main", "cave", "tower"]);
        assert_eq!(list.assets().len(), 4);
        let tower: Value = serde_json::from_slice(&fs::read(root.join("scenes/tower.scene"))?)?;
        assert_eq!(
            (&tower["name"], &tower["nodes"]["1"]["name"]),
            (&json!("tower"), &json!("Box"))
        );

        let before = fs::read(root.join("assets.json"))?;
        fs::write(root.join("scenes/lost.scene"), "mine")?;
        for (name, from) in [
            ("cave", None),
            ("ding", None),
            ("lost", None),
            ("../up", None),
            ("Cave", None),
            ("", None),
            ("roof", Some("attic")),
        ] {
            assert!(add(root, name, from).is_err(), "{name}");
        }
        assert_eq!(fs::read(root.join("assets.json"))?, before);
        assert_eq!(fs::read(root.join("scenes/lost.scene"))?, b"mine");
        assert_eq!(fs::read(root.join("scenes/main.scene"))?, main.as_bytes());
        assert_eq!(fs::read_dir(root.join("scenes"))?.count(), 4);
        Ok(())
    }
}

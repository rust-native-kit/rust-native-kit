//! Texts that describe behavior, cutscenes, figures and the story. Each is
//! checked as a whole, and a mistake changes nothing.
use super::*;
use rnkit_game::{
    scene::{AssetId, Brain, Cutscene, NodeId, Puppet},
    story::Story,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScriptKind {
    Behavior,
    Cutscene,
    Figure,
}
impl ScriptKind {
    const ALL: [Self; 3] = [Self::Behavior, Self::Cutscene, Self::Figure];
    pub fn title(self) -> &'static str {
        match self {
            Self::Behavior => "Behavior",
            Self::Cutscene => "Cutscene",
            Self::Figure => "Figure",
        }
    }
    pub fn hint(self) -> &'static str {
        match self {
            Self::Behavior => "The first match wins",
            Self::Cutscene => "2 camera \"Shot 1\" over 1",
            Self::Figure => "clip walk 0.7 loop",
        }
    }
    /// The first mistake, as it is shown below the text.
    pub fn check(self, text: &str) -> Result<(), String> {
        match self {
            Self::Behavior => Brain::new(text).validate(),
            Self::Cutscene => Cutscene::new(text).validate(),
            Self::Figure => {
                let clips = text.into();
                let puppet = Puppet {
                    clips,
                    ..Puppet::default()
                };
                puppet.validate()
            }
        }
    }
}
/// A line of a cutscene on the time line of its editor.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CutBar {
    /// Line of the text, from 0.
    pub line: usize,
    pub at: f32,
    pub over: f32,
    /// Camera, movement, and everything else.
    pub row: u8,
}
/// The steps of a cutscene, or none while there is a mistake in it.
pub fn cut_bars(text: &str) -> Vec<CutBar> {
    use rnkit_game::scene::CutStep;
    let lines = Cutscene::new(text).lines().unwrap_or_default();
    let bar = |line: rnkit_game::scene::CutLine| CutBar {
        line: line.line - 1,
        at: line.at,
        over: line.over,
        row: match line.step {
            CutStep::Camera { .. } | CutStep::Follow => 0,
            CutStep::Move(..) | CutStep::Turn(..) | CutStep::Animate(..) => 1,
            _ => 2,
        },
    };
    lines.into_iter().map(bar).collect()
}
/// The same text with another time at the beginning of a line.
pub fn move_cut(text: &str, line: usize, at: f32) -> String {
    let at = (at.max(0.) * 20.).round() / 20.;
    let change = |(i, old): (usize, &str)| {
        if i != line {
            return old.to_owned();
        }
        let start = old.len() - old.trim_start().len();
        let word = old[start..].find(char::is_whitespace);
        let end = word.map_or(old.len(), |n| start + n);
        format!("{}{at}{}", &old[..start], &old[end..])
    };
    let lines: Vec<_> = text.split('\n').enumerate().map(change).collect();
    lines.join("\n")
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Script {
    pub id: NodeId,
    pub kind: ScriptKind,
    pub text: String,
}
/// A story file of the project.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StoryFile {
    pub id: String,
    pub path: PathBuf,
    pub text: String,
}
/// The first mistake in the story if one of its files had this text.
pub fn check_story(files: &[StoryFile], id: &str, text: &str) -> Result<(), String> {
    let all = files.iter().map(|file| {
        let text = if file.id == id { text } else { &file.text };
        (file.id.as_str(), text)
    });
    Story::parse_files(all)
        .map(|_| ())
        .map_err(|e| e.to_string())
}
const FIRST: &str = "# What people say, what there is to find and to do.
item coin \"Coin\"

quest coins \"Three coins\"
  need coin 3

talk hello
  if coins.done
    Anna: Thank you again!
    end
  Anna: Hello! Could you find three coins for me?
  > Of course.
    start coins
  > Not now.
";

impl Editor {
    pub fn scripts(&self) -> Vec<Script> {
        let Some(id) = self.selected() else {
            return Vec::new();
        };
        let Ok(node) = self.history.scene().node(id) else {
            return Vec::new();
        };
        let text = |kind| match kind {
            ScriptKind::Behavior => Some(node.read::<Brain>(Brain::KEY).ok()??.rules),
            ScriptKind::Cutscene => Some(node.read::<Cutscene>(Cutscene::KEY).ok()??.steps),
            ScriptKind::Figure => Some(node.read::<Puppet>(Puppet::KEY).ok()??.clips),
        };
        let all = ScriptKind::ALL.into_iter();
        all.filter_map(|kind| {
            let text = text(kind)?;
            Some(Script { id, kind, text })
        })
        .collect()
    }
    /// Replace the text as one undoable step.
    pub fn edit_script(&mut self, id: NodeId, kind: ScriptKind, text: String) -> Result<()> {
        // Editors may end lines their own way.
        let text = text.replace("\r\n", "\n").replace('\r', "\n");
        let title = match kind {
            ScriptKind::Behavior => return self.edit_brain(id, text),
            ScriptKind::Cutscene => "Edit cutscene",
            ScriptKind::Figure => "Edit figure",
        };
        self.edit(title, move |e| {
            let missing = || {
                let why = format!("Attach a {} first.", kind.title());
                rnkit_game::scene::SceneError::Component(id, why)
            };
            let node = e.node(id)?;
            if kind == ScriptKind::Cutscene {
                let old = node.read::<Cutscene>(Cutscene::KEY)?.ok_or_else(missing)?;
                node.set(Cutscene::KEY, Cutscene { steps: text, ..old })
            } else {
                let old = node.read::<Puppet>(Puppet::KEY)?.ok_or_else(missing)?;
                node.set(Puppet::KEY, Puppet { clips: text, ..old })
            }
        })
    }

    /// Sources are relative to the asset list.
    fn story_root(&self) -> Result<PathBuf> {
        let root = self.project.assets.parent();
        Ok(root.context("Missing project directory")?.to_path_buf())
    }
    pub fn story_files(&self) -> Result<Vec<StoryFile>> {
        let Some(manifest) = self.project.manifest()? else {
            return Ok(Vec::new());
        };
        let root = self.story_root()?;
        let mut all = Vec::new();
        for item in manifest.assets {
            if item.kind != rnkit_asset_compiler::Kind::Story {
                continue;
            }
            let path = project::under(&root, &item.source)?;
            let bytes = rnkit_game::save::read_bounded(&path, Story::BYTES)?;
            all.push(StoryFile {
                id: item.id.to_string(),
                path,
                text: String::from_utf8(bytes).context("A story file is not text")?,
            });
        }
        Ok(all)
    }
    /// Write a story file, if the whole story is still right with it. `old` is
    /// the text that was edited. Somebody else's changes are not overwritten.
    pub fn save_story(&mut self, id: &str, old: &str, text: &str) -> Result<()> {
        let text = text.replace("\r\n", "\n").replace('\r', "\n");
        let files = self.story_files()?;
        let file = files.iter().find(|file| file.id == id);
        let file = file.with_context(|| format!("There is no story {id} in the project"))?;
        ensure!(
            file.text == old,
            "The file changed outside of Studio. Press Reset to read it again."
        );
        check_story(&files, id, &text).map_err(anyhow::Error::msg)?;
        rnkit_game::save::atomic_write(&file.path, text.as_bytes())?;
        Ok(())
    }
    /// Add a story file with an example to the project.
    pub fn add_story(&mut self) -> Result<AssetId> {
        let root = self.story_root()?;
        let list = self.project.assets.clone();
        let known = self.story_files()?;
        let mut numbers = (1..).map(|n| if n == 1 { String::new() } else { n.to_string() });
        let name = numbers
            .find(|n| {
                let id = format!("story{n}");
                let path = root.join(format!("story/{id}.story"));
                !path.exists() && known.iter().all(|file| file.id != id)
            })
            .expect("numbers do not end");
        let id = AssetId::new(format!("story{name}"))?;
        let source = format!("story/{id}.story");
        let text = if known.is_empty() {
            FIRST
        } else {
            "# More of the story.\n"
        };
        std::fs::create_dir_all(root.join("story"))?;
        rnkit_game::save::atomic_write(root.join(&source), text.as_bytes())?;
        // The list keeps what this version of Studio does not know.
        let mut json = if list.try_exists()? {
            let bytes = rnkit_game::save::read_bounded(&list, 8 << 20)?;
            rnkit_game::save::unique_json(&bytes)?
        } else {
            rnkit_game::scene::json!({"version": 1, "assets": []})
        };
        let assets = json.get_mut("assets").and_then(|a| a.as_array_mut());
        let assets = assets.context("The asset list has no assets")?;
        assets.push(rnkit_game::scene::json!({"id": id, "kind": "story", "source": source}));
        let mut text = rnkit_game::save::serde_json::to_string_pretty(&json)?;
        text.push('\n');
        rnkit_game::save::atomic_write(&list, text.as_bytes())?;
        Ok(id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rnkit_game::{TickRate, scene::ScenePlayer};

    #[test]
    fn a_story_is_added_checked_and_saved() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let open = || {
            Editor::open(
                Project::open(dir.path())?,
                ViewMode::Planar,
                TickRate::HZ_60,
            )
        };
        let mut editor = open()?;
        assert!(editor.story_files()?.is_empty());
        assert_eq!(editor.add_story()?.as_str(), "story");
        assert_eq!(editor.add_story()?.as_str(), "story2");
        let files = editor.story_files()?;
        assert_eq!(files.len(), 2);
        let (first, more) = (&files[0].text, "talk more\n  talk hello");
        // One file may use what the other one has.
        editor.save_story("story2", &files[1].text, more)?;
        let error = editor.save_story("story2", more, "talk more\n  talk nobody");
        assert!(error.unwrap_err().to_string().contains("story2 · Line 2"));
        assert_eq!(editor.story_files()?[1].text, more);
        // Another program wrote the file meanwhile.
        std::fs::write(&files[0].path, format!("{first}# changed\n"))?;
        let error = editor.save_story("story", first, "talk hello\n  : Hi.");
        assert!(error.unwrap_err().to_string().contains("outside"));
        Ok(())
    }
    #[test]
    fn a_bar_moves_only_its_own_line() {
        let text = "# intro\n0 camera A\n  1.5 move B 0,1,0 over 2\n4 end";
        let bars = cut_bars(text);
        assert_eq!(bars.len(), 3);
        assert_eq!(
            (bars[1].line, bars[1].at, bars[1].over, bars[1].row),
            (2, 1.5, 2., 1)
        );
        let moved = move_cut(text, 2, 2.26);
        assert_eq!(
            moved,
            "# intro\n0 camera A\n  2.25 move B 0,1,0 over 2\n4 end"
        );
        assert!(cut_bars("0 dance").is_empty());
    }
    #[test]
    fn a_cutscene_is_edited_as_one_step() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let project = Project::open(dir.path())?;
        let mut editor = Editor::open(project, ViewMode::Planar, TickRate::HZ_60)?;
        let id = editor.edit("Add", |e| {
            let id = e.insert("Intro", None)?;
            e.node(id)?.set(Cutscene::KEY, Cutscene::default())?;
            e.select(Some(id));
            Ok(id)
        })?;
        let kind = ScriptKind::Cutscene;
        editor.edit_script(id, kind, "0 move Intro 0,1,0\r\n1 end".into())?;
        assert_eq!(editor.scripts()[0].text, "0 move Intro 0,1,0\n1 end");
        let error = editor.edit_script(id, kind, "0 move Nobody 0,1,0".into());
        assert!(error.unwrap_err().to_string().contains("Nobody"));
        assert!(kind.check("0 dance").is_err());
        ScenePlayer::new(editor.history.scene(), TickRate::HZ_60)?;
        Ok(())
    }
}

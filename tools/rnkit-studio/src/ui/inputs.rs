//! Input selection occupies the existing footer. Opening it must never
//! resize a running game's viewport or cancel a captured stick.
use super::*;
use rnkit_game::InputScript;
use std::{
    fs, io,
    path::{Path, PathBuf},
};

const SUFFIX: &str = ".input.json";
pub(super) const LIMIT: usize = 256;

#[derive(Clone)]
pub(super) struct Choice {
    pub name: String,
    pub script: InputScript,
}

pub(super) fn directory(root: &Path) -> io::Result<PathBuf> {
    let dir = root.join("checks");
    if !fs::symlink_metadata(&dir)?.is_dir() {
        return Err(io::Error::other("Expected a local checks folder."));
    }
    Ok(dir)
}

fn scripts(root: &Path) -> io::Result<Vec<String>> {
    let dir = match directory(root) {
        Ok(dir) => dir,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(e),
    };
    let mut names = Vec::new();
    for (index, entry) in fs::read_dir(dir)?.enumerate() {
        if index >= LIMIT {
            return Err(io::Error::other(
                "Keep up to 256 entries directly inside checks.",
            ));
        }
        let item = entry?;
        let Ok(name) = item.file_name().into_string() else {
            continue;
        };
        if name.len() > SUFFIX.len()
            && name.ends_with(SUFFIX)
            && !name.starts_with('.')
            && !name.chars().any(char::is_control)
            && item.file_type()?.is_file()
        {
            names.push(name);
        }
    }
    names.sort();
    Ok(names)
}

fn read(root: &Path, name: &str, hz: u32) -> io::Result<Choice> {
    if !name.ends_with(SUFFIX) || Path::new(name).file_name().and_then(|s| s.to_str()) != Some(name)
    {
        return Err(io::Error::other("Choose a file directly inside checks."));
    }
    let path = directory(root)?.join(name);
    if !fs::symlink_metadata(&path)?.is_file() {
        return Err(io::Error::other("Choose a regular input file."));
    }
    let script = InputScript::open(path)?;
    script.check_rate(hz)?;
    Ok(Choice {
        name: name.into(),
        script,
    })
}

#[derive(Clone, Copy)]
pub(super) struct Picker {
    slot: Slot,
    run_id: u64,
    rate: u32,
    opened: State<bool>,
    names: State<Vec<String>>,
    position: State<usize>,
    error: State<String>,
}

impl Picker {
    pub fn new(slot: Slot, run_id: u64, rate: u32) -> Self {
        Self {
            slot,
            run_id,
            rate,
            opened: state(|| false),
            names: state(Vec::new),
            position: state(|| 0),
            error: state(String::new),
        }
    }
    fn current(self) -> Option<String> {
        self.names
            .with(|names| names.get(self.position.get()).cloned())
    }
    fn restart(self, choice: Option<Arc<Choice>>, record: bool) {
        if self.slot.id() == Some(self.run_id)
            && let Some(mut run) = self.slot.run.get()
        {
            run.input = choice;
            run.record = record;
            self.slot.restart(run);
        }
    }
    fn load(self) {
        if let Some(name) = self.current() {
            match read(&self.slot.root.get(), &name, self.rate) {
                Ok(input) => self.restart(Some(Arc::new(input)), false),
                Err(e) => self.error.set(format!("{e} • {name}")),
            }
        }
    }
    fn browse(self) {
        let active = self
            .slot
            .run
            .with(|r| r.as_ref()?.input.as_ref().map(|s| s.name.clone()));
        self.error.set(String::new());
        let names = match scripts(&self.slot.root.get()) {
            Ok(names) => names,
            Err(e) => {
                self.error.set(e.to_string());
                Vec::new()
            }
        };
        self.position.set(
            names
                .iter()
                .position(|name| Some(name) == active.as_ref())
                .unwrap_or(0),
        );
        self.names.set(names);
        self.opened.set(true);
    }
    fn move_by(self, n: isize) {
        self.error.set(String::new());
        self.position.set(
            self.position
                .get()
                .saturating_add_signed(n)
                .min(self.names.with(|ns| ns.len().saturating_sub(1))),
        );
    }
    pub fn opened(self) -> bool {
        self.opened.get()
    }
    pub fn button(self) -> impl View {
        platform::tip(
            labeled("Input", Glyph::Game, BLUE),
            "Record game controls, replay checks/*.input.json or return to live controls",
        )
        .width(75)
        .height(23)
        .background(BAR)
        .on_press(move || self.browse())
    }
    pub fn controls(self) -> impl View {
        row! {
            icon("Close input picker",Glyph::Close).height(24).on_press(move || self.opened.set(false)),
            small("Input"),
            icon("Previous input",Glyph::Previous).height(24)
                .enabled(move||self.position.get()>0).on_press(move||self.move_by(-1)),
            text(move ||{
                let error=self.error.get();
                if !error.is_empty(){return error;}
                if let Some(name)=self.current(){
                    format!("{} / {}    {}    •    Restarts this scene",self.position.get()+1,self.names.with(Vec::len),name)
                }else{"Record from tick 0 or add checks/*.input.json.".to_owned()}
            }).font_size(12).lines(1).ellipsis()
                .foreground(move || if self.error.with(String::is_empty) {INK} else {DANGER}).grow(1),
            icon("Next input",Glyph::Next).height(24)
                .enabled(move||self.position.get()+1<self.names.with(Vec::len)).on_press(move||self.move_by(1)),
            icon("Refresh inputs",Glyph::Sync).height(24).on_press(move ||self.browse()),
            separator(),
            platform::tip(labeled("Record",Glyph::Game,DANGER),"Restart and record game controls only. Save a new file in checks/ or discard the take.").width(88).height(24)
                .on_press(move||self.restart(None,true)),
            platform::tip(labeled("Replay input",Glyph::Play,MINT),"Read the selected file again and restart the scene from tick 0").width(115).height(24)
                .enabled(move||self.current().is_some()).on_press(move||self.load()),
            platform::tip(labeled("Live input",Glyph::Game,BLUE),"Restart this scene with keyboard, gamepad or touch controls").width(97).height(24)
                .enabled(move||self.slot.run.with(|r|r.as_ref().is_some_and(|run|run.input.is_some())))
                .on_press(move||self.restart(None,false))
        }.fill_width().gap(8)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_local_project_files_are_offered_and_validation_precedes_restart() -> io::Result<()> {
        let tmp = tempfile::tempdir()?;
        let root = tmp.path();
        assert!(scripts(root)?.is_empty());
        let dir = root.join("checks");
        fs::create_dir(&dir)?;
        let doc = br#"{"version":1,"hz":120,"steps":[{"ticks":5}]}"#;
        fs::write(dir.join("walk.input.json"), doc)?;
        fs::write(dir.join("broken.input.json"), "{}")?;
        fs::write(dir.join("scene.json"), doc)?;
        fs::create_dir(dir.join("nested.input.json"))?;
        #[cfg(unix)]
        std::os::unix::fs::symlink(dir.join("walk.input.json"), dir.join("alias.input.json"))?;
        assert_eq!(scripts(root)?, ["broken.input.json", "walk.input.json"]);
        assert!(read(root, "../other.input.json", 120).is_err());
        assert!(read(root, "alias.input.json", 120).is_err());
        assert!(read(root, "broken.input.json", 120).is_err());
        assert!(read(root, "walk.input.json", 60).is_err());
        let snapshot = read(root, "walk.input.json", 120)?;
        fs::write(dir.join("walk.input.json"), "{}")?;
        assert_eq!(snapshot.script.ticks(), 5);
        assert!(read(root, "walk.input.json", 120).is_err());
        Ok(())
    }
}

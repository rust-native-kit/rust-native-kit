//! Opt-in recording for the running project. A snapshot is copied only when
//! parked. The game thread never opens a file and never waits for a writer.
use super::*;
use rnkit_game::{GameScene, InputScript, RecordingStatus, SceneRunner};
use std::{io::Write, path::Path, sync::Mutex};

#[derive(Default)]
struct Sample {
    status: RecordingStatus,
    script: Option<Result<Arc<InputScript>, String>>,
}

#[derive(Default)]
pub(super) struct Feed(Mutex<Sample>);

impl Feed {
    pub fn publish<S: GameScene>(&self, game: &SceneRunner<S>, parked: bool) {
        let Some(status) = game.recording_status() else {
            return;
        };
        let script = parked.then(|| {
            let result = if status.error.is_some() {
                game.recording_prefix()
            } else {
                game.recording_snapshot()
            };
            result.map(Arc::new).map_err(|e| e.to_string())
        });
        *self.0.lock().unwrap_or_else(|e| e.into_inner()) = Sample { status, script };
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Leave {
    Stop,
    Restart,
    Live,
}

#[derive(Clone, Copy)]
pub(super) struct Take {
    ui: Ui,
    id: u64,
    feed: State<Arc<Feed>>,
    status: State<RecordingStatus>,
    ready: State<Option<Result<Arc<InputScript>, String>>>,
    saved: State<Option<Arc<inputs::Choice>>>,
    message: State<String>,
    leave: State<Option<Leave>>,
    saving: State<bool>,
    recover: State<bool>,
    copied: State<bool>,
}

impl Take {
    pub fn new(ui: Ui, id: u64) -> Self {
        Self {
            ui,
            id,
            feed: state(|| Arc::new(Feed::default())),
            status: state(RecordingStatus::default),
            ready: state(|| None),
            saved: state(|| None),
            message: state(String::new),
            leave: state(|| None),
            saving: state(|| false),
            recover: state(|| false),
            copied: state(|| false),
        }
    }
    pub fn feed(self) -> Arc<Feed> {
        self.feed.get()
    }
    pub fn busy(self) -> bool {
        self.saving.get()
    }
    fn active(self) -> bool {
        self.saving.is_alive() && self.ui.game.id() == Some(self.id)
    }

    pub fn receive(self, parked: bool) {
        let (status, script) = self.feed.with(|feed| {
            let mut s = feed.0.lock().unwrap_or_else(|e| e.into_inner());
            // An earlier live callback can reach the UI after a newer
            // pause was published. Only the pause may consume its snapshot.
            (s.status, if parked { s.script.take() } else { None })
        });
        if self.status.get().ticks != status.ticks {
            self.message.set_if_changed(String::new());
            self.saved.set(None);
            self.copied.set(false);
        }
        self.status.set_if_changed(status);
        if parked {
            self.ready.set(script);
            if self.busy() {
                self.write();
            }
        }
    }
    pub fn resume(self) {
        self.ready.set(None);
        self.leave.set(None);
        self.copied.set(false);
        self.message.set(String::new());
        self.saved.set(None);
    }
    pub fn request(self, paused: bool, partial: bool, pause: impl FnOnce()) {
        if !self.active() || self.busy() {
            return;
        }
        // A take may hit a limit between the button press and pause. A
        // complete-save request must never silently become a partial save.
        self.recover.set(partial);
        self.saving.set(true);
        self.leave.set(None);
        self.message.set(String::new());
        if paused {
            self.write();
        } else {
            pause();
        }
    }
    fn fail(self, why: String) {
        self.saving.set(false);
        self.message.set(why);
    }
    fn write(self) {
        if self.failed() && !self.recover.get() {
            return self.fail("Recording stopped. Choose Save part to keep earlier ticks.".into());
        }
        let script = match self.ready.get() {
            Some(Ok(script)) => script,
            Some(Err(e)) => return self.fail(e),
            None => return self.fail("Pause the game and try saving again.".into()),
        };
        let copy = script.clone();
        let root = self.ui.game.root.get();
        let notify = rust_native::callback(move |result: Result<String, String>| {
            if !self.active() {
                return;
            }
            match result {
                Ok(name) => {
                    let input = inputs::Choice {
                        name,
                        script: (*copy).clone(),
                    };
                    self.saved.set(Some(Arc::new(input)));
                    self.saving.set(false);
                }
                Err(e) => self.fail(e),
            }
        });
        if let Err(e) = std::thread::Builder::new()
            .name("studio-input-save".into())
            .spawn(move || {
                let result = save(&root, &script).map_err(|e| format!("Cannot save input • {e}"));
                notify.call(result);
            })
        {
            self.fail(format!("Cannot start input writer • {e}"));
        }
    }
    fn restart(self, record: bool, choice: Option<Arc<inputs::Choice>>) {
        let slot = self.ui.game;
        if self.active()
            && !self.busy()
            && let Some(mut run) = slot.run.get()
        {
            run.input = choice;
            run.record = record;
            slot.restart(run);
        }
    }
    pub fn ask(self, what: Leave) {
        if !self.active() || self.busy() {
            return;
        }
        if self.saved.with(Option::is_some) {
            self.finish(what);
        } else {
            self.leave.set(Some(what));
        }
    }
    fn finish(self, what: Leave) {
        if !self.active() || self.busy() {
            return;
        }
        match what {
            Leave::Stop => self.ui.game.stop(
                self.ui,
                self.id,
                format!("Project game stopped • Tick {}", self.status.get().ticks),
            ),
            Leave::Restart => self.restart(true, None),
            Leave::Live => self.restart(false, None),
        }
    }
    pub fn badge(self) -> &'static str {
        if self.saved.with(Option::is_some) {
            "SAVED"
        } else if self.status.get().error.is_some() {
            "STOP"
        } else if self.ready.with(Option::is_some) {
            "PAUSE"
        } else {
            "REC"
        }
    }
    pub fn color(self) -> Color {
        if self.saved.with(Option::is_some) {
            MINT
        } else if self.status.get().error.is_some() {
            DANGER
        } else if self.ready.with(Option::is_some) {
            TEXT
        } else {
            DANGER
        }
    }
    pub fn failed(self) -> bool {
        self.status.get().error.is_some()
    }
    fn label(self) -> String {
        let status = self.status.get();
        if self.busy() {
            return "Saving input…".into();
        }
        if self.copied.get() {
            return "Copied • Run in the project folder after saving the scene".into();
        }
        let message = self.message.get();
        if !message.is_empty() {
            return message;
        }
        if let Some(c) = self.saved.get() {
            if self.failed() {
                return format!(
                    "Saved checks/{} • first {} ticks only",
                    c.name,
                    c.script.ticks()
                );
            }
            return format!("Saved checks/{}", c.name);
        }
        if let Some(text) = status.error {
            return match status.recoverable_ticks {
                0 => format!(
                    "{} • No complete ticks",
                    text.split('.').next().unwrap_or(text)
                ),
                ticks => format!(
                    "First {ticks} ticks available • {}",
                    text.split('.').next().unwrap_or(text)
                ),
            };
        }
        if self.leave.with(Option::is_some) {
            return "Unsaved take. Save or discard?".into();
        }
        if status.contacts != 0 {
            return "Release touches before saving".into();
        }
        format!(
            "{} / {} changes    •    {:.1} / 24 KiB",
            status.steps,
            InputScript::MAX_RECORDING_STEPS,
            status.bytes as f32 / 1024.
        )
    }
    pub fn controls(
        self,
        available: impl Fn() -> bool + Clone + 'static,
        save: impl Fn(bool) + Clone + 'static,
    ) -> impl View {
        row!{
            text(move||format!("Tick {}",self.saved.get().map_or_else(||self.status.get().ticks,|s|s.script.ticks()))).font_size(12).foreground(INK),
            separator(),
            text(move||self.label()).font_size(12).lines(1).ellipsis()
                .foreground(move||if self.saved.with(Option::is_some){MINT}else if self.failed() || !self.message.with(String::is_empty){DANGER}else{TEXT}).grow(1),
            when(move||self.saved.with(Option::is_some),move||platform::tip(labeled("Copy test",Glyph::Copy,BLUE),"Copy a command to replay on the last saved scene. Run it in your project folder.")
                .width(100).height(24).on_press(move||if let Some(choice)=self.saved.get(){
                    // Only our own take-NNN.input.json name is used here.
                    rust_native::device::clipboard::copy(format!("rnkit game test --input-script checks/{}",choice.name));
                    self.copied.set(true);
                })),
            when(move||self.saved.with(Option::is_some),move||labeled("Replay take",Glyph::Play,MINT)
                .on_press(move||if let Some(choice)=self.saved.get(){self.restart(false,Some(choice));}))
                .otherwise(move||{
                    let save=save.clone();
                    let available=available.clone();
                    let recover=save.clone();
                    let allow_recovery=available.clone();
                    when(move||self.failed(),move||{
                        let recover=recover.clone();
                        let allow=allow_recovery.clone();
                        platform::tip(labeled("Save part",Glyph::Save,BLUE),"Only keep complete ticks up through the last released touch before recording stopped")
                        .enabled(move||allow() && !self.busy() && self.status.get().recoverable_ticks>0)
                        .on_press(move||recover(true))
                    }).otherwise(move||{
                        let save=save.clone();
                        let available=available.clone();
                        platform::tip(labeled("Save input",Glyph::Save,BLUE),"Pause and save this run as a new checks/*.input.json file")
                        .enabled(move||available() && !self.busy() && self.status.with(|v|v.ticks>0 && v.contacts==0 && v.error.is_none()))
                        .on_press(move||save(false))
                    }).height(24)
                }).width(118).height(24),
            when(move||self.leave.with(Option::is_some),move||row!{
                caption("Keep take").width(82).height(24).on_press(move||self.leave.set(None)),
                caption("Discard take").width(101)
                .height(24).foreground(DANGER).on_press(move||if let Some(what)=self.leave.get(){self.finish(what);})
            }.gap(6)).otherwise(move||labeled("Live input",Glyph::Game,BLUE).height(24)
                .enabled(move||!self.busy()).on_press(move||self.ask(Leave::Live)))
        }.gap(9).fill_width()
    }
}

fn save(root: &Path, script: &InputScript) -> std::io::Result<String> {
    let dir = root.join("checks");
    match std::fs::create_dir(&dir) {
        Ok(()) => {}
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
        Err(e) => return Err(e),
    }
    let dir = inputs::directory(root)?;
    let count = std::fs::read_dir(&dir)?.take(inputs::LIMIT).count();
    if count >= inputs::LIMIT {
        return Err(std::io::Error::other(
            "Make room in checks/ before saving another input.",
        ));
    }
    let mut temp = tempfile::Builder::new()
        .prefix(".take-")
        .tempfile_in(&dir)?;
    let bytes = serde_json::to_vec(script)?;
    temp.write_all(&bytes)?;
    temp.as_file().sync_all()?;
    if InputScript::open(temp.path())? != *script {
        return Err(std::io::Error::other("The saved input did not round-trip."));
    }
    for i in 1..=inputs::LIMIT {
        let name = format!("take-{i:03}.input.json");
        match temp.persist_noclobber(dir.join(&name)) {
            Ok(_) => return Ok(name),
            Err(e) if e.error.kind() == std::io::ErrorKind::AlreadyExists => temp = e.file,
            Err(e) => return Err(e.error),
        }
    }
    Err(std::io::Error::other("Choose an empty slot in checks/."))
}

#[cfg(test)]
mod tests {
    use super::*;
    use rnkit_game::inspect::{InputStep, RecordedControls};

    fn sample() -> InputScript {
        let step = InputStep {
            ticks: 65,
            direction: [0., 1.],
            action: true,
            secondary: false,
            reset: false,
            pointers: vec![],
        };
        InputScript::from_recording(120, vec![step], vec![RecordedControls::default()]).unwrap()
    }

    #[test]
    fn two_writers_preserve_existing_checks_and_use_distinct_take_numbers() -> std::io::Result<()> {
        let tmp = tempfile::tempdir()?;
        let root = tmp.path();
        let dir = root.join("checks");
        std::fs::create_dir(&dir)?;
        let prior = dir.join("take-001.input.json");
        std::fs::write(&prior, "in progress")?;
        let names = std::thread::scope(|s| {
            let a = s.spawn(|| save(root, &sample()).unwrap());
            let b = s.spawn(|| save(root, &sample()).unwrap());
            let mut files = [a.join().unwrap(), b.join().unwrap()];
            files.sort();
            files
        });
        assert_eq!(names, ["take-002.input.json", "take-003.input.json"]);
        assert_eq!(std::fs::read_to_string(prior)?, "in progress");
        for name in names {
            assert_eq!(InputScript::open(dir.join(name))?, sample());
        }
        assert_eq!(std::fs::read_dir(dir)?.count(), 3);
        Ok(())
    }

    #[test]
    fn write_failures_leave_the_recording_available_for_retry() -> std::io::Result<()> {
        let root = tempfile::tempdir()?;
        let script = sample();
        let dir = root.path().join("checks");
        std::fs::write(&dir, "existing file")?;
        assert!(save(root.path(), &script).is_err());
        assert_eq!(std::fs::read_to_string(&dir)?, "existing file");
        let other = tempfile::tempdir()?;
        let name = save(other.path(), &script)?;
        assert_eq!(
            InputScript::open(other.path().join("checks").join(name))?,
            script
        );
        Ok(())
    }
    #[cfg(unix)]
    #[test]
    fn symlinked_folder_cannot_redirect_a_recording() -> std::io::Result<()> {
        let project = tempfile::tempdir()?;
        let other = tempfile::tempdir()?;
        std::os::unix::fs::symlink(other.path(), project.path().join("checks"))?;
        assert!(save(project.path(), &sample()).is_err());
        assert_eq!(std::fs::read_dir(other.path())?.count(), 0);
        Ok(())
    }
}

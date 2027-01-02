//! Only the separate play session owns an audio graph. Disk I/O, decoding,
//! device setup, monitoring and teardown never run in the viewport update.
use super::*;
use anyhow::Context;
use rnkit_game::audio::{self, Audio, DeviceStatus, Sound, SoundBank};
use rnkit_studio::Project;
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::atomic::{AtomicBool, Ordering},
    thread::{self, JoinHandle},
    time::Duration,
};

type Palette = BTreeMap<AssetId, Sound>;
type Reply = Arc<Mutex<Option<Result<(Audio, Palette)>>>>;

fn load(
    project: &Project,
    ids: BTreeSet<AssetId>,
    cancel: &AtomicBool,
) -> Result<(SoundBank, Palette)> {
    let mut budget = rnkit_game::assets::ClipBudget::default();
    ensure!(
        ids.len() <= budget.clips_left,
        "Preview supports up to {} different clips at once",
        budget.clips_left
    );
    let paths = project.sound_paths(ids)?;
    let mut bank = SoundBank::default();
    let mut palette = Palette::new();
    for (id, file) in paths {
        ensure!(!cancel.load(Ordering::Acquire), "Preview cancelled");
        let clip = budget
            .load_file(&file)
            .with_context(|| format!("Decode {id}"))?;
        palette.insert(id, bank.add(clip, 256));
    }
    Ok((bank, palette))
}

// Keep the non-Send CPAL stream on its owning thread. The host pause signal
// is sampled directly by the callback even when AppKit parks the viewport.
fn run(
    project: Project,
    ids: BTreeSet<AssetId>,
    hidden: Arc<AtomicBool>,
    cancel: &AtomicBool,
    reply: &Reply,
) -> Result<()> {
    use rnkit_game::bevy::prelude::{App, AssetPlugin, MinimalPlugins, TransformPlugin};
    let (bank, palette) = load(&project, ids, cancel)?;
    if cancel.load(Ordering::Acquire) {
        return Ok(());
    }
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default(), TransformPlugin));
    audio::prepare_view(&mut app, hidden);
    let output = audio::install(&mut app, bank, 32)?;
    output.suspend(true);
    app.finish();
    app.cleanup();
    let start = Instant::now();
    while !cancel.load(Ordering::Acquire) {
        app.update();
        let status = app.world().resource::<DeviceStatus>();
        if let Some(message) = &status.last_error {
            anyhow::bail!("Audio device unavailable ({message})");
        }
        if status.running && output.stats().frames > 0 {
            break;
        }
        ensure!(
            start.elapsed() < Duration::from_secs(5),
            "Timed out opening the preview output"
        );
        thread::park_timeout(Duration::from_millis(8));
    }
    if cancel.load(Ordering::Acquire) {
        return Ok(());
    }
    *reply.lock().unwrap_or_else(|e| e.into_inner()) = Some(Ok((output, palette)));
    while !cancel.load(Ordering::Acquire) {
        thread::park_timeout(Duration::from_millis(50));
        if !cancel.load(Ordering::Acquire) {
            app.update();
        }
    }
    Ok(())
}

struct Worker {
    cancel: Arc<AtomicBool>,
    thread: JoinHandle<()>,
    reply: Reply,
}
impl Worker {
    fn start(project: Project, ids: BTreeSet<AssetId>, hidden: Arc<AtomicBool>) -> Result<Self> {
        let cancel = Arc::new(AtomicBool::new(false));
        let reply: Reply = Arc::default();
        let stopped = cancel.clone();
        let result = reply.clone();
        let thread = thread::Builder::new()
            .name("rnkit-studio-sound".into())
            .spawn(move || {
                if let Err(error) = run(project, ids, hidden, &stopped, &result) {
                    *result.lock().unwrap_or_else(|e| e.into_inner()) = Some(Err(error));
                }
            })?;
        Ok(Self {
            cancel,
            thread,
            reply,
        })
    }
    fn stop(&self) {
        self.cancel.store(true, Ordering::Release);
        self.thread.thread().unpark();
    }
}

#[derive(Default)]
pub(super) struct Preview {
    pub(super) hidden: Arc<AtomicBool>,
    attempted: bool,
    worker: Option<Worker>,
    active: Option<(Audio, SceneSounds)>,
}

impl Preview {
    pub(super) fn status(&self) -> String {
        self.active.as_ref().map_or_else(String::new, |(a, _)| {
            let s = a.stats();
            if a.online() {
                format!("   /   Audio {} • {} Hz", s.active, s.output_rate)
            } else {
                "   /   Audio offline".to_owned()
            }
        })
    }
    pub(super) fn stop(&mut self) {
        if let Some((output, _)) = self.active.take() {
            output.suspend(true);
        }
        if let Some(w) = &self.worker {
            w.stop();
        }
        self.attempted = false;
    }

    /// False holds the first tick while its first sounds are being prepared.
    /// Failed playback is reported once and never blocks the visual preview.
    pub(super) fn update(&mut self, editor: &Editor) -> Result<bool> {
        if self
            .worker
            .as_ref()
            .is_some_and(|w| w.cancel.load(Ordering::Acquire))
        {
            if !self.worker.as_ref().unwrap().thread.is_finished() {
                return Ok(editor.playback() != Playback::Playing);
            }
            let _ = self.worker.take().unwrap().thread.join();
        }
        if editor.playback() != Playback::Playing {
            if let Some((output, _)) = &self.active {
                output.suspend(true);
            }
            return Ok(true);
        }
        if !self.attempted {
            self.attempted = true;
            let ids: BTreeSet<_> = editor
                .player()
                .sound_sources()
                .map(|(_, s)| s.clip.id.clone())
                .collect();
            if ids.is_empty() {
                return Ok(true);
            }
            self.worker = Some(Worker::start(
                editor.project.clone(),
                ids,
                self.hidden.clone(),
            )?);
        }
        if self.active.is_none()
            && let Some(w) = &self.worker
        {
            let reply = w.reply.lock().unwrap_or_else(|e| e.into_inner()).take();
            let Some(reply) = reply else {
                if w.thread.is_finished() {
                    w.stop();
                    anyhow::bail!("Audio worker stopped before playback");
                }
                return Ok(false);
            };
            let (output, clips) = reply.inspect_err(|_| w.stop())?;
            let sounds = SceneSounds::bind(editor.player(), &clips).inspect_err(|_| w.stop())?;
            self.active = Some((output, sounds));
        }
        if self.active.is_some() && self.worker.as_ref().is_some_and(|w| w.thread.is_finished()) {
            self.stop();
            self.attempted = true;
            anyhow::bail!("Preview output stopped unexpectedly");
        }
        if let Some((output, sounds)) = &mut self.active {
            let result = sounds.sync(editor.player(), output);
            output.suspend(false);
            // Temporary output loss drops stale one-shots but the device
            // monitor must stay alive to resume loops on reconnection.
            if let Err(error) = result
                && !matches!(
                    error,
                    audio::AudioError::QueueFull | audio::AudioError::Offline
                )
            {
                // Report one recoverable failure; the graphics transport stays live.
                self.stop();
                self.attempted = true;
                return Err(error.into());
            }
        }
        Ok(true)
    }
}

impl Drop for Preview {
    fn drop(&mut self) {
        self.stop();
        if let Some(worker) = self.worker.take() {
            let _ = worker.thread.join();
        }
    }
}

#[cfg(test)]
#[path = "../../tests/support/silence.rs"]
mod silence;

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> (tempfile::TempDir, Editor) {
        let temp = tempfile::tempdir().unwrap();
        silence::write(temp.path()).unwrap();
        let project = Project::open(temp.path()).unwrap();
        let mut editor = Editor::open(project, ViewMode::Spatial, TickRate::HZ_120).unwrap();
        editor.add(None, false).unwrap();
        (temp, editor)
    }

    fn attach(editor: &mut Editor) {
        let mut prop = editor.inspect().unwrap().unwrap();
        let mut src = SoundSource::new(AssetId::new("test.silent").unwrap());
        src.settings.looping = true;
        src.settings.spatial = true;
        prop.sound = Some(src);
        editor.apply(prop).unwrap();
    }
    #[test]
    fn dropping_an_offline_one_shot_does_not_shut_down_preview_recovery() {
        use rnkit_game::bevy::prelude::{App, AssetPlugin, MinimalPlugins, TransformPlugin};
        let (_temp, mut editor) = fixture();
        let mut props = editor.inspect().unwrap().unwrap();
        let id = AssetId::new("test.silent").unwrap();
        props.sound = Some(SoundSource::new(id.clone()));
        editor.apply(props).unwrap();
        editor.play().unwrap();
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default(), TransformPlugin));
        let mut preview = Preview::default();
        audio::prepare_view(&mut app, preview.hidden.clone());
        app.world_mut()
            .resource_mut::<audio::DevicePolicy>()
            .enabled = false;
        let mut bank = SoundBank::default();
        let sounds = SceneSounds::prepare(editor.player(), &mut bank, |_| {
            audio::Clip::from_pcm(48000, vec![[0.; 2]; 64])
        })
        .unwrap();
        let control = audio::install(&mut app, bank, 32).unwrap();
        app.finish();
        app.cleanup();
        app.update();
        assert!(!control.online());
        preview.active = Some((control.clone(), sounds));
        preview.attempted = true;
        for _ in 0..3 {
            assert!(preview.update(&editor).unwrap());
            assert!(preview.active.is_some());
        }
        assert!(preview.status().contains("offline"));
        assert_eq!(control.stats().started, 0);
        assert!(!control.bank_released());
    }

    #[test]
    fn silent_scene_never_starts_a_worker_and_corruption_only_disables_sound() {
        let (temp, mut editor) = fixture();
        let mut preview = Preview::default();
        editor.play().unwrap();
        for _ in 0..120 {
            assert!(preview.update(&editor).unwrap());
        }
        assert!(preview.worker.is_none() && preview.active.is_none());
        preview.stop();
        editor.stop();
        attach(&mut editor);
        std::fs::write(temp.path().join("silent.wav"), b"corrupt").unwrap();
        editor.play().unwrap();
        let before = Instant::now();
        loop {
            match preview.update(&editor) {
                Err(error) => {
                    assert!(format!("{error:#}").contains("Decode test.silent"));
                    break;
                }
                Ok(false) => {}
                Ok(true) => panic!("unexpected playback"),
            }
            assert!(before.elapsed() < Duration::from_secs(5));
            thread::sleep(Duration::from_millis(5));
        }
        assert!(preview.active.is_none());
        editor.advance(Default::default());
        assert_eq!(editor.player().ticks(), 1);
    }
    #[test]
    #[ignore = "opens the default output device with a silent project"]
    fn preview_starts_on_play_follows_window_and_releases_each_output() {
        fn until(mut f: impl FnMut() -> bool) {
            let start = Instant::now();
            while !f() {
                assert!(start.elapsed() < Duration::from_secs(8), "Preview stalled");
                thread::sleep(Duration::from_millis(5));
            }
        }
        let (_temp, mut editor) = fixture();
        attach(&mut editor);
        let mut preview = Preview::default();
        let mut retained = Vec::new();
        for _ in 0..5 {
            editor.play().unwrap();
            until(|| preview.update(&editor).unwrap());
            let control = preview.active.as_ref().unwrap().0.clone();
            until(|| control.stats().active == 1 && control.stats().frames >= 4096);
            assert!(!control.suspended());
            editor.pause().unwrap();
            preview.update(&editor).unwrap();
            assert!(control.suspended());
            preview.hidden.store(true, Ordering::Release);
            editor.play().unwrap();
            preview.update(&editor).unwrap();
            assert!(control.suspended());
            let paused = control.stats().suspended_frames;
            until(|| control.stats().suspended_frames >= paused + 4096);
            preview.hidden.store(false, Ordering::Release);
            assert!(!control.suspended());
            let count = control.stats().frames;
            until(|| control.stats().frames >= count + 4096);
            assert_eq!(control.stats().started, 1);
            editor.stop();
            preview.stop();
            until(|| {
                preview.update(&editor).unwrap();
                preview.worker.is_none()
            });
            assert!(!control.online());
            until(|| control.bank_released());
            retained.push(control);
        }
        assert!(retained.iter().all(|a| !a.online()));
    }
}

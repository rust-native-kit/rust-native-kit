//! A linked project gets its own native surface and world for each run.
//! The editor stays mounted with its original history, camera and selection.
use super::*;
#[cfg(feature = "project-runtime")]
#[path = "inputs.rs"]
mod inputs;
#[cfg(feature = "project-runtime")]
#[path = "game_record.rs"]
mod recording;
use rnkit_game::{bevy::prelude::KeyCode, scene::SceneDocument};
type Keys = Rc<dyn Fn(KeyCode, bool)>;
use std::{rc::Rc, sync::Arc};

pub(super) type Factory = Rc<dyn Fn(Arc<SceneDocument>, Ui, u64) -> rust_native::Node>;

#[derive(Clone)]
struct Run {
    id: u64,
    document: Arc<SceneDocument>,
    #[cfg(feature = "project-runtime")]
    input: Option<Arc<inputs::Choice>>,
    #[cfg(feature = "project-runtime")]
    record: bool,
}

#[derive(Clone, Copy)]
pub(super) struct Slot {
    factory: Option<State<Factory>>,
    cargo_project: bool,
    #[cfg(feature = "project-runtime")]
    root: State<std::path::PathBuf>,
    #[cfg(feature = "project-runtime")]
    profiler_open: State<bool>,
    #[cfg(feature = "project-runtime")]
    profiler_budget: State<u32>,
    run: State<Option<Run>>,
    keys: State<Option<Keys>>,
    counter: State<u64>,
}
impl Slot {
    pub(super) fn new(factory: Option<Factory>, _root: std::path::PathBuf) -> Self {
        Self {
            cargo_project: _root.join("Cargo.toml").is_file(),
            #[cfg(feature = "project-runtime")]
            root: state(|| _root),
            #[cfg(feature = "project-runtime")]
            profiler_open: state(|| false),
            #[cfg(feature = "project-runtime")]
            profiler_budget: state(|| 0),
            factory: factory.map(|f| state(|| f)),
            run: state(|| None),
            keys: state(|| None),
            counter: state(|| 0),
        }
    }
    pub(super) fn available(self) -> bool {
        self.factory.is_some()
    }
    fn id(self) -> Option<u64> {
        self.run.with(|run| run.as_ref().map(|r| r.id))
    }
    pub(super) fn active(self) -> bool {
        self.id().is_some()
    }
    pub(super) fn key(self, name: &str, pressed: bool, repeat: bool) -> bool {
        let Some(key) = super::keymap::game_key(name) else {
            return false;
        };
        if !repeat && let Some(send) = self.keys.get() {
            send(key, pressed);
        }
        true
    }
    fn restart(self, mut run: Run) {
        self.keys.set(None);
        let id = self.counter.get().wrapping_add(1);
        self.counter.set(id);
        run.id = id;
        self.run.set(Some(run));
    }
    pub(super) fn open(self, ui: Ui, document: Arc<SceneDocument>) {
        if !self.available() || self.active() || !ui.editing() {
            return;
        }
        ui.keys.popup.set(None);
        ui.sender.with(|h| h.set_render_mode(RenderMode::Paused));
        self.restart(Run {
            id: 0,
            document,
            #[cfg(feature = "project-runtime")]
            input: None,
            #[cfg(feature = "project-runtime")]
            record: false,
        });
    }
    #[cfg(feature = "project-runtime")]
    fn stop(self, ui: Ui, id: u64, message: String) {
        if self.id() == Some(id) {
            self.keys.set(None);
            self.run.set(None);
            ui.sender.with(|h| {
                h.set_render_mode(RenderMode::OnDemand);
                h.request_frame();
            });
            ui.report(message);
        }
    }
}

pub(super) fn launch(ui: Ui) -> impl View {
    let (title, tint, width) = if ui.game.available() {
        ("Run game", MINT, 95)
    } else {
        ("Game setup", BLUE, 108)
    };
    actions::tooltip(labeled(title, Glyph::Game, tint), ui, title)
        .width(width)
        .height(28)
        .background(BAR)
        .enabled(move || !ui.game.available() || ui.editing() && !ui.snapshot.with(|v| v.importing))
        .on_press(move || ui.dispatch(keymap::Action::RunGame))
}

/// Never interpolate a project path into a shell command. The user opens
/// a terminal in their chosen directory and opts in to compiling local code.
pub(super) fn setup(ui: Ui) -> impl View {
    let (heading, instructions, command, detail) = if ui.game.cargo_project {
        (
            "Run your Rust game",
            "Save your edits. In a terminal in the project folder, run",
            "rnkit game studio --with-game",
            "This builds and runs local Rust code. Only use it with a trusted project. In the new window, press F5 to run your game.",
        )
    } else {
        (
            "Create a Rust game project",
            "Choose a folder for a new project. Open a terminal there and run",
            "rnkit game init my-game",
            "This creates a separate project. To use this scene, move a copy into the new project as scenes/main.scene. Follow the new README to run it.",
        )
    };
    let close = move || ui.keys.popup.set(None);
    let body = move |value: &'static str| {
        text(value)
            .text_align(TextAlign::Start)
            .font_size(13)
            .foreground(TEXT)
            .lines(3)
            .fill_width()
    };
    col!{
        row!{
            glyph(Glyph::Game,21,MINT),
            text(heading).font_weight(FontWeight::Semibold).font_size(16).foreground(INK)
                .text_align(TextAlign::Start).grow(1),
            icon("Close setup",Glyph::Close).on_press(close)
        }.gap(9).fill_width(),
        body("Play previews scene components. Run game also executes your Rust code, including input and game rules."),
        line(),
        body(instructions),
        row!{glyph(Glyph::Console,15,BLUE),text(command).font_size(13).foreground(INK)
            .text_align(TextAlign::Start).grow(1)}.gap(9).padding_x(12).height(36).fill_width().background(WELL).radius(5),
        body(detail),
        row!{spacer(),caption("Back to scene").width(110).height(29).background(BAR).on_press(close),
            labeled("Copy command",Glyph::Copy,BLUE).width(135).height(29).background(ACTIVE).on_press(move||{
                rust_native::device::clipboard::copy(command.to_owned());
                close();
                ui.report(format!("Copied {command}"));
            })
        }.gap(8).fill_width()
    }.gap(13).padding(20).width(450).radius(10).background(PANEL)
}

pub(super) fn overlay(ui: Ui) -> impl View {
    let slot = ui.game;
    when(
        move || slot.active(),
        move || {
            switch_view(
                move || slot.id(),
                move |id| {
                    if let (Some(factory), Some(run)) = (slot.factory, slot.run.get())
                        && Some(run.id) == id
                    {
                        return factory.get()(run.document, ui, run.id);
                    }
                    view().into_node()
                },
            )
            .fill()
        },
    )
    .fill()
}

#[cfg(feature = "project-runtime")]
pub(super) use runtime::factory;
#[cfg(feature = "project-runtime")]
mod runtime {
    use super::*;
    use rnkit_game::{
        FrameControl, GameScene, LiveProfiler, ProfileReady, SceneRunner, Session,
        bevy::prelude::{AppExit, IntoScheduleConfigs, Last, MessageReader, Res, ResMut},
        try_game_view,
    };
    use std::{
        sync::atomic::{AtomicBool, AtomicU64, Ordering},
        time::{Duration, Instant},
    };

    #[derive(Clone, Copy, PartialEq, Eq)]
    enum Phase {
        Starting,
        Running,
        Pausing,
        Paused,
        Stepping,
    }
    #[derive(Clone, Copy, Default, serde::Serialize, serde::Deserialize)]
    struct Sample {
        tick: u64,
        events: u64,
        updates: f64,
        game_paused: bool,
    }

    pub(in crate::ui) fn factory<S: GameScene, E: std::fmt::Display + 'static>(
        load: rnkit_studio::linked::Loader<S, E>,
    ) -> Factory {
        Rc::new(move |document, ui, id| {
            let slot = ui.game;
            let picker = inputs::Picker::new(slot, id, S::TICK_RATE.hz());
            let selection = slot.run.with(|run| run.as_ref()?.input.clone());
            let is_replay = selection.is_some();
            let record = slot.run.with(|r| r.as_ref().is_some_and(|r| r.record));
            let take = record.then(|| recording::Take::new(ui, id));
            let recorder = take.map(recording::Take::feed);
            let playing = state(|| selection.clone());
            let replay_error = rust_native::callback(move |why: String| {
                let kind = if record { "Recording" } else { "Replay" };
                slot.stop(ui, id, format!("{kind} stopped • {why}"));
            });
            let panel = profiler::Panel::new(
                slot.root,
                S::TICK_RATE.hz(),
                slot.profiler_open,
                slot.profiler_budget,
                selection.as_ref().map(|v| v.script.clone()),
            );
            let feed = panel.feed();
            let scene_name = document.name().to_owned();
            let phase = state(|| Phase::Starting);
            let sample = state(Sample::default);
            let events = Arc::new(AtomicU64::default());
            let received = events.clone();
            let pause = Arc::new(AtomicBool::default());
            let step_to = Arc::new(AtomicU64::default());
            let pause_requested = pause.clone();
            let step_requested = step_to.clone();
            let publish =
                rust_native::callback(move |(value, parked, exit): (Sample, bool, bool)| {
                    if slot.id() != Some(id) {
                        return;
                    }
                    if exit {
                        slot.stop(
                            ui,
                            id,
                            format!("Project game exited at tick {}", value.tick),
                        );
                        return;
                    }
                    if let Some(take) = take {
                        take.receive(parked);
                    }
                    panel.receive();
                    sample.set(value);
                    if parked {
                        phase.set(Phase::Paused);
                    } else if phase.get() == Phase::Starting {
                        phase.set(Phase::Running);
                    }
                });
            let scene = try_game_view(
                move || load(&document),
                move |error| slot.stop(ui, id, format!("Could not start project game • {error}")),
            )
            .on_event(move |_| {
                received.fetch_add(1, Ordering::Relaxed);
            })
            .configure(move |app| {
                if let Some(input) = &selection
                    && let Err(problem) = app
                        .world_mut()
                        .resource_mut::<Session<SceneRunner<S>>>()
                        .game
                        .play_input(&input.script)
                {
                    replay_error.call(problem.to_string());
                    return;
                }
                if record
                    && let Err(problem) = app
                        .world_mut()
                        .resource_mut::<Session<SceneRunner<S>>>()
                        .game
                        .start_recording()
                {
                    replay_error.call(problem.to_string());
                    return;
                }
                let recorder = recorder.clone();
                let interrupted = replay_error.clone();
                LiveProfiler::default().attach::<SceneRunner<S>>(app);
                let feed = feed.clone();
                let name = scene_name.clone();
                let events = events.clone();
                let publish = publish.clone();
                let pause = pause.clone();
                let step_to = step_to.clone();
                let mut last: Option<Instant> = None;
                app.add_systems(
                    Last,
                    (move |mut session: ResMut<Session<SceneRunner<S>>>,
                           mut live: ResMut<LiveProfiler>,
                           clock: Res<FrameControl>,
                           controls: Res<rnkit_game::host::Controls>,
                           mut exits: MessageReader<AppExit>| {
                        let exit = exits.read().next().is_some();
                        if let Some(error) =
                            session.game.input_report().and_then(|v| v.error.as_ref())
                        {
                            clock.set_mode(RenderMode::Paused);
                            interrupted.call(error.clone());
                            return;
                        }
                        let tick = session.ticks;
                        let target = step_to.load(Ordering::Acquire);
                        // A demand frame can be spent resuming or warming up the
                        // renderer. Only acknowledge a step after the fixed tick.
                        let parked = pause.swap(false, Ordering::AcqRel)
                            || (target > 0 && (tick >= target || controls.paused));
                        if parked {
                            step_to.store(0, Ordering::Release);
                        } else if target > 0 {
                            clock.request();
                        }
                        if parked
                            || exit
                            || ((tick > 0 || controls.paused)
                                && last.is_none_or(|t| t.elapsed() >= Duration::from_millis(250)))
                        {
                            last = Some(Instant::now());
                            feed.publish(&live, &session.game, &name, parked || controls.paused);
                            if let Some(recorder) = &recorder {
                                recorder.publish(&session.game, parked);
                            }
                            let sample = Sample {
                                tick,
                                events: events.load(Ordering::Relaxed),
                                game_paused: controls.paused,
                                updates: clock.stats().update_hz().unwrap_or(0.0),
                            };
                            if parked || exit {
                                live.interrupt();
                                session.game.pause_view(&clock);
                            }
                            publish.call((sample, parked, exit));
                        }
                    })
                    .after(ProfileReady),
                );
            });
            let handle = scene.handle();
            let keys = handle.clone();
            slot.keys.set(Some(Rc::new(move |key, pressed| {
                if !is_replay && slot.id() == Some(id) && phase.get() == Phase::Running {
                    keys.send_key(key, pressed);
                }
            })));
            let resume = handle.clone();
            let advance = handle.clone();
            let active = move || slot.id() == Some(id);
            // A replay owns a stable logical viewport. Inspecting the trace
            // must not invalidate held contacts or change their coordinates.
            // In live play the HUD stays clear of the profiler as usual.
            let surface = if is_replay || record {
                stack! {scene.fill(),col!{panel.view(),spacer()}.fill()}
                    .fill_width()
                    .grow(1)
            } else {
                col! {scene.fill_width().grow(1),panel.view()}
                    .fill_width()
                    .grow(1)
            };
            let footer = if let Some(take) = take {
                let signal = pause_requested.clone();
                let request = handle.clone();
                row! {
                    text(move||take.badge()).font_size(11).font_weight(FontWeight::Semibold).foreground(move||take.color()),
                    row!{take.controls(move||matches!(phase.get(),Phase::Running|Phase::Paused),
                      move|partial|{
                        if !active() || !matches!(phase.get(),Phase::Running|Phase::Paused){return;}
                        take.request(phase.get()==Phase::Paused,partial,||{
                            phase.set(Phase::Pausing);
                            signal.store(true,Ordering::Release);
                            request.request_frame();
                        });
                      })}.grow(1),
                    panel.button()
                }
                .gap(9)
                .fill_width()
                .into_node()
            } else {
                row! {when(move||picker.opened(),move||picker.controls()).otherwise(move||row! {
                    glyph(Glyph::Clock,14,QUIET),
                    text(format!("{} Hz simulation", S::TICK_RATE.hz())).font_size(12).foreground(TEXT),
                    separator(),
                    text(move || format!("Tick {}", sample.get().tick)).font_size(12).foreground(INK),
                    separator(),
                    text(move || match sample.get().events {
                        1 => "1 event".into(),
                        count => format!("{count} events"),
                    }).font_size(12).foreground(TEXT),
                    text(move || playing.with(|v|{
                        let Some(input)=v else{return String::new();};
                        let tick=sample.get().tick;
                        let length=u64::from(input.script.ticks());
                        let name = input.name.trim_end_matches(".input.json");
                        if input.script.repeats() {
                            format!("{name}    •    Loop {}    •    {} / {length}",tick.saturating_sub(1)/length+1, if tick==0{0}else{(tick-1)%length+1})
                        }else if tick >= length {format!("{name}    •    Finished")}
                        else{format!("{name}    •    {tick} / {length}")}
                    })).foreground(BLUE).font_size(12).lines(1).ellipsis().grow(1),
                    text(move || {
                        let hz = sample.get().updates;
                        if phase.get() == Phase::Running && hz > 0.0 {
                            format!("{hz:.1} updates/s")
                        } else { String::new() }
                    }).font_size(12).foreground(QUIET),
                    picker.button(),
                    panel.button()
                }.gap(10).fill_width()).fill_width()}.into_node()
            };
            let busy = move || take.is_some_and(recording::Take::busy);
            col! {
                row!{
                    glyph(Glyph::Game,23,MINT),
                    headline("Project game"),
                    separator(),
                    text(move || match phase.get(){
                        Phase::Starting => "Loading",
                        Phase::Running if sample.get().game_paused => "Game paused",
                        Phase::Running if take.is_some_and(recording::Take::failed) => "Record failed",
                        Phase::Running if record => "Recording",
                        Phase::Running if is_replay => "Replaying",
                        Phase::Running => "Playing",
                        Phase::Pausing => "Pausing",
                        Phase::Paused => "Paused",
                        Phase::Stepping => "Stepping",
                    }).font_size(12).foreground(MINT).width(95),
                    spacer(),
                    when(move || phase.get() == Phase::Paused, move || {
                        let resume = resume.clone();
                        labeled("Resume game", Glyph::Play, MINT).width(119).enabled(move||!busy()).on_press(move || {
                            if active() && !busy() && phase.get() == Phase::Paused {
                                if let Some(take)=take {take.resume();}
                                phase.set(Phase::Running);
                                resume.set_render_mode(RenderMode::Display);
                            }
                        })
                    }).otherwise(move || {
                        let handle = handle.clone();
                        let pause = pause_requested.clone();
                        labeled("Pause game", Glyph::Pause, INK).width(119)
                            .enabled(move || phase.get() == Phase::Running)
                            .on_press(move || {
                                if active() && phase.get() == Phase::Running {
                                    phase.set(Phase::Pausing);
                                    pause.store(true, Ordering::Release);
                                    handle.request_frame();
                                }
                            })
                    }).width(119).height(26),
                    labeled("Step game", Glyph::Step, INK).width(97)
                        .enabled(move || phase.get() == Phase::Paused && !sample.get().game_paused && !busy())
                        .on_press(move || {
                            if active() && !busy() && phase.get() == Phase::Paused {
                                if let Some(take)=take {take.resume();}
                                phase.set(Phase::Stepping);
                                step_requested.store(sample.get().tick.saturating_add(1), Ordering::Release);
                                advance.set_render_mode(RenderMode::OnDemand);
                            }
                        }),
                    separator(),
                    platform::tip(labeled("Restart game", Glyph::Sync, BLUE),
                        if record { "Start another recording from tick 0." } else if is_replay { "Restart with the same input snapshot. Choose Input and Replay input to read your edits." }
                        else { "Restart from the scene as it was when you pressed Run game." }).width(118).enabled(move||!busy()).on_press(move || {
                        if let Some(take)=take {take.ask(recording::Leave::Restart);return;}
                        if active() && let Some(run) = slot.run.get() {
                            slot.restart(run);
                        }
                    }),
                    labeled("Stop game", Glyph::Stop, DANGER).width(99).enabled(move||!busy()).on_press(move || {
                        if let Some(take)=take {take.ask(recording::Leave::Stop);return;}
                        slot.stop(ui, id, format!("Project game stopped • Tick {}", sample.get().tick));
                    })
                }.padding_x(14).gap(8).height(46).fill_width().background(PANEL),
                surface,
                row!{footer}.height(32).padding_x(14).fill_width().background(WELL)
            }.fill().background(FRAME).into_node()
        })
    }
}

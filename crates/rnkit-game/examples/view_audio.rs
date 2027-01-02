//! Opt-in integration check for a real game_view and physical output device.
//! Pass --cycles 100 for a soak check. The first three mounts exercise the full
//! window choreography and subsequent mounts only open, play and close.
//! All samples are digital silence. Only the window owned by this process is used.
#[cfg(not(target_os = "macos"))]
fn main() {
    eprintln!("The embedded audio window probe needs macOS.");
}

#[cfg(target_os = "macos")]
fn main() {
    use objc2::MainThreadMarker;
    use objc2_app_kit::{NSApplication, NSEvent, NSEventModifierFlags, NSEventType};
    use rnkit_game::{
        audio::{Audio, AudioError, Bus, Clip, Sound, SoundBank},
        prelude::{FrameControl, GameContext, GameScene, RenderMode, game_view},
    };
    use rust_native::prelude::*;
    use std::{
        cell::Cell,
        rc::Rc,
        sync::{Arc, Mutex},
        time::{Duration, Instant},
    };
    #[derive(Clone)]
    struct Probe {
        control: Audio,
        sound: Sound,
        clock: FrameControl,
        lifetime: std::sync::Weak<()>,
    }
    #[derive(Default)]
    struct Scene {
        sound: Option<Sound>,
        started: bool,
        lifetime: Arc<()>,
    }
    impl GameScene for Scene {
        type Command = ();
        type Event = ();
        const VOICE_LIMIT: usize = 4;
        fn prepare_audio(&mut self, bank: &mut SoundBank) -> std::io::Result<()> {
            self.sound = Some(bank.add(Clip::from_pcm(48_000, vec![[0.; 2]; 1024])?, 1));
            Ok(())
        }
        fn update(&mut self, ctx: &mut GameContext<Self>) {
            if !self.started
                && let Some(sound) = self.sound
            {
                self.started = ctx.play(sound.on(Bus::Effects).looping()).is_ok();
            }
        }
    }
    fn stop(app: &NSApplication) {
        app.stop(None);
        let event=NSEvent::otherEventWithType_location_modifierFlags_timestamp_windowNumber_context_subtype_data1_data2(
            NSEventType::ApplicationDefined,Default::default(),NSEventModifierFlags::empty(),0.,0,None,0,0,0).unwrap();
        app.postEvent_atStart(&event, false);
    }
    #[screen]
    fn window_probe(ok: Rc<Cell<bool>>, cycles: usize) -> impl View {
        let open = state(|| true);
        let current = Arc::new(Mutex::new(None::<Probe>));
        let target = current.clone();
        let mut start = None;
        let mut reported = false;
        let mut phase = 0;
        let mut last = 0;
        let mut updates = 0;
        let mut cycle = 0;
        // Keep a fixed number of old controllers to test rejection without
        // counting an ever-growing test vector as application memory.
        let mut stale = Vec::<Probe>::with_capacity(3);
        rnkit_game::native::frame_clock(move |now: Instant| {
            let app = NSApplication::sharedApplication(MainThreadMarker::new().unwrap());
            let elapsed = now.duration_since(*start.get_or_insert(now));
            let probe = current.lock().unwrap().clone();
            if elapsed > Duration::from_secs(35) {
                eprintln!(
                    "Timed out in cycle {cycle}, phase {phase}, {:?}",
                    probe.as_ref().map(|p| (
                        p.control.stats(),
                        p.control.suspended(),
                        p.clock.stats()
                    ))
                );
                stop(&app);
                return false;
            }
            if phase == 8 {
                let idle = if cycles > 3 && cycle == cycles {
                    Duration::from_secs(6)
                } else {
                    Duration::from_millis(1300)
                };
                if elapsed < idle {
                    return true;
                }
                start = None;
                if cycle == cycles {
                    let released = stale
                        .iter()
                        .all(|p| p.control.stats().active == 0 && p.control.bank_released());
                    if released {
                        println!(
                            "Passed {cycles} embedded mounts, parked display, independent pauses, minimize/restore and retained controllers after unmount."
                        );
                    }
                    ok.set(released);
                    stop(&app);
                    return false;
                }
                open.set(true);
                phase = 0;
                return true;
            }
            let Some(p) = probe else {
                return true;
            };
            let control = &p.control;
            let stats = control.stats();
            let clock = &p.clock;
            let unpaused = stats.frames.saturating_sub(stats.suspended_frames);
            let windows = app.windows();
            let Some(win) = (0..windows.count())
                .map(|i| windows.objectAtIndex(i))
                .find(|w| w.title().to_string() == "RNKit embedded audio")
            else {
                return true;
            };
            if phase == 0 && !reported && elapsed > Duration::from_secs(1) {
                reported = true;
                eprintln!(
                    "Waiting for first output • visible {} key {} minimized {} occlusion {:?} app hidden {} host pause {} mixer pause {} polls {}",
                    win.isVisible(),
                    win.isKeyWindow(),
                    win.isMiniaturized(),
                    win.occlusionState(),
                    app.isHidden(),
                    clock
                        .pause_signal()
                        .load(std::sync::atomic::Ordering::Acquire),
                    control.suspended(),
                    clock.stats().polls
                );
            }
            match phase {
                0 if control.online()
                    && !control.suspended()
                    && unpaused >= 8192
                    && stats.active == 1 =>
                {
                    if cycle >= 3 {
                        if stats.started != 1 || stats.underruns != 0 || stats.queue_full != 0 {
                            eprintln!("Output problem on mount {}: {:?}", cycle + 1, stats);
                            stop(&app);
                            return false;
                        }
                        phase = 7;
                        open.set(false);
                        return true;
                    }
                    updates = clock.stats().updates;
                    last = unpaused;
                }
                1 if unpaused >= last + 8192 => {
                    let count = clock.stats().updates;
                    if count != updates {
                        updates = count;
                        last = unpaused;
                        return true;
                    }
                    println!(
                        "OnDemand idle • {updates} updates, audio advanced {} frames at {} Hz",
                        unpaused - last,
                        stats.output_rate
                    );
                    last = stats.suspended_frames;
                    clock.set_mode(RenderMode::Paused);
                }
                2 if control.suspended() && stats.suspended_frames >= last + 4096 => {
                    control.suspend(true);
                    clock.set_mode(RenderMode::OnDemand);
                    last = stats.suspended_frames;
                }
                3 if control.suspended() && stats.suspended_frames >= last + 4096 => {
                    control.suspend(false);
                    last = unpaused;
                }
                4 if !control.suspended() && unpaused >= last + 4096 => {
                    last = stats.suspended_frames;
                    win.miniaturize(None);
                }
                5 if win.isMiniaturized()
                    && control.suspended()
                    && stats.suspended_frames >= last + 4096 =>
                {
                    last = unpaused;
                    win.deminiaturize(None);
                }
                6 if !control.suspended() && unpaused >= last + 4096 => {
                    println!("Mount {} • output and resume {:?}", cycle + 1, stats);
                    if stats.started != 1 || stats.underruns != 0 || stats.queue_full != 0 {
                        stop(&app);
                        return false;
                    }
                    open.set(false);
                }
                7 if p.lifetime.strong_count() == 0
                    && !control.online()
                    && control.bank_released()
                    && control.play(p.sound.on(Bus::Effects).looping())
                        == Err(AudioError::Offline) =>
                {
                    if stale.len() < 3 {
                        stale.push(p);
                    }
                    start = None;
                    reported = false;
                    *current.lock().unwrap() = None;
                    cycle += 1;
                    println!("Released mount {cycle} • scene dropped, output closed");
                    // Leave the view unmounted at checkpoints so an external
                    // sampler can inspect the idle process before the next open.
                    if cycle == cycles || matches!(cycle, 1 | 10 | 100 | 250) {
                        phase = 8;
                        return true;
                    }
                    open.set(true);
                    phase = 0;
                    return true;
                }
                _ => return true,
            }
            phase += 1;
            true
        });
        col!{
            text("Embedded audio lifecycle check  •  silent output").height(32),
            when(move||open.get(),move||{
                let target=target.clone();
                game_view(Scene::default).render_mode(RenderMode::OnDemand)
                    .configure(move|app|{
                        let world=app.world();
                        let scene=&world.resource::<rnkit_game::Session<rnkit_game::SceneRunner<Scene>>>().game.scene;
                        *target.lock().unwrap()=Some(Probe{
                            lifetime:Arc::downgrade(&scene.lifetime),
                            sound:scene.sound.unwrap(),
                            control:world.resource::<Audio>().clone(),
                            clock:world.resource::<FrameControl>().clone()
                        });
                    })
                    .fill_width().fill_height()
            }).fill_width().grow(1)
        }.fill_width().fill_height()
    }
    let mut args = std::env::args().skip(1);
    let cycles = match args.next().as_deref() {
        None => 3,
        Some("--cycles") => args
            .next()
            .and_then(|n| n.parse::<usize>().ok())
            .filter(|v| (3..=500).contains(v))
            .expect("expected --cycles 3..500"),
        Some(_) => panic!("expected --cycles 3..500"),
    };
    assert!(args.next().is_none(), "unexpected argument");
    let result = Rc::new(Cell::new(false));
    let ok = result.clone();
    rust_native::macos::run_with_window(
        "RNKit embedded audio",
        rust_native::WindowOptions {
            size: Some((520, 320)),
            ..Default::default()
        },
        move || window_probe(ok, cycles),
    )
    .unwrap();
    assert!(result.get(), "embedded audio check failed");
}

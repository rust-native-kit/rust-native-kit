//! Opt-in smoke check. It owns a temporary project, a desktop window and
//! the normal Studio controls. No accessibility permission or global clicks.
#[cfg(any(target_os = "macos", windows))]
#[path = "window/bodies.rs"]
mod bodies;
#[cfg(target_os = "macos")]
#[path = "window/components.rs"]
mod components;
#[cfg(any(target_os = "macos", windows))]
#[path = "../tests/support/floor_fixture.rs"]
mod floor_fixture;
#[cfg(target_os = "macos")]
#[path = "window/keys.rs"]
mod keys;
#[cfg(target_os = "macos")]
#[path = "../src/macos_launch.rs"]
mod macos_launch;
#[cfg(any(target_os = "macos", windows))]
#[path = "window/models.rs"]
mod models;
#[cfg(any(target_os = "macos", windows))]
#[path = "../tests/support/navigation_fixture.rs"]
mod navigation_fixture;
#[cfg(target_os = "macos")]
#[path = "window/picker.rs"]
mod picker;
#[cfg(target_os = "macos")]
#[path = "window/probe.rs"]
mod probe;
#[cfg(target_os = "macos")]
#[path = "window/runtime.rs"]
mod runtime;
#[cfg(target_os = "macos")]
#[path = "window/screens.rs"]
mod screens;
#[cfg(any(target_os = "macos", windows))]
#[path = "../tests/support/silence.rs"]
mod silence;
#[cfg(any(target_os = "macos", windows))]
#[path = "window/sprites.rs"]
mod sprites;
#[cfg(any(target_os = "macos", windows))]
#[path = "window/tiles.rs"]
mod tiles;
#[cfg(target_os = "macos")]
#[path = "../src/ui.rs"]
#[allow(dead_code)]
mod ui;
#[cfg(target_os = "macos")]
#[path = "../src/viewport.rs"]
mod viewport;

#[cfg(windows)]
#[allow(dead_code)]
#[path = "../src/windows_launch.rs"]
mod windows_launch;
#[cfg(windows)]
#[path = "window/winui.rs"]
mod winui;

#[cfg(any(target_os = "macos", windows))]
fn input_files(root: &std::path::Path) -> anyhow::Result<()> {
    let checks = root.join("checks");
    std::fs::create_dir(&checks)?;
    std::fs::write(
        checks.join("different-rate.input.json"),
        br#"{"version":1,"hz":120,"steps":[{"ticks":1}]}"#,
    )?;
    std::fs::write(checks.join("walk.input.json"), br#"{
        "version":1,"hz":60,"repeat":true,"steps":[
            {"ticks":9,"direction":[1,0],"action":true,"pointers":[{"id":1,"phase":"down","at":[12,12]}]},
            {"ticks":1,"pointers":[{"id":1,"phase":"up","at":[12,12]}]}
        ]
    }"#)?;
    Ok(())
}

#[cfg(any(target_os = "macos", windows))]
fn check_input_trace(
    root: &std::path::Path,
    saved: &rnkit_game::inspect::Trace,
    tick: u64,
) -> anyhow::Result<()> {
    let script = rnkit_game::InputScript::open(root.join("checks/walk.input.json"))?;
    // Validate the pair as it will appear to a later CLI invocation.
    let scripts = std::fs::read_dir(root.join("target/rnkit/profiles"))?
        .map(|d| d.map(|d| d.path().join("input-script.json")))
        .collect::<Result<Vec<_>, _>>()?
        .into_iter()
        .filter(|p| p.is_file())
        .collect::<Vec<_>>();
    anyhow::ensure!(
        scripts.len() == 1,
        "Expected a single replay document, with none for live input"
    );
    let snapshot = rnkit_game::InputScript::open(&scripts[0])?;
    let pair = rnkit_game::inspect::Trace::open(scripts[0].with_file_name("frames.json"))?;
    anyhow::ensure!(
        script == snapshot && saved.input == pair.input,
        "Replay snapshot has changed or is paired with live input"
    );
    snapshot.verify(saved)?;
    anyhow::ensure!(
        saved.profile.target_hz == 120,
        "Profiler budget changed on restart"
    );
    let report = saved.input.as_ref().unwrap();
    anyhow::ensure!(
        report.ticks == tick && report.actions > 0 && report.pointers >= 2,
        "Scripted input has not reached the game"
    );
    anyhow::ensure!(
        saved.counters.get("Game ticks") == Some(tick)
            && saved.counters.get("Replayed jumps") == Some(report.actions)
            && saved.counters.get("Replayed pointers") == Some(report.pointers),
        "Replayed controls did not reach the game at tick {tick}"
    );
    Ok(())
}

#[cfg(any(target_os = "macos", windows))]
fn check_saved_input(root: &std::path::Path, ticks: u64, keys: bool) -> anyhow::Result<()> {
    use rnkit_game::{InputScript, input::Action};
    let script = InputScript::open(root.join("checks/take-001.input.json"))?;
    anyhow::ensure!(
        script.is_recording()
            && script.viewport().is_some()
            && !script.repeats()
            && script.hz() == 60
            && u64::from(script.ticks()) == ticks,
        "The paused tick must be the final recorded tick. Saved {} vs {ticks}",
        script.ticks()
    );
    if keys {
        let mut press = None;
        let mut released = false;
        let mut tick = 0u32;
        for (i, step) in script.steps().iter().enumerate() {
            let a = script.controls(i).unwrap();
            if step.direction[0] > 0.9 && step.action && a.presses & Action::JUMP.bit() != 0 {
                press = Some(tick + 1);
            }
            if press.is_some() && step.direction == [0., 0.] && a.releases & Action::JUMP.bit() != 0
            {
                released = true;
            }
            tick += step.ticks;
        }
        anyhow::ensure!(
            released,
            "No D + Space with a matching release in the recording: {script:?}"
        );
        println!(
            "Recorded D and Space at tick {}, release and save at {ticks}.",
            press.unwrap()
        );
    }
    #[cfg(target_os = "macos")]
    if let Some(target) = std::env::args_os().skip_while(|s| s != "--take-out").nth(1) {
        let mut out = std::fs::File::create_new(target)?;
        std::io::Write::write_all(
            &mut out,
            &std::fs::read(root.join("checks/take-001.input.json"))?,
        )?;
    }
    let walk = InputScript::open(root.join("checks/walk.input.json"))?;
    anyhow::ensure!(
        !walk.is_recording() && walk.repeats(),
        "Existing checks must not be replaced"
    );
    Ok(())
}

#[cfg(windows)]
fn main() -> anyhow::Result<()> {
    winui::check()
}
#[cfg(not(any(target_os = "macos", windows)))]
fn main() {
    eprintln!("This window check needs macOS or Windows.");
}
#[cfg(target_os = "macos")]
fn main() -> anyhow::Result<()> {
    macos_launch::run(
        true,
        false,
        std::env::args_os().skip(1).collect(),
        run_check,
    )
}
#[cfg(target_os = "macos")]
fn run_check() -> anyhow::Result<()> {
    use objc2::{MainThreadMarker, Message, rc::Retained};
    use objc2_app_kit::{
        NSApplication, NSButton, NSEvent, NSEventModifierFlags, NSEventType, NSTextField, NSView,
    };
    use rnkit_game::{
        TickRate,
        scene::{SceneDocument, Shape},
    };
    use rnkit_studio::{Editor, Playback, Project, ViewMode};
    use std::{cell::Cell, rc::Rc, time::Duration};
    fn find_button(v: &NSView, title: &str) -> Option<Retained<NSButton>> {
        fn label(v: &NSView) -> Option<String> {
            if let Some(t) = v.downcast_ref::<NSTextField>() {
                return Some(t.stringValue().to_string());
            }
            let sub = v.subviews();
            (0..sub.len()).find_map(|i| label(&sub.objectAtIndex(i)))
        }
        if let Some(b) = v.downcast_ref::<NSButton>() {
            return (b.title().to_string() == title
                || b.toolTip()
                    .is_some_and(|v| v.to_string().split("   ").next() == Some(title))
                || label(b).as_deref() == Some(title))
            .then(|| b.retain());
        }
        let sub = v.subviews();
        (0..sub.len()).find_map(|i| find_button(&sub.objectAtIndex(i), title))
    }
    fn stop(app: &NSApplication) {
        app.stop(None);
        let e=NSEvent::otherEventWithType_location_modifierFlags_timestamp_windowNumber_context_subtype_data1_data2(
            NSEventType::ApplicationDefined,Default::default(),NSEventModifierFlags::empty(),0.,0,None,0,0,0).unwrap();
        app.postEvent_atStart(&e, false);
    }
    if std::env::args_os().any(|s| s == "--pointer-only") {
        println!("Pointer-only runtime check. Native keys are tested separately with --runtime.");
    }
    let mut linked = std::env::args()
        .any(|s| s == "--runtime")
        .then(runtime::Sequence::new);
    anyhow::ensure!(
        linked.is_none() || cfg!(feature = "window-check"),
        "Build --runtime with --features window-check"
    );
    let dir = tempfile::tempdir()?;
    if linked.is_some() {
        input_files(dir.path())?;
    }
    let add = std::env::args().any(|s| s == "--add-audio");
    let cancel = std::env::args().any(|s| s == "--picker-cancel");
    let mut picker = add.then(|| picker::Picker::new(cancel)).transpose()?;
    let audio = add || std::env::args().any(|s| s == "--audio");
    let mut components = std::env::args()
        .any(|s| s == "--components")
        .then(|| components::Sequence::new(dir.path()))
        .transpose()?;
    if (audio || components.is_some()) && !add {
        silence::write(dir.path())?;
    }
    let tile_route = std::env::args().any(|a| a == "--tile-route");
    let floor_route = std::env::args().any(|a| a == "--floor-route");
    let route_run = tile_route || floor_route;
    if floor_route {
        floor_fixture::prepare(dir.path())?;
    }
    if tile_route {
        navigation_fixture::prepare(dir.path())?;
    }
    let tile_run = std::env::args().any(|a| a == "--tiles");
    if tile_run {
        tiles::prepare(dir.path())?;
    }
    let paths = std::env::args().any(|s| s == "--patrol");
    let characters = std::env::args().any(|s| s == "--characters");
    let bodies = std::env::args().any(|s| s == "--bodies");
    let images = std::env::args().any(|s| s == "--sprites");
    let models = std::env::args().any(|s| s == "--models");
    if models {
        models::prepare(dir.path())?;
    }
    if images {
        sprites::prepare(dir.path())?;
    }
    if route_run || paths || images || bodies || models || characters {
        components = Some(components::Sequence::paths());
    }
    let project = Project::open(dir.path())?;
    let file = project.file.clone();
    let project_root = project.root.clone();
    let review = screens::copy_scene(&file)?;
    let mode = if tile_route
        || (review || bodies || characters) && std::env::args().any(|s| s == "--planar")
    {
        ViewMode::Planar
    } else {
        ViewMode::Spatial
    };
    let mut e = Editor::open(project, mode, TickRate::HZ_120)?;
    if review {
        e.frame_all();
    } else if !tile_run && !route_run {
        e.add(Some(Shape::Box), false)?;
    }
    e.save()?;
    let mut screens = (review || std::env::args().any(|s| s == "--screens"))
        .then(|| screens::Sequence::new(&file))
        .transpose()?;
    let keyboard = std::env::args().any(|s| s == "--keys");
    let passed = Rc::new(Cell::new(false));
    let complete = passed.clone();
    ui::run_with_check(
        e,
        Some(Box::new(move |state, live_tick, status, notice, view| {
            let (view, mut probe) =
                probe::Probe::install(view, screens.is_some() || linked.is_some());
            let mut keys = keys::Sequence::default();
            let mut brought_forward = false;
            let mut probe_log = None;
            let mut phase = 0;
            let mut audio_step = 0;
            let sound_controls = [
                "Assign",
                "Remove audio clip",
                "Next audio clip",
                "Loop",
                "Spatial",
                "Next audio bus",
                "Listener",
                "Apply changes",
                "Save",
            ];
            let mut start = None;
            let mut last = None;
            let mut pause_tick = 0u64;
            let mut at_pause = None;
            rnkit_game::native::frame_clock(move |now| {
                let app = NSApplication::sharedApplication(MainThreadMarker::new().unwrap());
                let elapsed = now.duration_since(*start.get_or_insert(now));
                if elapsed
                    > Duration::from_secs(if keyboard || review || paths || linked.is_some() {
                        48
                    } else {
                        32
                    })
                {
                    let key = app.keyWindow().map(|w| w.title().to_string());
                    eprintln!(
                        "Timed out at step {phase} with {} / {} / key {key:?} / linked {} / nodes {}",
                        status.get(),
                        notice.get(),
                        state.with(|s| s.linked),
                        state.with(|s| s.tree.len()),
                    );
                    stop(&app);
                    return false;
                }
                if elapsed < Duration::from_secs(2)
                    || now.duration_since(*last.get_or_insert(now))
                        < Duration::from_millis(if paths {
                            680
                        } else if components.is_some() {
                            425
                        } else if review {
                            1350
                        } else if phase < 17 {
                            250
                        } else {
                            170
                        })
                {
                    return true;
                }
                let windows = app.windows();
                let Some(w) = (0..windows.len())
                    .map(|i| windows.objectAtIndex(i))
                    .find(|w| w.title().to_string().contains("RNKit Studio"))
                else {
                    return true;
                };
                if !brought_forward {
                    if std::env::args().any(|a| a == "--narrow") {
                        w.setContentSize(objc2_foundation::NSSize::new(880., 620.));
                    } else if std::env::args().any(|a| a == "--compact") {
                        w.setContentSize(objc2_foundation::NSSize::new(1120., 732.));
                    }
                    if keyboard || linked.is_some() || characters || tile_run || route_run {
                        app.activate();
                    }
                    w.makeKeyAndOrderFront(None);
                    w.orderFrontRegardless();
                    brought_forward = true;
                }
                if !review && linked.is_none() && !tile_run && !route_run {
                    match probe.advance(now, &w, || state.with(|s| s.form.clone())) {
                        Ok(true) => {}
                        Ok(false) => return true,
                        Err(e) => {
                            eprintln!("Studio viewport check failed ({e:#})");
                            stop(&app);
                            return false;
                        }
                    }
                }
                let Some(root) = w.contentView() else {
                    return true;
                };
                if tile_run {
                    use tiles::Step;
                    let action = state.with(|s| {
                        tiles::next(s, phase, &file, std::env::args().any(|a| a == "--narrow"))
                    });
                    let result = (|| -> anyhow::Result<bool> {
                        match action? {
                            Step::Wait => return Ok(false),
                            Step::Press(name) => {
                                let Some(b) = find_button(&root, name) else {
                                    return Ok(false);
                                };
                                if !b.isEnabled() {
                                    return Ok(false);
                                }
                                b.scrollRectToVisible(b.bounds());
                                anyhow::ensure!(
                                    screens::press(&root, &b, name),
                                    "Could not press {name}"
                                );
                            }
                            Step::Key(code, key) => {
                                keys::press(&app, &w, code, key, NSEventModifierFlags::empty());
                                keys::release(&app, &w, code, key);
                            }
                            Step::Stroke(points) => probe.tile_stroke(&w, points)?,
                            Step::Done => return Ok(true),
                        }
                        println!("Tile phase {phase} · {}", notice.get());
                        phase += 1;
                        last = Some(now);
                        Ok(false)
                    })();
                    match result {
                        Ok(false) => return true,
                        Ok(true) => {
                            complete.set(true);
                            println!(
                                "Passed native controls. Tilemap brush, sheet, erase, undo, redo, collision, save, Play and Stop."
                            );
                        }
                        Err(e) => eprintln!("Tilemap check {phase} failed ({e:#})"),
                    }
                    stop(&app);
                    return false;
                }
                if let Some(sequence) = &mut linked {
                    let result = sequence.next(state, &file, &root, &notice.get(), |name| {
                        find_button(&root, name).is_some_and(|b| screens::hittable(&root, &b, name))
                    });
                    match result {
                        Ok(components::Next::Wait) => return true,
                        Ok(components::Next::Press(name)) => {
                            if let Some(b) = find_button(&root, name)
                                && b.isEnabled()
                            {
                                if !screens::press(&root, &b, name) {
                                    stop(&app);
                                    return false;
                                }
                                sequence.pressed();
                                last = Some(now);
                            }
                            return true;
                        }
                        Ok(components::Next::Done) => {
                            complete.set(true);
                            println!(
                                "Passed native controls. Load recovery, unsaved scene, pause, step, restart, input recording, replay, stop, reopen, undo."
                            );
                        }
                        Err(e) => eprintln!("Project game check failed ({e:#})"),
                    }
                    stop(&app);
                    return false;
                }
                if let Some(sequence) = &mut components {
                    if characters
                        && phase == 6
                        && state.with(|s| s.state == Playback::Playing && s.pilot.is_some())
                    {
                        let mods = objc2_app_kit::NSEventModifierFlags::empty();
                        keys::press(&app, &w, 2, "d", mods);
                        keys::press(&app, &w, 49, " ", mods);
                        sequence.pressed();
                        phase += 1;
                        last = Some(now);
                        return true;
                    }
                    if characters && phase == 7 {
                        keys::release(&app, &w, 2, "d");
                        keys::release(&app, &w, 49, " ");
                    }
                    let result = state.with(|s| {
                        if route_run {
                            sequence.next_walls(s, live_tick.get(), &file, floor_route)
                        } else if characters {
                            sequence.next_character(s, live_tick.get(), &file)
                        } else if models {
                            sequence.next_model(s, &file)
                        } else if bodies {
                            sequence.next_body(s, &file)
                        } else if images {
                            sequence.next_sprite(s, &file)
                        } else if paths {
                            sequence.next_path(s, &file)
                        } else {
                            sequence.next(s, &file)
                        }
                    });
                    let label = match result {
                        Ok(components::Next::Wait) => return true,
                        Ok(components::Next::Press(name)) => name,
                        Ok(components::Next::Done) => {
                            complete.set(true);
                            if floor_route {
                                println!(
                                    "Passed native controls. Floor route, blocked start, floor picker, undo, redo, save, play and step."
                                );
                            } else if tile_route {
                                println!(
                                    "Passed native controls. Tile route, walls, blocked goal, undo, redo, save and play."
                                );
                            } else if characters {
                                println!(
                                    "Passed native controls. Character preset, undo, redo, save, D, Space, pause, step, stop and touch controls."
                                );
                            } else if models {
                                println!(
                                    "Passed native controls. GLB place, assign, undo, redo, named clip, save, play, pause, step and stop."
                                );
                            } else if bodies {
                                println!(
                                    "Passed native controls. Floor, dynamic ball, collider picker, undo, redo, save, contact, pause, step and stop."
                                );
                            } else if images {
                                println!(
                                    "Passed native controls. Project, Place, Assign, Undo, Redo, playback picker, Save, Play, Pause, Step, Stop."
                                );
                            } else if paths {
                                println!(
                                    "Passed native controls. Command pages, patrol, route picker, loop, target, four stops, undo/redo, save, play, pause, stop, 2D, setup."
                                );
                            } else {
                                println!(
                                    "Passed native controls. Component picker, drafts, node and asset references, removal, undo and save."
                                );
                            }
                            stop(&app);
                            return false;
                        }
                        Err(err) => {
                            eprintln!("Component check failed ({err:#})");
                            stop(&app);
                            return false;
                        }
                    };
                    if let Some(b) = find_button(&root, label)
                        && b.isEnabled()
                    {
                        if b.scrollRectToVisible(b.bounds()) {
                            last = Some(now);
                            return true;
                        }
                        if !screens::press(&root, &b, label) {
                            stop(&app);
                            return false;
                        }
                        sequence.pressed();
                        if route_run || paths || images || bodies || models || characters {
                            phase += 1;
                        }
                        last = Some(now);
                    }
                    return true;
                }
                let (count, play, mode) = state.with(|s| (s.tree.len(), s.state, s.mode));
                let current_tick = || status.get().split("tick ").last()?.parse::<u64>().ok();
                let screen_action = if let Some(sequence) = &mut screens {
                    if probe_log.is_none_or(|t| now.duration_since(t) >= Duration::from_secs(4)) {
                        probe.describe(&w);
                        probe_log = Some(now);
                    }
                    match state.with(|s| sequence.next(s, &file, &probe, &w, now)) {
                        Ok(screens::Next::Wait) => return true,
                        Ok(screens::Next::Press(label)) => Some(label),
                        Ok(screens::Next::Done) => {
                            println!(
                                "Passed reference screens, orientation, guides and document preservation."
                            );
                            if review {
                                complete.set(true);
                                println!(
                                    "Passed native controls. {count} nodes in temporary scene copy."
                                );
                                stop(&app);
                                return false;
                            }
                            screens = None;
                            None
                        }
                        Err(err) => {
                            eprintln!("Reference screen check failed ({err:#})");
                            stop(&app);
                            return false;
                        }
                    }
                } else {
                    None
                };
                if let Some(label) = screen_action {
                    if label == "Back to scene"
                        && !find_button(&root, "Copy command")
                            .is_some_and(|b| screens::hittable(&root, &b, "Copy command"))
                    {
                        return true;
                    }
                    let Some(b) = find_button(&root, label) else {
                        return true;
                    };
                    if !b.isEnabled() {
                        return true;
                    }
                    probe.describe(&w);
                    let ready = probe.ready();
                    if !screens::press(&root, &b, label) {
                        stop(&app);
                        return false;
                    }
                    screens.as_mut().unwrap().pressed(label, ready);
                    last = Some(now);
                    return true;
                }
                let adding = if let Some(picker) = &mut picker {
                    match state.with(|s| picker.advance(&w, s, &project_root)) {
                        Ok(Some(false)) => {
                            last = Some(now);
                            return true;
                        }
                        Ok(Some(true)) => true,
                        Ok(None) => false,
                        Err(error) => {
                            eprintln!("Audio picker check failed ({error:#})");
                            stop(&app);
                            return false;
                        }
                    }
                } else {
                    false
                };
                let editing_audio = !adding && audio && audio_step < sound_controls.len();
                let title = match phase {
                    _ if adding => "Add asset",
                    _ if editing_audio => sound_controls[audio_step],
                    0 if count == 1 => {
                        if audio {
                            use rnkit_game::scene::{SoundBus, SoundListener, SoundSource};
                            let saved = SceneDocument::load(&file).unwrap();
                            let node = saved.nodes().next().unwrap().1;
                            let Ok(Some(source)) = node.read::<SoundSource>(SoundSource::KEY)
                            else {
                                return true;
                            };
                            let expected = if add {
                                "audio.picked-bell"
                            } else {
                                "test.silent"
                            };
                            if source.clip.id.as_str() != expected
                                || !source.settings.looping
                                || !source.settings.spatial
                                || source.settings.bus != SoundBus::Voice
                                || !node.components.contains_key(SoundListener::KEY)
                            {
                                eprintln!("Wrong sound settings after save: {source:?}");
                                stop(&app);
                                return false;
                            }
                            println!(
                                "Passed audio inspector, selected clip, loop, spatial, bus, listener and save."
                            );
                        }
                        "Ball"
                    }
                    1 if count == 2 => "Duplicate",
                    2 if count == 3 => "Undo",
                    3 if count == 2 => "Redo",
                    4 if count == 3 => "Save",
                    5 if notice.get().starts_with("Saved ")
                        && SceneDocument::load(&file).is_ok_and(|d| d.nodes().len() == 3) =>
                    {
                        "Export"
                    }
                    6 if state.with(|s| s.library.prefabs.len() == 1) => "Insert",
                    7 if count == 4 => "2D",
                    8 if mode == ViewMode::Planar => "3D",
                    9 if mode == ViewMode::Spatial => "Play",
                    10 if play == Playback::Playing
                        && status.get().contains("updates/s")
                        && (!audio || status.get().contains("Audio 1 •")) =>
                    {
                        if audio {
                            println!("Passed native audio playback. {}", status.get());
                        }
                        "Pause"
                    }
                    11 if play == Playback::Paused && current_tick().is_some() => {
                        pause_tick = current_tick().unwrap();
                        at_pause = Some(now);
                        "Step"
                    }
                    12 if play == Playback::Paused
                        && current_tick() == Some(pause_tick + 1)
                        && at_pause.is_some_and(|at| {
                            now.duration_since(at) > Duration::from_millis(500)
                        }) =>
                    {
                        "Stop"
                    }
                    13 if play == Playback::Editing && count == 4 && current_tick() == Some(0) => {
                        "Link"
                    }
                    14 if count == 5 && state.with(|s| s.linked) => "Sync",
                    15 if notice.get().starts_with("Synced prefab") => "Unlink",
                    16 if count == 5 && !state.with(|s| s.linked) => "Undo",
                    i if i >= 17 && keyboard && i < keys::DONE => {
                        use keys::Check;
                        if !w.isKeyWindow() {
                            return true;
                        }
                        match keys.next(i, &w, state, probe.surface_size(), |title| {
                            find_button(&root, title).is_some()
                        }) {
                            Check::Button(label) => label,
                            Check::Key(code, key, flags) => {
                                println!(
                                    "check {phase}   keyboard {key:?}   key window {}   {:?} {}",
                                    w.isKeyWindow(),
                                    probe.surface_size(),
                                    notice.get()
                                );
                                keys::press(&app, &w, code, key, flags);
                                phase += 1;
                                last = Some(now);
                                return true;
                            }
                            Check::Wait => return true,
                            Check::Done => unreachable!(),
                        }
                    }
                    17 | keys::DONE
                        if !keyboard && count == 5 && state.with(|s| s.linked)
                            || keyboard
                                && matches!(
                                    keys.next(phase, &w, state, probe.surface_size(), |_| false),
                                    keys::Check::Done
                                ) =>
                    {
                        let saved = SceneDocument::load(&file).unwrap();
                        if keyboard {
                            assert!(saved.nodes().any(|(_, n)| n.name == "gx7"));
                            println!(
                                "Passed empty name protection, F2 rename, ⌘S while editing, #ID, arrow navigation, undo / redo."
                            );
                        }
                        if keyboard {
                            println!(
                                "Passed Studio keymaps and focus. W E R keys Q/W/E/R/T/Y and transport, G R S keys G X 2, R Z 90 cancel, F2 edit, search, panels, timeline."
                            )
                        }
                        complete.set(true);
                        println!(
                            "Passed native controls. {count} live nodes, {} saved nodes, link/sync/unlink/undo, 2D and 3D, step {} -> {}, stopped at zero.",
                            saved.nodes().len(),
                            pause_tick,
                            pause_tick + 1
                        );
                        stop(&app);
                        return false;
                    }
                    _ => return true,
                };
                let Some(b) = find_button(&root, title) else {
                    return true;
                };
                if !b.isEnabled() {
                    return true;
                }
                println!(
                    "check {phase}   {title}    {}    {count} nodes",
                    status.get()
                );
                if editing_audio && b.scrollRectToVisible(b.bounds()) {
                    last = Some(now);
                    return true;
                }
                if !screens::press(&root, &b, title) {
                    stop(&app);
                    return false;
                }
                if editing_audio {
                    audio_step += 1;
                } else if !adding {
                    phase += 1;
                }
                last = Some(now);
                true
            });
            view
        })),
    )?;
    anyhow::ensure!(passed.get(), "Native Studio workflow did not complete");
    Ok(())
}

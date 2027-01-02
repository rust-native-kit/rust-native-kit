//! Fixed-tick QA input is applied after any display-rate collection, immediately
//! before the game update. No OS input, clocks or render code are needed.
use super::*;
use crate::{
    InputScript,
    inspect::{InputReport, PointerPhase, ScriptPointer},
    ui::Hud,
};
use std::io;

pub(super) struct Replay {
    script: InputScript,
    index: usize,
    offset: u32,
    layout: Option<Hud>,
    uses_pointers: bool,
    report: InputReport,
    parked: Option<(crate::FrameControl, u64)>,
}

fn position(at: [f32; 2], hud: Hud) -> Vec2 {
    let p = Vec2::from_array(at);
    let anchor = Vec2::select(p.cmplt(Vec2::ZERO), hud.safe.max, hud.safe.min);
    anchor + p
}
fn resolve(pointer: &ScriptPointer, hud: Hud) -> PointerEvent {
    PointerEvent {
        id: u64::from(pointer.id),
        phase: match pointer.phase {
            PointerPhase::Down => Contact::Down,
            PointerPhase::Move => Contact::Move,
            PointerPhase::Up => Contact::Up,
            PointerPhase::Cancel => Contact::Cancel,
        },
        position: position(pointer.at, hud),
    }
}

impl Replay {
    fn validate<S: GameScene>(&mut self, game: &SceneRunner<S>) -> io::Result<()> {
        self.script.check_rate(S::TICK_RATE.hz())?;
        if self.uses_pointers {
            let hud = Hud::new(game.size, game.insets, 1.)
                .ok_or_else(|| io::Error::other("set a viewport before playing pointer input"))?;
            for (i, step) in self.script.steps().iter().enumerate() {
                if let Some(frame) = self.script.controls(i)
                    && (frame.taps.len() > S::POINTER_LIMIT
                        || frame.taps.iter().any(|&at| {
                            let p = position(at, hud);
                            !p.cmpge(hud.safe.min).all() || !p.cmplt(hud.safe.max).all()
                        }))
                {
                    return Err(io::Error::other(format!(
                        "recording[{i}] taps exceed the game pointer limit or safe area"
                    )));
                }
                if step.pointers.len() > S::POINTER_LIMIT {
                    return Err(io::Error::other(format!(
                        "steps[{i}] exceeds GameScene::POINTER_LIMIT ({})",
                        S::POINTER_LIMIT
                    )));
                }
                for (n, ptr) in step.pointers.iter().enumerate() {
                    let v = resolve(ptr, hud).position;
                    if !v.cmpge(hud.safe.min).all() || !v.cmplt(hud.safe.max).all() {
                        return Err(io::Error::other(format!(
                            "steps[{i}].pointers[{n}].at {:?} outside safe area {:?} in logical points",
                            ptr.at,
                            hud.safe.size()
                        )));
                    }
                }
            }
            self.layout = Some(hud);
        }
        Ok(())
    }

    fn sample<S: GameScene>(&mut self, game: &mut SceneRunner<S>) -> Input {
        if self.report.error.is_some() || self.index == self.script.steps().len() {
            return Input::default();
        }
        if self.report.ticks == 0 {
            if let Err(e) = self.validate(game) {
                self.report.error = Some(e.to_string());
                return Input::default();
            }
        } else if game.resumed
            || (self.uses_pointers && Hud::new(game.size, game.insets, 1.) != self.layout)
        {
            self.report.error = Some(format!(
                "input interrupted at tick {}. Keep the game active with a stable viewport during capture.",
                self.report.ticks
            ));
            game.resumed = true;
            return Input::default();
        }
        let step = &self.script.steps()[self.index];
        let mut input = Input {
            direction: Vec2::from_array(step.direction).clamp_length_max(1.),
            ..Default::default()
        };
        if let Some(frame) = self.script.controls(self.index) {
            // Session normalized this vector before it was recorded. A second
            // normalization may change an already unit-length diagonal by 1 ulp.
            input.direction = Vec2::from_array(step.direction);
            let frame = if self.offset == 0 {
                frame
            } else {
                &frame.held()
            };
            game.resumed = frame.resumed;
            game.actions = Actions {
                down: frame.down,
                presses: frame.presses,
                releases: frame.releases,
                mouse: Vec2::from_array(frame.mouse),
                scroll: Vec2::from_array(frame.scroll),
                look: Vec2::from_array(frame.look),
            };
            game.device_input = frame.device.map(|d| Input {
                direction: Vec2::from_array(d.direction),
                action: d.action,
                secondary: d.secondary,
                reset: d.reset,
            });
            game.direction_pointer = frame.direction_pointer.map(u64::from);
        }
        self.report.movement_ticks += u64::from(input.direction != Vec2::ZERO);
        if self.offset == 0 {
            input.action = step.action;
            input.secondary = step.secondary;
            input.reset = step.reset;
            self.report.actions += u64::from(input.action);
            self.report.secondary += u64::from(input.secondary);
            self.report.resets += u64::from(input.reset);
            if let Some(hud) = self.layout {
                for pointer in &step.pointers {
                    game.pointer(resolve(pointer, hud));
                }
                if let Some(frame) = self.script.controls(self.index)
                    && !frame.taps.is_empty()
                {
                    game.taps.clear();
                    game.taps
                        .extend(frame.taps.iter().map(|&at| position(at, hud)));
                }
                self.report.pointers += game.pointers.events().len() as u64;
            }
        }
        self.report.ticks += 1;
        self.offset += 1;
        if self.offset == step.ticks {
            self.index += 1;
            self.offset = 0;
            if self.index == self.script.steps().len() && self.script.repeats() {
                self.index = 0;
            }
        }
        input
    }
}

impl<S: GameScene> SceneRunner<S> {
    fn replay(script: InputScript) -> Box<Replay> {
        Box::new(Replay {
            uses_pointers: script.steps().iter().enumerate().any(|(i, s)| {
                !s.pointers.is_empty() || script.controls(i).is_some_and(|f| !f.taps.is_empty())
            }),
            script,
            index: 0,
            offset: 0,
            layout: None,
            parked: None,
            report: InputReport {
                hz: S::TICK_RATE.hz(),
                ..Default::default()
            },
        })
    }

    #[cfg(all(feature = "window", any(feature = "2d", feature = "3d")))]
    pub(super) fn capture_input(&mut self, script: InputScript) {
        // The primary window's safe area will be known at the first tick.
        self.cancel_recording();
        self.cancel_input();
        self.replay = Some(Self::replay(script));
    }

    /// Start a new, private playback at the next game tick. A repeating
    /// document runs until [Self::stop_input] or a cancellation. A completed
    /// or interrupted document supplies neutral input until explicitly stopped.
    /// When the viewport is still pending, coordinates are validated on the
    /// first tick. Inspect [Self::input_report] for deferred failures.
    pub fn play_input(&mut self, script: &InputScript) -> io::Result<()> {
        if self.recording.is_some() {
            return Err(io::Error::other(
                "Finish or cancel the input recording before starting playback.",
            ));
        }
        script.check_rate(S::TICK_RATE.hz())?;
        let mut replay = Self::replay(script.clone());
        if self.size != Vec2::ZERO {
            replay.validate(self)?;
        }
        self.cancel_input();
        self.replay = Some(replay);
        Ok(())
    }

    /// Return control to local devices and release scripted contacts.
    pub fn stop_input(&mut self) -> Option<InputReport> {
        let replay = self.replay.take()?;
        self.cancel_input();
        Some(replay.report)
    }

    /// Progress in simulation ticks, independent of the display update count.
    pub fn input_report(&self) -> Option<&InputReport> {
        self.replay.as_ref().map(|r| &r.report)
    }

    /// Park an embedded preview between ticks. Ordinary controls are still
    /// cancelled. Only synthetic contacts survive the single pause edge
    /// produced here, never a subsequent focus loss or a safe-area change.
    pub fn pause_view(&mut self, clock: &crate::FrameControl) {
        if let Some(replay) = &mut self.replay
            && clock.mode() != crate::RenderMode::Paused
            && !self.resumed
            && replay.report.ticks > 0
            && replay.report.error.is_none()
        {
            replay.parked = Some((clock.clone(), clock.input_epoch().wrapping_add(1)));
        }
        clock.set_mode(crate::RenderMode::Paused);
    }

    pub(super) fn sample_input(&mut self, local: Input) -> Input {
        let Some(mut replay) = self.replay.take() else {
            return local;
        };
        self.actions = Actions::default();
        self.taps.clear();
        self.pointers.clear();
        self.direction_pointer = None;
        if let Some((clock, expected)) = replay.parked.take() {
            self.resumed = clock.input_epoch() != expected;
        }
        self.device_input = Some(Input::default());
        let input = replay.sample(self);
        if !replay.script.is_recording() {
            self.device_input = Some(input);
        }
        self.replay = Some(replay);
        input
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct Probe {
        seen: Vec<(Input, usize, usize)>,
    }
    impl GameScene for Probe {
        type Command = ();
        type Event = ();
        const POINTER_LIMIT: usize = 2;
        fn update(&mut self, ctx: &mut GameContext<Self>) {
            self.seen
                .push((ctx.input, ctx.pointers.len(), ctx.taps.len()));
        }
    }

    #[test]
    fn replay_edges_follow_tick_boundaries_across_multiple_updates_and_stop_at_neutral() {
        let script = InputScript::parse(
            br#"{
            "version":1,"hz":60,"steps":[
                {"ticks":2,"direction":[1,1],"action":true},
                {"ticks":2,"secondary":true,"pointers":[
                    {"id":5,"phase":"down","at":[20,30]},
                    {"id":5,"phase":"up","at":[22,30]}
                ]}
            ]
        }"#,
        )
        .unwrap();
        let mut session = SceneRunner::new(Probe::default()).session();
        session.game.resize(Vec2::splat(100.));
        session.game.play_input(&script).unwrap();
        let device = Input {
            direction: Vec2::NEG_X,
            reset: true,
            ..Default::default()
        };
        session.game.pointer(PointerEvent {
            id: 99,
            phase: Contact::Down,
            position: Vec2::ONE,
        });
        assert_eq!(
            session.advance(std::time::Duration::from_millis(4), device),
            0
        );
        assert_eq!(
            session.advance(std::time::Duration::from_millis(96), device),
            6
        );
        let report = session.game.stop_input().unwrap();
        assert_eq!(
            (
                report.ticks,
                report.actions,
                report.secondary,
                report.pointers
            ),
            (4, 1, 1, 2)
        );
        let history = &session.game.scene.seen;
        assert_eq!(history.len(), 6);
        let axis = Vec2::ONE.normalize();
        assert_eq!(
            history[0],
            (
                Input {
                    direction: axis,
                    action: true,
                    ..Default::default()
                },
                0,
                0
            )
        );
        assert_eq!(
            history[1],
            (
                Input {
                    direction: axis,
                    ..Default::default()
                },
                0,
                0
            )
        );
        assert_eq!(
            history[2],
            (
                Input {
                    secondary: true,
                    ..Default::default()
                },
                2,
                1
            )
        );
        assert_eq!(history[3..], [(Input::default(), 0, 0); 3]);
        session.step(device);
        assert_eq!(session.game.scene.seen[6], (device, 0, 0));
    }

    #[test]
    fn pause_mid_contact_invalidates_capture_without_replaying_an_orphaned_release() {
        let script = InputScript::parse(
            br#"{"version":1,"hz":60,"repeat":true,"steps":[
            {"ticks":1,"pointers":[{"id":0,"phase":"down","at":[10,10]}]},
            {"ticks":1,"pointers":[{"id":0,"phase":"up","at":[10,10]}]}
        ]}"#,
        )
        .unwrap();
        let mut session = SceneRunner::new(Probe::default()).session();
        session.game.resize(Vec2::splat(200.));
        session.game.play_input(&script).unwrap();
        for _ in 0..5 {
            session.step(Input::default());
        }
        session.pause(true);
        session.pause(false);
        session.step(Input::default());
        let report = session.game.stop_input().unwrap();
        assert_eq!((report.ticks, report.pointers), (5, 5));
        assert!(report.error.unwrap().contains("tick 5"));
        assert_eq!(session.game.scene.seen[5].1, 0);
    }

    #[test]
    fn preview_pause_preserves_the_script_but_a_focus_change_still_interrupts() {
        let script = InputScript::parse(
            br#"{"version":1,"hz":60,"steps":[
            {"ticks":1,"pointers":[{"id":1,"phase":"down","at":[10,10]}]},
            {"ticks":1,"pointers":[{"id":1,"phase":"up","at":[10,10]}]}
        ]}"#,
        )
        .unwrap();
        for lose_focus in [false, true] {
            let mut session = SceneRunner::new(Probe::default()).session();
            let clock = crate::FrameControl::new(crate::RenderMode::Display);
            session.game.play_input(&script).unwrap();
            session.game.resize(Vec2::splat(100.));
            session.step(Input::default());
            session.game.pause_view(&clock);
            if lose_focus {
                clock.cancel_input();
            }
            clock.set_mode(crate::RenderMode::OnDemand);
            session.cancel_input();
            session.step(Input::default());
            assert_eq!(
                session.game.input_report().unwrap().error.is_some(),
                lose_focus
            );
            assert_eq!(session.game.scene.seen[1].1, usize::from(!lose_focus));
            assert_eq!(
                session.game.stop_input().unwrap().ticks,
                if lose_focus { 1 } else { 2 }
            );
            assert!(session.game.input_report().is_none());
        }
    }
    #[test]
    fn over_capacity_does_not_consume_the_existing_queue() {
        let s = InputScript::parse(
            br#"{"version":1,"hz":60,"steps":[{"ticks":1,"pointers":[
            {"id":1,"phase":"down","at":[5,5]},
            {"id":1,"phase":"move","at":[5,6]},
            {"id":1,"phase":"cancel","at":[5,6]}
        ]}]}"#,
        )
        .unwrap();
        let mut game = SceneRunner::new(Probe::default());
        game.resize(Vec2::splat(100.));
        game.pointer(PointerEvent {
            id: 2,
            phase: Contact::Down,
            position: Vec2::ONE,
        });
        assert!(
            game.play_input(&s)
                .unwrap_err()
                .to_string()
                .contains("POINTER_LIMIT")
        );
        game.tick(Input::default());
        assert_eq!(game.scene.seen, [(Input::default(), 1, 1)]);
    }
}

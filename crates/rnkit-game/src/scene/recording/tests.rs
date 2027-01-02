use super::*;
use crate::{SceneTest, input::Action, ui::Insets};
use bevy::math::vec2;

#[derive(Debug, PartialEq)]
struct Tick {
    input: Input,
    device: Option<Input>,
    actions: Actions,
    direction: bool,
    taps: Vec<Vec2>,
    contacts: Vec<(Contact, Vec2)>,
    resumed: bool,
}
#[derive(Default)]
struct Probe(Vec<Tick>);
impl GameScene for Probe {
    type Command = ();
    type Event = ();
    const TICK_RATE: crate::TickRate = crate::TickRate::HZ_120;
    fn update(&mut self, c: &mut GameContext<Self>) {
        self.0.push(Tick {
            input: c.input,
            device: c.device_input,
            actions: c.actions,
            direction: c.direction_pointer.is_some(),
            resumed: c.resumed,
            taps: c.taps.to_vec(),
            contacts: c.pointers.iter().map(|p| (p.phase, p.position)).collect(),
        });
    }
}

fn event(id: u64, phase: Contact, x: f32, y: f32) -> PointerEvent {
    PointerEvent {
        id,
        phase,
        position: vec2(x, y),
    }
}

#[test]
fn mixed_edges_holds_touch_hud_and_taps_round_trip_per_fixed_tick() {
    let mut game = SceneRunner::new(Probe::default()).session();
    let size = vec2(840., 460.);
    let insets = Insets {
        left: 20.,
        top: 10.,
        bottom: 20.,
        right: 20.,
    };
    assert!(game.game.viewport(size, insets));
    game.game.start_recording().unwrap();
    assert!(game.game.start_recording().is_err());
    assert!(game.game.finish_recording().is_err());
    let script = InputScript::parse(br#"{"version":1,"hz":120,"steps":[{"ticks":1}]}"#).unwrap();
    assert!(game.game.play_input(&script).is_err());
    let high = Action::new(63);
    let mut state = Actions {
        look: vec2(0.25, 0.375),
        mouse: vec2(-2., 4.),
        scroll: vec2(0., 3.),
        ..Default::default()
    };
    state.press(high);
    state.press(Action::ATTACK);
    state.release(Action::ATTACK);
    game.game.sample(state);
    game.game.devices(
        Some(Input {
            direction: Vec2::ONE,
            action: true,
            ..Default::default()
        }),
        Some(u64::MAX),
    );
    game.game.pointer(event(u64::MAX, Contact::Down, 25., 52.));
    game.game
        .pointer(event(652034103, Contact::Down, 748., 425.));
    let mut control = Input {
        direction: Vec2::NEG_ONE,
        action: true,
        secondary: true,
        reset: false,
    };
    game.step(control);
    control.action = false;
    control.secondary = false;
    for _ in 0..240 {
        game.step(control);
    }
    let status = game.game.recording_status().unwrap();
    assert_eq!((status.ticks, status.steps, status.contacts), (241, 1, 2));
    assert!(
        game.game
            .finish_recording()
            .unwrap_err()
            .to_string()
            .contains("Release")
    );
    game.game
        .pointer(event(652034103, Contact::Move, 730., 394.));
    game.game
        .pointer(event(652034103, Contact::Cancel, 734., 408.));
    game.game.tap(vec2(42., 30.));
    game.step(Input {
        reset: true,
        ..Default::default()
    });
    game.game.devices(Some(Input::default()), None);
    game.game.pointer(event(u64::MAX, Contact::Up, 35., 46.));
    game.game.sample(Actions::default());
    game.step(Input::default());
    let script = game.game.finish_recording().unwrap();
    assert_eq!(script.steps().len(), 3);
    assert_eq!(script.steps()[0].ticks, 241);
    assert_eq!(script.steps()[0].pointers[1].at, [-72., -15.]);
    assert_eq!(script.controls(0).unwrap().direction_pointer, Some(0));
    assert!(game.game.recording_status().is_none());
    assert!(game.game.start_recording().is_err());
    let json = serde_json::to_string(&script).unwrap();
    assert!(!json.contains("652034103") && !json.contains(&u64::MAX.to_string()));
    assert_eq!(script.viewport().unwrap().size, size.to_array());
    assert_eq!(script.viewport().unwrap().insets, [20., 10., 20., 20.]);
    let mut test = SceneTest::for_input(Probe::default(), &script).unwrap();
    let replay = test
        .play_input(&InputScript::parse(json.as_bytes()).unwrap())
        .unwrap();
    assert_eq!(
        (
            replay.ticks,
            replay.actions,
            replay.secondary,
            replay.resets,
            replay.pointers
        ),
        (243, 1, 1, 1, 5)
    );
    assert_eq!(game.game.scene.0.len(), test.scene().0.len());
    for (i, (live, played)) in game.game.scene.0.iter().zip(&test.scene().0).enumerate() {
        assert_eq!(live, played, "Tick {i}");
    }
    assert!(test.scene().0[0].actions.pressed(Action::ATTACK));
    assert!(test.scene().0[0].actions.released(Action::ATTACK));
    assert!(test.scene().0[161].actions.held(high));
    assert!(test.scene().0[242].actions.released(high));
}

#[test]
fn changed_layout_cannot_be_reported_as_a_complete_take_even_without_touches() {
    let mut game = SceneTest::new(Probe::default());
    game.start_recording().unwrap();
    game.step(Input::default());
    game.viewport(
        vec2(1280., 720.),
        Insets {
            bottom: 32.,
            ..Default::default()
        },
    )
    .unwrap();
    game.step(Input::default());
    assert!(
        game.finish_recording()
            .unwrap_err()
            .to_string()
            .contains("area changed")
    );
    assert_eq!(game.recording_status().unwrap().ticks, 1);
}

#[test]
fn focus_reset_cancels_pending_contacts_and_live_keys() {
    let mut game = SceneRunner::new(Probe::default()).session();
    game.game.resize(Vec2::splat(128.));
    game.game.start_recording().unwrap();
    game.game.pointer(event(1, Contact::Down, 30., 30.));
    game.step(Input::default());
    game.game.cancel_input();
    game.step(Input::default());
    let script = game.game.finish_recording().unwrap();
    let mut p = SceneRunner::new(Probe::default()).session();
    p.game.resize(Vec2::splat(128.));
    p.game.play_input(&script).unwrap();
    assert!(p.game.start_recording().is_err());
    for _ in 0..3 {
        p.game.sample(Actions {
            down: 7,
            ..Default::default()
        });
        p.step(Input {
            action: true,
            ..Default::default()
        });
    }
    let ticks = &p.game.scene.0;
    assert_eq!(&ticks[..2], &game.game.scene.0);
    assert_eq!(ticks[2].actions, Actions::default());
    assert_eq!(ticks[2].input, Input::default());
    assert!(p.game.stop_input().unwrap().error.is_none());
}

#[test]
fn scene_test_records_the_same_steps_it_can_replay() {
    let mut a = SceneTest::new(Probe::default());
    a.start_recording().unwrap();
    a.advance_ticks(
        30,
        Input {
            direction: Vec2::X,
            ..Default::default()
        },
    );
    a.tap(vec2(60., 244.)).unwrap();
    a.advance_ticks(15, Input::default());
    assert_eq!(a.recording_status().unwrap().steps, 3);
    let script = a.finish_recording().unwrap();
    let mut b = SceneTest::new(Probe::default());
    b.play_input(&script).unwrap();
    assert_eq!(a.scene().0, b.scene().0);
    assert_eq!(a.ticks(), 47);
}

#[test]
fn interrupted_input_cannot_be_exported_as_a_complete_take() {
    let mut game = SceneRunner::new(Probe::default()).session();
    game.game.resize(Vec2::splat(400.));
    game.game.start_recording().unwrap();
    game.game.pointer(event(55, Contact::Down, 20., 20.));
    game.step(Input::default());
    game.game.resize(Vec2::splat(390.));
    game.step(Input::default());
    let reason = game.game.recording_status().unwrap().error.unwrap();
    assert!(reason.contains("changed"));
    assert!(game.game.recording_prefix().is_err());
    assert!(game.game.finish_recording().is_err());
    game.game.cancel_recording();
    assert!(game.game.recording_status().is_none());
    let mut game = SceneTest::new(Probe::default());
    game.start_recording().unwrap();
    game.advance_ticks(
        590,
        Input {
            action: true,
            ..Default::default()
        },
    );
    let status = game.recording_status().unwrap();
    assert_eq!((status.steps, status.ticks), (512, 512));
    assert!(status.error.unwrap().contains("512"));
    assert_eq!(game.ticks(), 590);
    let prefix = game.recording_prefix().unwrap();
    assert_eq!(prefix.ticks(), 512);
    assert_eq!(serde_json::to_vec(&prefix).unwrap().len(), status.bytes);
    assert!(game.finish_recording().is_err());
    game.cancel_recording();
}

#[test]
fn recovery_chooses_the_last_complete_gesture_after_a_change_of_size() {
    let mut game = SceneRunner::new(Probe::default()).session();
    game.game.resize(Vec2::splat(400.));
    game.game.start_recording().unwrap();
    for phase in [Contact::Down, Contact::Up] {
        game.game.pointer(event(41, phase, 40., 40.));
        game.step(Input::default());
    }
    for _ in 0..100 {
        game.step(Input::default());
        let size = serde_json::to_vec(&game.game.recording_snapshot().unwrap())
            .unwrap()
            .len();
        assert_eq!(game.game.recording_status().unwrap().bytes, size);
    }
    game.game.pointer(event(63, Contact::Down, 24., 30.));
    game.step(Input::default());
    assert!(game.game.recording_prefix().is_err());
    game.game.resize(Vec2::splat(300.));
    game.step(Input::default());
    let status = game.game.recording_status().unwrap();
    assert_eq!(
        (status.ticks, status.contacts, status.recoverable_ticks),
        (103, 1, 102)
    );
    assert!(game.game.finish_recording().is_err());
    let input = game.game.recording_prefix().unwrap();
    assert_eq!(input.ticks(), 102);
    let mut test = SceneTest::for_input(Probe::default(), &input).unwrap();
    let result = test.play_input(&input).unwrap();
    assert_eq!((result.pointers, result.ticks), (2, 102));
    assert!(game.game.finish_recording().is_err());
}

#[test]
fn compact_json_budget_stops_dense_motion_early_without_losing_previous_input() {
    let mut game = SceneRunner::new(Probe::default()).session();
    game.game.resize(Vec2::splat(1024.));
    game.game.start_recording().unwrap();
    for tick in 0..512 {
        let t = tick as f32;
        game.game.sample(Actions {
            look: vec2(0.45, 0.75),
            mouse: vec2(t + 1., t + 5.),
            scroll: vec2(0., 1.5),
            ..Default::default()
        });
        game.step(Input {
            direction: vec2(0.3, 0.4),
            ..Default::default()
        });
    }
    let status = game.game.recording_status().unwrap();
    assert!(status.error.unwrap().contains("24 KiB"));
    assert!(status.bytes <= 24 * 1024 && status.bytes > 23 * 1024 && status.steps < 512);
    let input = game.game.recording_prefix().unwrap();
    assert_eq!(status.bytes, serde_json::to_vec(&input).unwrap().len());
    assert_eq!(input.ticks(), status.recoverable_ticks);
    assert!(game.game.finish_recording().is_err());
    let mut test = SceneTest::for_input(Probe::default(), &input).unwrap();
    test.play_input(&input).unwrap();
    assert_eq!(test.scene().0, game.game.scene.0[..status.ticks as usize]);
}

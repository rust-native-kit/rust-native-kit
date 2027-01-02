//! Public API contract. Also runs with no renderer or native UI features.
use rnkit_game::{
    bevy::{app::App, ecs::prelude::*, time::Time},
    prelude::*,
};
use std::time::Duration;

#[derive(Default)]
struct Match {
    ticks: Vec<(u64, bool)>,
}
#[derive(Default, Resource)]
struct Recorded(Vec<(u64, u8, u64, Duration)>);
impl GameScene for Match {
    type Command = ();
    type Event = ();
    fn update(&mut self, ctx: &mut GameContext<Self>) {
        self.ticks.push((ctx.tick, ctx.input.action));
    }
    fn install_simulation(app: &mut App) {
        app.init_resource::<Recorded>()
            .add_systems(GameTick, log::<0>.in_set(TickStage::Begin))
            .add_systems(GameTick, log::<1>.in_set(TickStage::BeforePhysics))
            .add_systems(GameTick, log::<2>.in_set(TickStage::AfterPhysics))
            .add_systems(GameTick, log::<3>.in_set(TickStage::End));
    }
}
fn log<const STAGE: u8>(
    clock: Res<TickTime>,
    time: Res<Time>,
    mut records: ResMut<Recorded>,
    s: Res<Session<SceneRunner<Match>>>,
) {
    assert!((time.delta_secs() - clock.delta()).abs() < 1e-7);
    records
        .0
        .push((clock.index, STAGE, s.ticks, time.elapsed()));
}

#[test]
fn batched_frames_and_explicit_steps_have_identical_system_order() {
    let mut realtime = SceneRunner::new(Match::default()).simulation();
    let press = Input {
        action: true,
        ..Default::default()
    };
    let none = Input::default();
    assert_eq!(realtime.advance(Duration::from_millis(4), press), 0);
    assert_eq!(realtime.advance(Duration::from_millis(96), none), 6);
    for _ in 0..9 {
        assert_eq!(realtime.advance(Duration::from_millis(100), none), 6);
    }
    let mut explicit = SceneRunner::new(Match::default()).simulation();
    explicit.step(press);
    for _ in 1..60 {
        explicit.step(none);
    }
    let a = &realtime.world().resource::<Recorded>().0;
    assert_eq!(a, &explicit.world().resource::<Recorded>().0);
    assert_eq!(a.len(), 240);
    assert_eq!(a.last(), Some(&(59, 3, 60, Duration::from_secs(1))));
    for (n, record) in a.iter().enumerate() {
        let index = n as u64 / 4;
        assert_eq!(
            (record.0, record.1, record.2),
            (index, (n % 4) as u8, index + u64::from(n % 4 != 0))
        );
    }
    assert_eq!(
        explicit.session().game.scene.ticks,
        realtime.session().game.scene.ticks
    );
    assert_eq!(
        explicit
            .session()
            .game
            .scene
            .ticks
            .iter()
            .filter(|(_, a)| *a)
            .count(),
        1
    );
    assert_eq!(
        realtime.world().resource::<Time>().delta(),
        Duration::from_millis(100)
    );
}

#[test]
fn pause_hitch_and_resume_leave_no_backlog() {
    let mut sim = SceneRunner::new(Match::default()).simulation();
    sim.session_mut().pause(true);
    sim.step(Input {
        action: true,
        ..Default::default()
    });
    assert_eq!(sim.advance(Duration::from_secs(9), Input::default()), 0);
    assert!(sim.world().resource::<Recorded>().0.is_empty());
    sim.session_mut().pause(false);
    assert_eq!(sim.advance(Duration::from_millis(300), Input::default()), 6);
    assert_eq!(sim.session().discarded_time(), Duration::from_millis(200));
    assert_eq!(sim.advance(Duration::ZERO, Input::default()), 0);
    assert!(sim.session().game.scene.ticks.iter().all(|(_, p)| !*p));
}

#[derive(Default)]
struct Fast {
    distance: f64,
    action_count: u64,
}
impl GameScene for Fast {
    const TICK_RATE: TickRate = TickRate::HZ_120;
    type Event = ();
    type Command = ();
    fn update(&mut self, ctx: &mut GameContext<Self>) {
        assert_eq!(ctx.delta(), 1. / 120.);
        assert_eq!(ctx.tick_rate(), Self::TICK_RATE);
        assert!((ctx.seconds() - self.distance).abs() < 0.000005);
        self.distance += ctx.delta() as f64;
        if ctx.input.action {
            self.action_count += 1;
        }
    }
}
#[test]
fn frequency_is_independent_of_the_display_rate() {
    for display in [24u64, 30, 50, 60, 90, 119, 120, 144, 165, 240] {
        let mut sim = SceneRunner::new(Fast::default()).simulation();
        let mut normal = SceneRunner::new(Match::default()).session();
        let mut last = 0;
        for frame in 1..=display {
            let stamp = frame * 1_000_000_000 / display;
            let duration = Duration::from_nanos(stamp - last);
            let input = Input {
                action: frame == 1,
                ..Default::default()
            };
            sim.advance(duration, input);
            normal.advance(duration, input);
            last = stamp;
        }
        assert_eq!(normal.ticks, 60);
        assert_eq!(sim.session().ticks, 120);
        assert_eq!(sim.session().elapsed(), Duration::from_secs(1));
        assert_eq!(sim.session().game.scene.action_count, 1);
        assert!((sim.session().game.scene.distance - 1.).abs() < 1e-6);
        assert_eq!(sim.world().resource::<TickTime>().rate, TickRate::HZ_120);
    }
}
#[test]
fn double_rate_keeps_the_same_default_time_debt_limit() {
    let mut game = SceneRunner::new(Fast::default()).session();
    assert_eq!(
        game.advance(Duration::from_millis(160), Input::default()),
        12
    );
    assert_eq!(game.discarded_time(), Duration::from_millis(60));
    assert!(TickRate::try_new(0).is_none());
    assert!(TickRate::try_new(1_000_000_001).is_none());
    for rate in [30, 59, 60, 90, 120, 144, 240, 1000] {
        let clock = TickRate::new(rate);
        let total: Duration = (0..rate as u64).map(|i| clock.duration_of(i)).sum();
        assert_eq!(total, Duration::from_secs(1));
    }
}

#[test]
fn nested_tick_world_matches_the_application_schedule_and_has_its_own_clock() {
    let mut nested = TickWorld::new(SceneRunner::new(Match::default()));
    nested.configure(|world, schedule| {
        world.init_resource::<Recorded>();
        schedule.add_systems((
            log::<0>.in_set(TickStage::Begin),
            log::<1>.in_set(TickStage::BeforePhysics),
            log::<2>.in_set(TickStage::AfterPhysics),
            log::<3>.in_set(TickStage::End),
        ));
    });
    let mut outer = SceneRunner::new(Match::default()).simulation();
    for i in 0..120 {
        let elapsed = TickRate::HZ_120.duration_of(i);
        let input = Input {
            action: i == 12,
            ..Default::default()
        };
        assert_eq!(
            nested.advance(elapsed, input),
            outer.advance(elapsed, input)
        );
    }
    assert_eq!(
        nested.world().resource::<Recorded>().0,
        outer.world().resource::<Recorded>().0
    );
    assert_eq!(
        nested.session().game.scene.ticks,
        outer.session().game.scene.ticks
    );
    nested.step(Input::default());
    assert_eq!((nested.session().ticks, outer.session().ticks), (61, 60));
    nested.session_mut().pause(true);
    nested.step(Input::default());
    assert_eq!(nested.session().ticks, 61);
}

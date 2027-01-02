#![cfg(all(feature = "physics2d", feature = "physics3d"))]
use rnkit_game::bevy::{prelude::*, time::TimeUpdateStrategy};
use rnkit_game::physics2d::prelude as r2;
use rnkit_game::physics3d::prelude as r3;
#[derive(Resource, Default)]
struct Steps(u32);
#[test]
fn both_dimensions_settle_on_separate_floors() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, TransformPlugin))
        .insert_resource(TimeUpdateStrategy::ManualDuration(
            std::time::Duration::from_nanos(16_666_667),
        ))
        .add_plugins(rnkit_game::PhysicsPlugin)
        .init_resource::<Steps>()
        .add_systems(FixedUpdate, |mut s: ResMut<Steps>| s.0 += 1);
    let w = app.world_mut();
    w.spawn((
        r2::RigidBody::Fixed,
        r2::Collider::cuboid(10., 0.1),
        Transform::default(),
    ));
    w.spawn((
        r3::RigidBody::Fixed,
        r3::Collider::cuboid(10., 0.1, 10.),
        Transform::default(),
    ));
    let a = w
        .spawn((
            r2::RigidBody::Dynamic,
            r2::Collider::ball(0.5),
            Transform::from_xyz(0., 5., 0.),
        ))
        .id();
    let b = w
        .spawn((
            r3::RigidBody::Dynamic,
            r3::Collider::ball(0.5),
            Transform::from_xyz(0., 5., 0.),
        ))
        .id();
    app.finish();
    app.cleanup();
    #[cfg(feature = "window")]
    {
        use rnkit_game::host::Controls;
        app.insert_resource(Controls {
            paused: true,
            ..default()
        });
        for _ in 0..12 {
            app.update();
        }
        for id in [a, b] {
            assert_eq!(app.world().get::<Transform>(id).unwrap().translation.y, 5.);
        }
        app.world_mut().resource_mut::<Controls>().paused = false;
    }
    let already = app.world().resource::<Steps>().0;
    for _ in 0..(240 + u32::from(already == 0)) {
        app.update();
    }
    let w = app.world();
    let y2 = w.get::<Transform>(a).unwrap().translation.y;
    let y3 = w.get::<Transform>(b).unwrap().translation.y;
    let steps = w.resource::<Steps>().0 - already;
    println!("steps={steps} 2D={y2}m 3D={y3}m");
    assert_eq!(steps, 240);
    assert!((y2 - 0.6).abs() < 0.02 && (y3 - 0.6).abs() < 0.02);
}

#[derive(Default)]
struct Paired<const RATE: u32>;
impl<const RATE: u32> rnkit_game::GameScene for Paired<RATE> {
    const TICK_RATE: rnkit_game::TickRate = rnkit_game::TickRate::new(RATE);
    type Event = ();
    type Command = ();
    fn update(&mut self, _: &mut rnkit_game::GameContext<Self>) {}
    fn install_simulation(app: &mut App) {
        use rnkit_game::{GameTick, PhysicsPlugin, TickStage};
        app.add_plugins(PhysicsPlugin)
            .init_resource::<Samples>()
            .add_systems(GameTick, observe_bodies.in_set(TickStage::AfterPhysics));
    }
}
#[derive(Default, Resource)]
struct Samples(Vec<(u64, f32, f32)>);
#[derive(Resource)]
struct Bodies(Entity, Entity);
fn observe_bodies(
    clock: Res<rnkit_game::TickTime>,
    ids: Res<Bodies>,
    transforms: Query<&Transform>,
    mut samples: ResMut<Samples>,
) {
    samples.0.push((
        clock.index,
        transforms.get(ids.0).unwrap().translation.y,
        transforms.get(ids.1).unwrap().translation.y,
    ));
}
fn simulation<const RATE: u32>() -> rnkit_game::Simulation<rnkit_game::SceneRunner<Paired<RATE>>> {
    let mut sim = rnkit_game::SceneRunner::new(Paired::<RATE>).simulation();
    let world = sim.world_mut();
    let two = world
        .spawn((
            r2::RigidBody::Dynamic,
            r2::Collider::ball(0.25),
            Transform::from_xyz(0., 10., 0.),
        ))
        .id();
    let three = world
        .spawn((
            r3::RigidBody::Dynamic,
            r3::Collider::ball(0.25),
            Transform::from_xyz(0., 10., 0.),
        ))
        .id();
    world.insert_resource(Bodies(two, three));
    sim
}
#[test]
fn both_physics_backends_track_the_same_clock_as_the_game() {
    use std::time::Duration;
    let mut server = simulation::<60>();
    let mut client = simulation::<60>();
    client.session_mut().pause(true);
    client.advance(Duration::from_secs(2), default());
    assert!(client.world().resource::<Samples>().0.is_empty());
    client.session_mut().pause(false);
    for _ in 0..60 {
        server.step(default());
    }
    for _ in 0..10 {
        assert_eq!(client.advance(Duration::from_millis(100), default()), 6);
    }
    let a = &server.world().resource::<Samples>().0;
    let b = &client.world().resource::<Samples>().0;
    assert_eq!(a.len(), 60);
    assert_eq!(a, b);
    for (n, &(tick, two, three)) in a.iter().enumerate() {
        assert_eq!(tick, n as u64);
        assert!(
            (two - three).abs() < 0.001,
            "tick {tick} 2D {two}, 3D {three}"
        );
        if n > 0 {
            assert!(two < a[n - 1].1 && three < a[n - 1].2);
        }
    }
    assert!((a[59].1 - 5.095).abs() < 0.1);
}
#[test]
fn rapier_respects_the_scene_rate_in_both_dimensions() {
    let mut scene = simulation::<120>();
    for _ in 0..60 {
        assert_eq!(
            scene.advance(std::time::Duration::from_nanos(16_666_667), default()),
            2
        );
    }
    let samples = &scene.world().resource::<Samples>().0;
    assert_eq!(samples.len(), 120);
    for (i, y, z) in samples {
        let t = (*i + 1) as f32 / 120.;
        let expected = 10. - 4.905 * t * t;
        assert!(
            (*y - expected).abs() < 0.08 && (*z - expected).abs() < 0.08,
            "{i} expected {expected}, 2D {y} 3D {z}"
        );
    }
}

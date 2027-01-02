use bevy::prelude::*;
use rnkit_game_core::{Game, GameTick, Input, Simulation, TickStage};
use rnkit_game_net::*;
use std::time::Duration;
fn input(peer: Peer, sequence: u64) -> InputFrame<Motion> {
    InputFrame {
        stream: peer.stream(),
        sequence,
        input: Motion {
            direction: [1., 0.],
            ..Default::default()
        },
    }
}

#[test]
fn load_is_per_connection_and_player_identity_stays_on_the_server() {
    let mut server = ServerInputs::<Motion>::new(Limits::new(2, 2, 8).unwrap());
    let a = server.connect(PlayerId(20)).unwrap();
    let b = server.connect(PlayerId(10)).unwrap();
    assert_eq!(
        server.connect(PlayerId(10)),
        Err(NetError::AlreadyConnected)
    );
    assert_eq!(server.connect(PlayerId(30)), Err(NetError::Full));
    assert_eq!(server.submit(b, input(a, 1)), Err(NetError::Disconnected));
    assert_eq!(
        server.submit(a, input(a, u64::MAX)),
        Err(NetError::Sequence)
    );
    for x in [f32::INFINITY, f32::NAN, -1.01, 1.01] {
        let mut frame = input(a, 1);
        frame.input.direction[0] = x;
        assert_eq!(server.submit(a, frame), Err(NetError::Input));
    }
    server.submit(a, input(a, 1)).unwrap();
    server.submit(a, input(a, 3)).unwrap();
    assert_eq!(server.submit(a, input(a, 2)), Err(NetError::Stale));
    for _ in 0..10000 {
        assert_eq!(server.submit(a, input(a, 4)), Err(NetError::Full));
    }
    server.submit(b, input(b, 1)).unwrap();
    assert_eq!(server.stats().peak_pending, 3);
    assert_eq!(server.snapshot(a, ()).unwrap().acknowledged, 0);
    let players = server.step();
    assert_eq!(players[0].peer, b);
    assert_eq!(players[1].peer, a);
    assert_eq!(players[1].acknowledged, 1);
    assert_eq!(server.stats().pending, 1);
    server.submit(a, input(a, 4)).unwrap();
    let players = server.step();
    assert!(players[0].input.is_none());
    assert_eq!(players[1].acknowledged, 3);
    server.disconnect(a).unwrap();
    let fresh = server.connect(a.player()).unwrap();
    assert_ne!(a, fresh);
    assert_eq!(
        server.submit(fresh, input(a, 5)),
        Err(NetError::Disconnected)
    );
    assert_eq!(server.disconnect(a), Err(NetError::Disconnected));
    assert_eq!(server.snapshot(a, ()), Err(NetError::Disconnected));
    assert_eq!(server.stats().pending, 0);
    server.submit(fresh, input(fresh, 1)).unwrap();
    assert_eq!(server.step()[1].acknowledged, 1);
    assert_eq!(server.stats().consumed, 4);
    assert!(
        Motion::try_from(Input {
            reset: true,
            ..default()
        })
        .is_err()
    );
}

#[derive(Resource, Default)]
struct Trace(Vec<(u64, u64, bool)>);
struct Rules;
impl Game for Rules {
    fn tick_rate(&self) -> TickRate {
        TickRate::HZ_120
    }
    fn tick(&mut self, _: Input) {}
}

#[test]
fn gameplay_gets_one_input_each_fixed_tick_on_a_30hz_display() {
    let mut sim = Simulation::new(Rules).configure(|app| {
        app.add_plugins(ServerPlugin::<Motion>::default())
            .init_resource::<Trace>()
            .add_systems(
                GameTick,
                (|s: Res<ServerInputs<Motion>>, mut trace: ResMut<Trace>| {
                    let p = &s.steps()[0];
                    trace.0.push((s.tick(), p.acknowledged, p.input.is_some()));
                })
                .in_set(TickStage::Gameplay),
            );
    });
    let peer = {
        let mut server = sim.world_mut().resource_mut::<ServerInputs<Motion>>();
        let peer = server.connect(PlayerId(7)).unwrap();
        for i in 1..=3 {
            server.submit(peer, input(peer, i)).unwrap();
        }
        peer
    };
    sim.session_mut().pause(true);
    sim.step(Input::default());
    assert_eq!(
        sim.world()
            .resource::<ServerInputs<Motion>>()
            .stats()
            .pending,
        3
    );
    sim.session_mut().pause(false);
    assert_eq!(
        sim.advance(Duration::from_nanos(33_333_334), Input::default()),
        4
    );
    assert_eq!(
        sim.world().resource::<Trace>().0,
        [(1, 1, true), (2, 2, true), (3, 3, true), (4, 3, false)]
    );
    let snapshot = sim
        .world()
        .resource::<ServerInputs<Motion>>()
        .snapshot(peer, 1.5)
        .unwrap();
    assert_eq!(snapshot.tick, sim.session().ticks);
    assert_eq!(snapshot.acknowledged, 3);
}

#[test]
fn correcting_prediction_does_not_replay_confirmed_motion() {
    let mut server = ServerInputs::new(Limits::default());
    let peer = server.connect(PlayerId(2)).unwrap();
    let first = server.snapshot(peer, 0.).unwrap();
    let mut client = Prediction::new(
        first,
        TickRate::HZ_120,
        3,
        |position: &mut f32, input: &Motion, delta| {
            *position += input.direction[0] * 120. * delta;
        },
    )
    .unwrap();
    let cmd = input(peer, 0).input;
    for _ in 0..3 {
        server.submit(peer, client.predict(cmd).unwrap()).unwrap();
    }
    assert_eq!(client.predict(cmd), Err(NetError::Full));
    assert_eq!(*client.state(), 3.);
    server.step();
    let snap = server.snapshot(peer, 0.25).unwrap();
    assert_eq!(client.reconcile(snap), Ok(2));
    assert_eq!(*client.state(), 2.25);
    assert_eq!(client.reconcile(snap), Err(NetError::Stale));
    for (next, error) in [
        (
            Snapshot {
                stream: StreamId(200),
                tick: 2,
                ..snap
            },
            NetError::Disconnected,
        ),
        (
            Snapshot {
                acknowledged: 6,
                tick: 2,
                ..snap
            },
            NetError::Sequence,
        ),
        (
            Snapshot {
                acknowledged: 0,
                tick: 2,
                ..snap
            },
            NetError::Stale,
        ),
    ] {
        assert_eq!(client.reconcile(next), Err(error));
        assert_eq!(*client.state(), 2.25);
        assert_eq!(client.pending().len(), 2);
    }
    server.step();
    server.step();
    assert_eq!(client.reconcile(server.snapshot(peer, 1.5).unwrap()), Ok(0));
    assert_eq!(*client.state(), 1.5);
}

#[test]
fn remote_interpolation_handles_missing_packets_and_long_uptimes() {
    let mut h = History::new(2).unwrap();
    let k = u64::MAX - 12;
    h.push(99, 1.).unwrap();
    h.push(k, 4.).unwrap();
    h.push(k + 6, 16.).unwrap();
    assert_eq!(h.push(k + 3, 0.), Err(NetError::Stale));
    let at = |tick| {
        h.sample(tick, 0.5)
            .unwrap()
            .interpolate(|a, b, w| a + (b - a) * w)
    };
    assert_eq!(at(0), 4.);
    assert_eq!(at(k + 2), 9.);
    assert_eq!(at(u64::MAX), 16.);
    assert!(h.sample(k, f32::NAN).is_none());
    h.clear();
    assert!(h.sample(k, 0.).is_none());
}

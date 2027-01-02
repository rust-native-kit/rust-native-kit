use bevy::prelude::*;
use rnkit_game_core::{Game, GameTick, Input, Simulation, TickStage};
use rnkit_game_net::*;
use std::time::Duration;

#[derive(Default)]
struct Rules {
    ticks: u64,
}
impl Game for Rules {
    fn tick_rate(&self) -> TickRate {
        TickRate::HZ_120
    }
    fn tick(&mut self, _: Input) {
        self.ticks += 1;
    }
}
#[derive(Default, Resource)]
struct Ledger(Vec<(u64, PlayerId, u64)>);
fn record(inputs: Res<ServerInputs<Motion>>, mut state: ResMut<Ledger>) {
    for p in inputs.steps() {
        if p.input.is_some() {
            state
                .0
                .push((inputs.tick(), p.peer.player(), p.acknowledged));
        }
    }
}
fn game(settings: ServerConfig) -> GameServer<Rules> {
    let sim = Simulation::new(Rules::default()).configure(|app| {
        app.init_resource::<Ledger>()
            .add_systems(GameTick, record.in_set(TickStage::End));
    });
    GameServer::from_simulation(sim, settings).unwrap()
}
fn input(peer: Peer, sequence: u64) -> InputFrame<Motion> {
    InputFrame {
        stream: peer.stream(),
        sequence,
        input: Motion::default(),
    }
}
#[test]
fn shared_clock_orders_players_and_terminates_old_streams() {
    let mut s = game(ServerConfig::default());
    let high = s.connect(PlayerId(99)).unwrap();
    let low = s.connect(PlayerId(2)).unwrap();
    for p in [high, low] {
        s.submit(p, input(p, 1)).unwrap();
        s.submit(p, input(p, 2)).unwrap();
    }
    assert_eq!(s.step().tick, 1);
    let b = s.reconnect(high).unwrap();
    assert_ne!(high.stream(), b.stream());
    assert_eq!(s.submit(b, input(high, 3)), Err(NetError::Disconnected));
    assert_eq!(s.reconnect(high), Err(NetError::Disconnected));
    assert_eq!(s.inputs().peer(high.player()), Some(b));
    assert_eq!(s.submit(high, input(b, 1)), Err(NetError::Disconnected));
    assert_eq!(s.snapshot(b, 1).unwrap().acknowledged, 0);
    s.step();
    assert_eq!(
        s.world().resource::<Ledger>().0,
        [
            (1, low.player(), 1),
            (1, high.player(), 1),
            (2, low.player(), 2)
        ]
    );
    assert_eq!(s.game().ticks, 2);
    assert_eq!(s.inputs().tick(), 2);
    assert_eq!(s.metrics().inputs.pending, 0);
    assert_eq!(
        (s.metrics().joined, s.metrics().left, s.metrics().online),
        (3, 1, 2)
    );
}

#[test]
fn only_accepted_input_prevents_expiry_and_dropped_frames_do_not_accumulate() {
    let mut s = game(ServerConfig {
        idle_ticks: 3,
        ..Default::default()
    });
    let dead = s.connect(PlayerId(4)).unwrap();
    let live = s.connect(PlayerId(5)).unwrap();
    for seq in 1..=3 {
        let mut bad = input(dead, seq);
        bad.input.direction[1] = f32::NAN;
        assert_eq!(s.submit(dead, bad), Err(NetError::Input));
        s.submit(live, input(live, seq)).unwrap();
        let frame = s.step();
        assert_eq!(frame.expired, usize::from(seq == 3));
    }
    assert_eq!(s.expired(), [dead]);
    assert_eq!(s.inputs().idle_ticks(dead), Err(NetError::Disconnected));
    assert_eq!(s.inputs().idle_ticks(live), Ok(0));
    assert!(s.connect(dead.player()).is_ok());
    s.step();
    assert!(s.expired().is_empty());
    assert_eq!(s.metrics().expired, 1);
}

#[test]
fn non_divisible_publications_and_exact_wakeup_deadlines_never_drift() {
    let mut s = game(ServerConfig {
        snapshot_hz: 37,
        ..Default::default()
    });
    let mut time = Duration::ZERO;
    let mut sent = 0;
    for tick in 1..=1200 {
        let dt = s.until_next_tick().unwrap();
        let first = dt - Duration::from_nanos(1);
        assert_eq!(s.advance(first).steps, 0);
        assert_eq!(s.until_next_tick(), Some(Duration::from_nanos(1)));
        let frame = s.advance(Duration::from_nanos(1));
        time += dt;
        assert_eq!((frame.tick, frame.steps), (tick, 1));
        sent += u64::from(frame.publish);
        assert_eq!(sent, tick * 37 / 120);
    }
    assert_eq!(time, Duration::from_secs(10));
    assert_eq!(s.metrics().publications, 370);
    assert_eq!(s.metrics().skipped_publications, 0);
    assert_eq!(s.metrics().discarded, Duration::ZERO);
}
#[test]
fn catchup_sends_only_latest_and_reports_lost_wall_time() {
    let mut s = game(ServerConfig {
        snapshot_hz: 120,
        ..Default::default()
    });
    let f = s.advance(Duration::from_secs(1));
    assert_eq!(f.steps, TickRate::HZ_120.max_steps());
    assert_eq!(f.skipped_publications, f.steps - 1);
    assert!(f.publish && f.discarded > Duration::ZERO);
    assert_eq!(s.metrics().publications, 1);
    assert_eq!(s.metrics().discarded, f.discarded);
    let f = s.advance(Duration::ZERO);
    assert!(!f.publish);
    assert_eq!(f.discarded, Duration::ZERO);
    assert_eq!(s.metrics().inputs.pending, 0);
}
#[test]
fn duplicate_plugins_started_worlds_and_invalid_rates_fail_before_startup() {
    for hz in [0, 121] {
        assert!(matches!(
            GameServer::<Rules>::with_config(
                Rules::default(),
                ServerConfig {
                    snapshot_hz: hz,
                    ..Default::default()
                }
            ),
            Err(NetError::Config)
        ));
    }
    let mut sim = Simulation::new(Rules::default());
    sim.advance(Duration::ZERO, Input::default());
    assert!(GameServer::<Rules>::from_simulation(sim, ServerConfig::default()).is_err());
    let sim = Simulation::new(Rules::default()).configure(|app| {
        app.add_plugins(ServerPlugin::<Motion>::default());
    });
    assert!(GameServer::<Rules>::from_simulation(sim, ServerConfig::default()).is_err());
}

#[test]
fn adjacent_idle_inputs_can_merge_but_never_swallow_motion_or_edges() {
    let mut s = game(ServerConfig {
        limits: Limits::new(2, 6, 16).unwrap(),
        ..Default::default()
    })
    .coalesce_idle_motion();
    let p = s.connect(PlayerId(1)).unwrap();
    let mut send = |seq, dir, action, secondary| {
        s.submit(
            p,
            InputFrame {
                stream: p.stream(),
                sequence: seq,
                input: Motion {
                    direction: [dir, 0.],
                    action,
                    secondary,
                },
            },
        )
    };
    send(1, 0., false, false).unwrap();
    send(2, 0., false, false).unwrap();
    send(3, 1., false, false).unwrap();
    send(4, 1., false, false).unwrap();
    send(5, 0., true, false).unwrap();
    send(6, 0., false, true).unwrap();
    send(7, 0., false, false).unwrap();
    send(8, 0., false, false).unwrap();
    assert_eq!(send(8, 0., false, false), Err(NetError::Stale));
    assert_eq!(send(9, f32::NAN, false, false), Err(NetError::Input));
    assert_eq!(send(9, 1., false, false), Err(NetError::Full));
    assert_eq!(send(18, 0., false, false), Err(NetError::Sequence));
    let stats = s.metrics().inputs;
    assert_eq!(
        (
            stats.accepted,
            stats.coalesced_idle,
            stats.pending,
            stats.peak_per_player
        ),
        (8, 2, 6, 6)
    );
    assert_eq!(
        (
            stats.rejected,
            stats.rejected_full,
            stats.rejected_stale,
            stats.rejected_input,
            stats.rejected_sequence
        ),
        (4, 1, 1, 1, 1)
    );
    for expected in [2, 3, 4, 5, 6, 8] {
        s.step();
        let step = &s.inputs().steps()[0];
        let input = step.input.unwrap();
        assert_eq!(step.acknowledged, expected);
        assert_eq!(input.direction[0] == 1., matches!(expected, 3 | 4));
        assert_eq!(
            (input.action, input.secondary),
            (expected == 5, expected == 6)
        );
    }
    let mut strict = game(ServerConfig::default());
    let other = strict.connect(PlayerId(1)).unwrap();
    for seq in 1..=4 {
        strict.submit(other, input(other, seq)).unwrap();
    }
    assert_eq!(strict.metrics().inputs.pending, 4);
    strict.disconnect(other).unwrap();
    assert_eq!(strict.metrics().inputs.cleared_on_leave, 4);
    assert_eq!(
        strict.submit(other, input(other, 5)),
        Err(NetError::Disconnected)
    );
    assert_eq!(strict.metrics().inputs.rejected_stream, 1);
}

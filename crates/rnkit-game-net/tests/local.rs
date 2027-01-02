#![cfg(not(target_arch = "wasm32"))]
use rnkit_game_core::{Game, Input, TickTime};
use rnkit_game_net::*;
use std::{
    collections::BTreeMap,
    net::{Ipv4Addr, UdpSocket},
    time::{Duration, Instant},
};

#[derive(Default)]
struct Rules {
    ticks: u64,
    positions: BTreeMap<PlayerId, i32>,
}
impl Game for Rules {
    fn tick_rate(&self) -> TickRate {
        TickRate::HZ_120
    }
    fn tick(&mut self, _: Input) {
        self.ticks += 1;
    }
}
impl Rules {
    fn apply(&mut self, steps: &[PlayerStep<Motion>], time: TickTime) {
        assert_eq!(time.index, self.ticks);
        for p in steps {
            let distance: i32 = p.inputs().map(|m| m.direction[0] as i32).sum();
            *self.positions.entry(p.peer.player()).or_default() += distance;
        }
    }
}
type Room = LocalServer<Rules>;
type Client = LocalClient<i32>;

fn room(slots: usize, idle: u64) -> Room {
    let config = ServerConfig {
        schema: 88,
        limits: Limits::new(slots, 32, 128).unwrap(),
        idle_ticks: idle,
        ..Default::default()
    };
    let server = GameServer::with_inputs(Rules::default(), config, Rules::apply)
        .unwrap()
        .catch_up();
    Room::bind(server, 0).unwrap()
}
fn view(game: &GameServer<Rules>, peer: Peer) -> i32 {
    game.game()
        .positions
        .get(&peer.player())
        .copied()
        .unwrap_or_default()
}
fn wait(mut f: impl FnMut() -> bool) {
    let start = Instant::now();
    while !f() {
        assert!(
            start.elapsed() < Duration::from_secs(2),
            "loopback receive timed out"
        );
        std::thread::yield_now();
    }
}
fn join(room: &mut Room) -> Client {
    let mut c = Client::connect(room.port(), room.protocol()).unwrap();
    wait(|| {
        room.advance(Duration::ZERO, view).unwrap();
        c.poll().unwrap();
        c.connected() && c.server_tick() == Some(room.server().ticks())
    });
    c
}
fn motion(x: f32) -> Motion {
    Motion {
        direction: [x, 0.],
        ..Default::default()
    }
}

#[test]
fn two_real_clients_get_distinct_views_and_rejoin_without_old_inputs() {
    let mut r = room(2, 30);
    let mut a = join(&mut r);
    let mut b = join(&mut r);
    let stream = a.stream().unwrap();
    let id = a.player().unwrap();
    assert_ne!(a.player(), b.player());
    assert_eq!(r.server().ticks(), 0);
    assert!(matches!(
        a.send(motion(2.)),
        Err(LocalError::Packet(NetError::Input))
    ));
    for tick in 1..=12 {
        assert_eq!(a.send(motion(1.)).unwrap(), tick);
        assert_eq!(b.send(motion(-1.)).unwrap(), tick);
        wait(|| {
            r.advance(Duration::ZERO, view).unwrap();
            r.server().inputs().stats().pending == 2
        });
        let frame = r.step(view).unwrap();
        assert_eq!(frame.publish, tick % 6 == 0);
    }
    let mut x = None;
    let mut y = None;
    wait(|| {
        x = a.poll().unwrap().or(x);
        y = b.poll().unwrap().or(y);
        a.acknowledged() == 12 && b.acknowledged() == 12
    });
    assert_eq!((x.unwrap().state, y.unwrap().state), (12, -12));
    assert_eq!(
        (r.traffic().snapshots, r.server().metrics().inputs.consumed),
        (6, 24)
    );
    assert_eq!(a.sent_sequence(), 12);
    a.send(motion(1.)).unwrap();
    wait(|| {
        r.advance(Duration::ZERO, view).unwrap();
        r.server().inputs().stats().pending == 1
    });
    a.reconnect().unwrap();
    assert_eq!(a.server_tick(), None);
    wait(|| {
        r.advance(Duration::ZERO, view).unwrap();
        a.poll().unwrap();
        a.connected()
    });
    assert_ne!(a.player(), Some(id));
    assert_ne!(a.stream(), Some(stream));
    assert_eq!((a.acknowledged(), a.sent_sequence()), (0, 0));
    assert_eq!(r.server().inputs().stats().pending, 0);
    assert!(matches!(
        a.send_frame(InputFrame {
            stream,
            sequence: 14,
            input: motion(1.)
        }),
        Err(LocalError::Packet(NetError::Disconnected))
    ));
    assert_eq!(a.send(motion(1.)).unwrap(), 1);
    wait(|| {
        r.advance(Duration::ZERO, view).unwrap();
        r.server().inputs().stats().pending == 1
    });
    r.step(view).unwrap();
    assert_eq!(r.server().game().positions[&id], 12);
    assert_eq!(r.server().game().positions[&a.player().unwrap()], 1);
    drop(b);
    a.disconnect().unwrap();
    wait(|| {
        r.advance(Duration::ZERO, view).unwrap();
        r.server().metrics().online == 0
    });
    let m = r.server().metrics();
    assert_eq!((m.joined, m.left, m.tick), (3, 3, 13));
}

fn refused(r: &mut Room, protocol: Protocol) -> LocalError {
    let mut c = Client::connect(r.port(), protocol).unwrap();
    let mut reason = None;
    wait(|| {
        r.advance(Duration::ZERO, view).unwrap();
        reason = c.poll().err();
        reason.is_some()
    });
    assert!(!c.connected());
    reason.unwrap()
}
#[test]
fn full_rate_and_schema_errors_are_actionable_and_do_not_occupy_slots() {
    let mut r = room(1, 3);
    let mut protocol = r.protocol();
    protocol.schema += 1;
    assert!(matches!(
        refused(&mut r, protocol),
        LocalError::Schema {
            client: 89,
            server: 88
        }
    ));
    protocol = r.protocol();
    protocol.rate = TickRate::HZ_60;
    assert!(matches!(
        refused(&mut r, protocol),
        LocalError::Rate {
            client: 60,
            server: 120
        }
    ));
    assert_eq!(r.server().metrics().joined, 0);
    let mut a = join(&mut r);
    let protocol = r.protocol();
    assert!(matches!(refused(&mut r, protocol), LocalError::Full));
    assert_eq!(r.server().metrics().online, 1);
    for _ in 0..3 {
        r.step(view).unwrap();
    }
    wait(|| matches!(a.poll(), Err(LocalError::Packet(NetError::Disconnected))));
    assert!(!a.connected());
    assert_eq!(r.server().metrics().expired, 1);
    let b = join(&mut r);
    assert_eq!(b.player(), Some(PlayerId(2)));
    assert_eq!(r.traffic().rejected, 3);
}
#[test]
fn oversized_and_malformed_datagrams_cannot_join_or_block_a_tick() {
    let mut r = room(1, 0);
    let s = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    s.connect((Ipv4Addr::LOCALHOST, r.port())).unwrap();
    s.send(&[0; 2048]).unwrap();
    s.send(&[0; 3]).unwrap();
    s.send(&[]).unwrap();
    wait(|| {
        r.advance(Duration::ZERO, view).unwrap();
        r.traffic().rejected >= 3
    });
    for _ in 0..48 {
        s.send(&[0; 24]).unwrap();
    }
    let frame = r.step(view).unwrap();
    assert_eq!(frame.tick, 1);
    assert!(r.traffic().rejected <= 3 + 32);
    assert_eq!(r.server().metrics().online, 0);
    let a = join(&mut r);
    assert_eq!(a.player(), Some(PlayerId(1)));
}
#[test]
fn an_oversized_player_view_does_not_interrupt_the_other_player() {
    let mut r = room(2, 0);
    let mut join_bytes = || {
        let mut c = LocalClient::<Vec<u8>>::connect(r.port(), r.protocol()).unwrap();
        wait(|| {
            r.advance(Duration::ZERO, |_, _| Vec::<u8>::new()).unwrap();
            c.poll().unwrap().is_some()
        });
        c
    };
    let a = join_bytes();
    let mut b = join_bytes();
    for _ in 1..6 {
        r.step(|_, _| Vec::<u8>::new()).unwrap();
    }
    let huge = vec![255_u8; 2000];
    let error = r
        .step(|_, p| {
            if Some(p.player()) == a.player() {
                &huge[..]
            } else {
                &[]
            }
        })
        .unwrap_err();
    assert!(matches!(
        error,
        LocalError::SnapshotSize {
            player: 1,
            budget: 1200
        }
    ));
    assert_eq!(r.traffic().snapshots, 3);
    wait(|| {
        b.poll().unwrap();
        b.server_tick() == Some(6)
    });
    assert_eq!(r.server().ticks(), 6);
}

#[test]
fn a_reusable_check_runs_both_views_on_the_real_game_clock() {
    let result = room(2, 120)
        .check_pair(|i, _| motion(if i == 0 { 1. } else { -1. }), view)
        .unwrap();
    assert_eq!(result.before_reconnect.map(|s| s.state), [120, -120]);
    assert_eq!(result.after_reconnect.map(|s| s.state), [240, -120]);
    assert_eq!(result.server.inputs.consumed, 480);
    assert_eq!(result.server.online, 0);
    assert_eq!(result.traffic.snapshots, 83);
    assert!(matches!(
        room(1, 0).check_pair(|_, _| motion(1.), view),
        Err(LocalError::Check(_))
    ));
}

#[test]
fn both_clients_confirm_new_inputs_after_each_network_fault_and_rejoin() {
    for profile in [
        NetworkProfile::Delay,
        NetworkProfile::Unstable,
        NetworkProfile::Outage,
    ] {
        let check = || {
            room(2, 300)
                .check_network(profile, |i, _| motion(if i == 0 { 1. } else { -1. }), view)
                .unwrap()
        };
        let result = check();
        let again = check();
        assert_eq!(result.network, again.network);
        assert_eq!(result.phases, again.phases);
        assert_eq!(result.pair.server, again.pair.server);
        for p in &result.phases {
            assert_eq!(p.impaired_ticks, 120);
            assert!((1..=30).contains(&p.recovery_ticks));
            assert!(p.peak_snapshot_age_ticks >= 6);
            assert!(p.peak_unconfirmed >= 12);
        }
        let net = result.network;
        assert_eq!(net.profile.as_str().parse(), Ok(profile));
        assert_eq!(net.inputs.offered, 480);
        assert_eq!(net.snapshots.offered, 80);
        assert_eq!(
            net.inputs.overflow
                + net.snapshots.overflow
                + net.inputs.retired
                + net.snapshots.retired,
            0
        );
        let pair = result.pair;
        let inputs = pair.server.inputs;
        assert_eq!(pair.server.online, 0);
        assert_eq!(pair.server.joined, 3);
        assert_eq!(pair.traffic.dropped, 0);
        assert_eq!(inputs.rejected, inputs.rejected_stale);
        for (i, views) in [pair.before_reconnect, pair.after_reconnect]
            .iter()
            .enumerate()
        {
            assert_eq!(views[0].tick, views[1].tick);
            assert_eq!(views[0].acknowledged, (i as u64 + 1) * 121);
            assert_eq!(views[1].acknowledged, 121);
            assert!(views[0].state > 0 && views[1].state < 0);
        }
        match profile {
            NetworkProfile::Delay => {
                assert_eq!(net.inputs.lost + net.snapshots.lost + inputs.rejected, 0);
                assert_eq!(net.inputs.max_delay_ticks, 6);
                assert_eq!(net.snapshots.max_delay_ticks, 6);
            }
            NetworkProfile::Unstable => {
                assert!(net.inputs.duplicates > 0 && net.snapshots.duplicates > 0);
                assert!(net.inputs.lost > 0 && net.snapshots.lost > 0);
                assert!(inputs.rejected_stale > net.inputs.duplicates);
                assert!(result.phases.iter().all(|p| p.stale_snapshots > 0));
                assert!(inputs.recovered > 0);
            }
            NetworkProfile::Outage => {
                assert_eq!(net.inputs.lost, 120);
                assert_eq!(net.snapshots.lost, 20);
                assert!(result.phases.iter().all(|p| p.peak_unconfirmed >= 30));
                // The 30 inputs of each interruption arrive with the next packet.
                assert!(inputs.recovered >= 120);
            }
        }
        assert_eq!((inputs.missed, inputs.dropped_late), (0, 0));
        assert_eq!(inputs.consumed, 484);
        assert_eq!(pair.after_reconnect.map(|s| s.state), [242, -121]);
    }
}

#[test]
fn leave_retires_delayed_views_and_inputs_before_new_stream() {
    let mut r = room(1, 120).with_network(NetworkProfile::Delay).unwrap();
    let mut c = join(&mut r);
    let before = c.stream();
    for _ in 0..5 {
        r.step(view).unwrap();
    }
    c.send(motion(1.)).unwrap();
    wait(|| {
        r.advance(Duration::ZERO, view).unwrap();
        r.network_stats().unwrap().inputs.pending == 1
    });
    r.step(view).unwrap();
    assert_eq!(r.network_stats().unwrap().snapshots.pending, 1);
    c.disconnect().unwrap();
    wait(|| {
        r.advance(Duration::ZERO, view).unwrap();
        r.server().metrics().online == 0
    });
    let net = r.network_stats().unwrap();
    assert_eq!(net.inputs.pending + net.snapshots.pending, 0);
    assert_eq!((net.inputs.retired, net.snapshots.retired), (1, 1));
    let mut next = join(&mut r);
    assert_ne!(before, next.stream());
    for _ in 0..12 {
        r.step(view).unwrap();
    }
    wait(|| {
        next.poll()
            .unwrap()
            .is_some_and(|s| s.tick == 12 && s.state == 0 && s.acknowledged == 0)
    });
    assert_eq!(r.server().inputs().stats().consumed, 0);
}

#[test]
fn a_profile_is_opt_in_and_checks_explain_invalid_session_settings() {
    let plain = room(2, 20);
    assert!(plain.network_stats().is_none());
    assert!("satellite".parse::<NetworkProfile>().is_err());
    let live = plain.with_network(NetworkProfile::Delay).unwrap();
    assert!(
        matches!(live.check_pair(|_,_| motion(1.),view),Err(LocalError::Check(msg)) if msg.contains("check_network"))
    );
    let idle = room(2, 1).check_network(NetworkProfile::Delay, |_, _| motion(1.), view);
    assert!(matches!(idle, Err(LocalError::Check(msg)) if msg.contains("idle_ticks")));
    let mut late = room(2, 60);
    late.step(view).unwrap();
    assert!(matches!(
        late.with_network(NetworkProfile::Outage),
        Err(LocalError::Config)
    ));
}

//! How far a player's own character is pulled back on an impaired link.
//! Distance is counted in inputs, so a correction of 5 is five ticks of
//! motion that the player saw and then lost. Real loopback sockets, simulated
//! time, no renderer.
#![cfg(not(target_arch = "wasm32"))]
use rnkit_game_core::{Game, Input, TickTime};
use rnkit_game_net::*;
use std::time::{Duration, Instant};

/// Distance walked and the number of button presses that took effect.
type Walk = (i64, u32);

struct Track {
    rate: TickRate,
    walk: Walk,
}
impl Game for Track {
    fn tick_rate(&self) -> TickRate {
        self.rate
    }
    fn tick(&mut self, _: Input) {}
}
fn advance(walk: &mut Walk, input: &Motion, _: f32) {
    walk.0 += input.direction[0] as i64;
    walk.1 += u32::from(input.action);
}
fn apply(track: &mut Track, players: &[PlayerStep<Motion>], _: TickTime) {
    for input in players.iter().flat_map(PlayerStep::inputs) {
        advance(&mut track.walk, input, 0.);
    }
}
fn view(server: &GameServer<Track>, _: Peer) -> Walk {
    server.game().walk
}
fn wait(mut ready: impl FnMut() -> bool) {
    let start = Instant::now();
    while !ready() {
        assert!(
            start.elapsed() < Duration::from_secs(2),
            "loopback did not deliver a sent packet"
        );
        std::thread::yield_now();
    }
}

#[derive(Debug)]
struct Report {
    sent: u64,
    applied: u64,
    presses: (u32, u32),
    /// Views that moved the local player after it was already drawn.
    corrections: usize,
    p95: i64,
    max: i64,
    /// Inputs the player is ahead of the server's confirmation.
    ahead: (u64, u64),
    /// Ticks on which no further input could be predicted.
    stalled: u64,
    /// Inputs still waiting at the server when the walk ended.
    waiting: usize,
    stats: ServerStats,
    bytes: u64,
}

/// Walk in one direction without letting go, pressing a button regularly.
/// Standing still would hide both lost inputs and an ever growing backlog.
fn walk(rate: TickRate, profile: Option<NetworkProfile>, seconds: u64) -> Report {
    let track = Track { rate, walk: (0, 0) };
    let config = ServerConfig {
        limits: Limits::new(1, 32, 128).unwrap(),
        ..Default::default()
    };
    let server = GameServer::with_inputs(track, config, apply)
        .unwrap()
        .catch_up();
    let mut room = LocalServer::bind(server, 0).unwrap();
    if let Some(profile) = profile {
        room = room.with_network(profile).unwrap();
    }
    let mut client = LocalClient::<Walk>::connect(room.port(), room.protocol()).unwrap();
    let mut first = None;
    wait(|| {
        room.advance(Duration::ZERO, view).unwrap();
        first = client.poll().unwrap().or(first);
        first.is_some()
    });
    let mut local = Prediction::<Motion, Walk>::new(first.unwrap(), rate, 128, advance).unwrap();
    let hz = u64::from(rate.hz());
    let (mut pulls, mut ahead) = (Vec::new(), Vec::new());
    let (mut presses, mut stalled) = (0, 0);
    let mut inbound = client.traffic().received;
    for tick in 1..=hz * seconds {
        let mut latest = None;
        wait(|| {
            latest = client.poll().unwrap().or(latest);
            client.traffic().received >= inbound
        });
        if let Some(snapshot) = latest {
            let drawn = local.state().0;
            local.reconcile(snapshot).unwrap();
            pulls.push((local.state().0 - drawn).abs());
        }
        ahead.push(client.sent_sequence() - client.acknowledged());
        let input = Motion {
            direction: [1., 0.],
            action: tick % 37 == 0,
            ..Default::default()
        };
        let received = room.traffic().received;
        match local.predict(input) {
            Ok(frame) => {
                presses += u32::from(input.action);
                client.send_frame(frame).unwrap();
                wait(|| {
                    room.advance(Duration::ZERO, view).unwrap();
                    room.traffic().received > received
                });
            }
            Err(NetError::Full) => {
                stalled += 1;
                client.resend().unwrap();
            }
            Err(error) => panic!("{error}"),
        }
        let sent = room.traffic().snapshots;
        room.step(view).unwrap();
        inbound += room.traffic().snapshots - sent;
    }
    let waiting = room.server().inputs().stats().pending;
    // Let the queues empty so an input that is only late is not called lost.
    for _ in 0..hz {
        room.step(view).unwrap();
    }
    assert_eq!(room.traffic().dropped + client.traffic().dropped, 0);
    let stats = room.server().inputs().stats();
    pulls.sort_unstable();
    ahead.sort_unstable();
    Report {
        sent: client.sent_sequence(),
        applied: stats.consumed,
        presses: (presses, room.server().game().walk.1),
        corrections: pulls.iter().filter(|d| **d != 0).count(),
        p95: pulls[pulls.len() * 95 / 100],
        max: *pulls.last().unwrap(),
        ahead: (ahead[ahead.len() / 2], *ahead.last().unwrap()),
        stalled,
        waiting,
        stats,
        bytes: room.traffic().bytes_in,
    }
}

#[test]
fn every_input_and_press_survives_loss_reordering_and_interruptions() {
    for rate in [TickRate::HZ_60, TickRate::HZ_120] {
        for profile in [
            None,
            Some(NetworkProfile::Delay),
            Some(NetworkProfile::Unstable),
            Some(NetworkProfile::Outage),
        ] {
            let r = walk(rate, profile, 5);
            let context = format!("{} Hz {profile:?} {r:?}", rate.hz());
            assert_eq!(r.applied, r.sent, "{context}");
            assert_eq!(r.presses.0, r.presses.1, "{context}");
            assert_eq!((r.corrections, r.max, r.stalled), (0, 0, 0), "{context}");
            assert!(r.waiting <= 8, "{context}");
        }
    }
}

#[test]
#[ignore = "30 simulated seconds per link. No GPU and no wall clock timings"]
fn measure_local_correction() {
    for rate in [TickRate::HZ_60, TickRate::HZ_120] {
        for profile in [
            None,
            Some(NetworkProfile::Delay),
            Some(NetworkProfile::Unstable),
            Some(NetworkProfile::Outage),
        ] {
            let r = walk(rate, profile, 30);
            println!(
                "INPUTS hz={} profile={} sent={} applied={} presses={}/{} corrections={} pull95={} pull_max={} ahead50={} ahead_max={} stalled={} recovered={} missed={} dropped_late={} late={} bytes_in={}",
                rate.hz(),
                profile.map_or("clean", NetworkProfile::as_str),
                r.sent,
                r.applied,
                r.presses.1,
                r.presses.0,
                r.corrections,
                r.p95,
                r.max,
                r.ahead.0,
                r.ahead.1,
                r.stalled,
                r.stats.recovered,
                r.stats.missed,
                r.stats.dropped_late,
                r.stats.late,
                r.bytes
            );
        }
    }
}

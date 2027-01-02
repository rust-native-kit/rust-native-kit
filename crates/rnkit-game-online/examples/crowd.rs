//! How many players one server carries.
//!
//! Everything on this machine, where the clients take most of the processor:
//! cargo run --profile play --example crowd -- 64 10
//!
//! Or the server on one machine and the players on others. The server prints
//! its KEY and starts to count when all have arrived:
//! crowd serve 0.0.0.0:7777 128 30
//! crowd join 192.0.2.7:7777 KEY 64 30
use rnkit_game_core::{Game, Input, TickRate, TickTime};
use rnkit_game_net::{
    GameServer, Limits, Motion, Peer, PlayerId, PlayerStep, Protocol, ServerConfig,
};
use rnkit_game_online::*;
use std::{
    collections::BTreeMap,
    net::{Ipv4Addr, SocketAddr},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};

const PROTOCOL: Protocol = Protocol {
    schema: 1,
    rate: TickRate::HZ_60,
};
#[derive(Default)]
struct Rules(BTreeMap<PlayerId, [f32; 2]>);
impl Game for Rules {
    fn tick_rate(&self) -> TickRate {
        PROTOCOL.rate
    }
    fn tick(&mut self, _: Input) {}
}
impl Rules {
    fn apply(&mut self, steps: &[PlayerStep<Motion>], time: TickTime) {
        self.0
            .retain(|id, _| steps.iter().any(|s| s.peer.player() == *id));
        for step in steps {
            let at = self.0.entry(step.peer.player()).or_default();
            for input in step.inputs() {
                at[0] += input.direction[0] * time.delta();
                at[1] += input.direction[1] * time.delta();
            }
        }
    }
}
/// What a player sees: at most 32 others, about 500 bytes.
fn view(server: &GameServer<Rules>, peer: Peer) -> Vec<(u64, [f32; 2])> {
    let all = &server.game().0;
    let own = all.get_key_value(&peer.player());
    let others = all.iter().filter(|(id, _)| **id != peer.player()).take(32);
    own.into_iter()
        .chain(others)
        .map(|(id, at)| (id.0, *at))
        .collect()
}

type Failure = Box<dyn std::error::Error>;
type Server = OnlineServer<Rules>;

fn open(address: SocketAddr, players: usize) -> Result<(Server, Fingerprint), Failure> {
    let folder = std::env::temp_dir().join(format!("rnkit-crowd-{}", std::process::id()));
    let certificate = Certificate::load_or_create(&folder)?;
    std::fs::remove_dir_all(&folder)?;
    let print = certificate.fingerprint();
    let settings = ServerConfig {
        packet_bytes: PACKET_BYTES,
        limits: Limits::new(players, 32, 128)?,
        ..Default::default()
    };
    let game = GameServer::with_inputs(Rules::default(), settings, Rules::apply)?.catch_up();
    let config = OnlineConfig::new(address);
    let server = OnlineServer::bind(game, config, certificate, Gate::devices())?;
    Ok((server, print))
}

/// Serve until all have been there for `seconds`, and print what it took.
fn serve(server: &mut Server, players: usize, seconds: u64, patience: u64) -> Result<(), Failure> {
    let start = Instant::now();
    let (mut costs, mut last, mut full) = (Vec::new(), Instant::now(), None);
    let mut before = server.traffic();
    let mut late = 0;
    loop {
        let now = Instant::now();
        let frame = server.advance(now - last, view)?;
        last = now;
        let cost = now.elapsed();
        if full.is_none() && server.players().count() == players {
            full = Some(now);
            before = server.traffic();
        }
        if full.is_some() && frame.steps > 0 {
            costs.push(cost.as_secs_f64() * 1e3 / f64::from(frame.steps));
            late += usize::from(frame.steps > 1);
        }
        if full.is_some_and(|at| at.elapsed() >= Duration::from_secs(seconds)) {
            break;
        }
        if full.is_none() && start.elapsed() > Duration::from_secs(patience) {
            return Err(format!("only {} of {players} arrived", server.players().count()).into());
        }
        let wait = server.server().until_next_tick().unwrap_or_default();
        std::thread::sleep(wait.saturating_sub(now.elapsed()));
    }
    let traffic = server.traffic();
    costs.sort_by(f64::total_cmp);
    let at = |share: f64| costs[((costs.len() - 1) as f64 * share) as usize];
    let time = seconds as f64;
    println!(
        "CROWD {players} players, all in after {:.1} s. Game loop per tick p50 {:.3} p95 {:.3} p99 {:.3} max {:.3} ms, {late} late",
        full.map_or(0., |f| (f - start).as_secs_f64()),
        at(0.5),
        at(0.95),
        at(0.99),
        at(1.)
    );
    println!(
        "  {:.0} input packets/s, {:.0} views/s, {:.2} Mbit/s of views, {} rejected, {} dropped",
        (traffic.inputs - before.inputs) as f64 / time,
        (traffic.snapshots - before.snapshots) as f64 / time,
        (traffic.bytes_out - before.bytes_out) as f64 * 8e-6 / time,
        traffic.rejected,
        traffic.dropped,
    );
    Ok(())
}

/// What one player saw.
struct Seen {
    error: Option<String>,
    snapshots: u64,
    confirmed: f64,
    trips: Vec<f64>,
}
type Crowd = Vec<std::thread::JoinHandle<Seen>>;
fn join(address: &str, print: Fingerprint, players: usize, stop: &Arc<AtomicBool>) -> Crowd {
    let start = Instant::now();
    let player = move |i: usize, address: String, stop: Arc<AtomicBool>| {
        // Not everybody knocks in the same instant.
        std::thread::sleep(Duration::from_millis(i as u64 * 10));
        let file = std::env::temp_dir().join(format!("rnkit-crowd-{}-{i}", std::process::id()));
        let key = DeviceKey::load_or_create(&file).expect("a key");
        let _ = std::fs::remove_file(file);
        let mut client = OnlineClient::<Vec<(u64, [f32; 2])>>::with_device(
            &address,
            Trust::Pinned(print),
            PROTOCOL,
            &key,
        )
        .expect("an address");
        let (mut error, mut next) = (None, Instant::now());
        let mut trips = Vec::new();
        while !stop.load(Ordering::Relaxed) {
            let turn = (next - start).as_secs_f32() + i as f32;
            let input = Motion {
                direction: [turn.cos(), turn.sin()],
                ..Default::default()
            };
            if let Err(e) = client.update(input) {
                // The server has counted enough and closed.
                let text = e.to_string();
                error = (!text.ends_with("closed by peer: 4")).then_some(text);
                break;
            }
            trips.extend(client.round_trip().map(|t| t.as_secs_f64() * 1e3));
            next += Duration::from_secs_f64(1. / 60.);
            std::thread::sleep(next.saturating_duration_since(Instant::now()));
        }
        Seen {
            error,
            snapshots: client.snapshots(),
            confirmed: client.acknowledged() as f64 / client.sent_sequence().max(1) as f64,
            trips,
        }
    };
    (0..players)
        .map(|i| {
            let (address, stop) = (address.to_owned(), stop.clone());
            std::thread::spawn(move || player(i, address, stop))
        })
        .collect()
}
fn report(crowd: Crowd) {
    let (mut errors, mut views, mut least, mut trips) = (0, 0, 1.0_f64, Vec::new());
    for player in crowd {
        let seen = player.join().expect("a player");
        if let Some(e) = seen.error {
            errors += 1;
            eprintln!("{e}");
        }
        views += seen.snapshots;
        least = least.min(seen.confirmed);
        trips.extend(seen.trips);
    }
    trips.sort_by(f64::total_cmp);
    let at = |share: f64| {
        let i = (trips.len().saturating_sub(1) as f64 * share) as usize;
        trips.get(i).copied().unwrap_or_default()
    };
    println!(
        "  {errors} broken clients, {views} views arrived, least confirmed share {least:.4}, round trip p50 {:.1} p95 {:.1} p99 {:.1} ms",
        at(0.5),
        at(0.95),
        at(0.99)
    );
}

fn main() -> Result<(), Failure> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let words: Vec<_> = args.iter().map(String::as_str).collect();
    let stop = Arc::new(AtomicBool::new(false));
    match words[..] {
        ["serve", address, players, seconds] => {
            let players = players.parse()?;
            let (mut server, print) = open(address.parse()?, players)?;
            println!("KEY {print}");
            serve(&mut server, players, seconds.parse()?, 120)
        }
        ["join", address, key, players, seconds] => {
            let crowd = join(address, key.parse()?, players.parse()?, &stop);
            std::thread::sleep(Duration::from_secs(seconds.parse()?));
            stop.store(true, Ordering::Relaxed);
            report(crowd);
            Ok(())
        }
        _ => {
            let players = words.first().map_or(Ok(64), |a| a.parse())?;
            let seconds = words.get(1).map_or(Ok(10), |a| a.parse())?;
            let (mut server, print) = open((Ipv4Addr::LOCALHOST, 0).into(), players)?;
            let crowd = join(&server.address().to_string(), print, players, &stop);
            let served = serve(&mut server, players, seconds, 120);
            stop.store(true, Ordering::Relaxed);
            report(crowd);
            served
        }
    }
}

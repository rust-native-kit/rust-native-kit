//! Measures application-side input and snapshot handling, excluding sockets,
//! Lightyear transport scheduling, and network transit. One process per run.
use rnkit_game_net::{lightyear::Envelope, *};
use std::{hint::black_box, time::Instant};

fn main() {
    let mut args = std::env::args().skip(1);
    let clients: usize = args
        .next()
        .as_deref()
        .unwrap_or("64")
        .parse()
        .expect("client count");
    assert!((1..=4096).contains(&clients));
    let adapter = match args.next().as_deref() {
        Some("lightyear") => true,
        Some("codec") | None => false,
        _ => panic!("expected codec or lightyear"),
    };
    let codec = Codec::new(Protocol {
        schema: 101,
        rate: TickRate::HZ_120,
    });
    let mut server = ServerInputs::<Motion>::new(Limits::new(clients, 12, 128).unwrap());
    let peers: Vec<_> = (0..clients)
        .map(|id| server.connect(PlayerId(id as u64)).unwrap())
        .collect();
    let mut state = vec![[0f32; 3]; clients];
    let mut scratch = [0; 1200];
    let mut samples = Vec::with_capacity(5000);
    let mut total_bytes = 0;
    for seq in 1..=5300 {
        let begin = Instant::now();
        for &peer in &peers {
            let frame = InputFrame {
                stream: peer.stream(),
                sequence: seq,
                input: Motion {
                    direction: [0.8, 0.6],
                    action: seq % 29 == 0,
                    secondary: false,
                },
            };
            let value = if adapter {
                let msg = Envelope::encode(&codec, black_box(&frame)).unwrap();
                black_box(msg).decode(&codec).unwrap()
            } else {
                let packet = codec.encode(black_box(&frame), &mut scratch).unwrap();
                total_bytes += packet.len();
                codec.decode(black_box(packet)).unwrap()
            };
            server.submit(peer, value).unwrap();
        }
        for player in server.step() {
            let s = &mut state[player.peer.player().0 as usize];
            let input = player.input.unwrap();
            s[0] += input.direction[0] * 0.05;
            s[1] += input.direction[1] * 0.05;
            s[2] += f32::from(input.action);
        }
        for (&peer, &value) in peers.iter().zip(&state) {
            let snap = server.snapshot(peer, value).unwrap();
            if adapter {
                let msg = Envelope::encode(&codec, black_box(&snap)).unwrap();
                black_box(black_box(msg).decode(&codec).unwrap());
            } else {
                let packet = codec.encode(black_box(&snap), &mut scratch).unwrap();
                total_bytes += packet.len();
                black_box(
                    codec
                        .decode::<Snapshot<[f32; 3]>>(black_box(packet))
                        .unwrap(),
                );
            }
        }
        if seq > 300 {
            samples.push(begin.elapsed().as_nanos() as f64 / 1000.);
        }
    }
    let stats = server.stats();
    assert_eq!(stats.consumed, clients as u64 * 5300);
    assert_eq!(stats.rejected, 0);
    samples.sort_unstable_by(f64::total_cmp);
    let p = |n| samples[samples.len() * n / 100usize - 1];
    println!(
        "{}",
        serde_json::json!({
            "codec":if adapter{"lightyear-envelope"}else{"direct"},
            "clients":clients,"simulation_hz":120,"warmup":300,
            "measured_ticks":samples.len(),"peak_pending":stats.peak_pending,
            "bytes_per_player_per_tick":(!adapter).then_some(total_bytes as f64/(clients*5300)as f64),
            "p50_us":p(50),"p95_us":p(95),"p99_us":p(99),"max_us":samples.last()
        })
    );
}

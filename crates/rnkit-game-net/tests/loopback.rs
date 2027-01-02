//! An explicitly requested local integration test. No external endpoints,
//! background tasks or application-specific game content.
use rnkit_game_net::*;
use std::{
    net::{Ipv4Addr, UdpSocket},
    time::Duration,
};

fn socket() -> UdpSocket {
    let socket = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    socket
        .set_read_timeout(Some(Duration::from_secs(2)))
        .unwrap();
    socket
}
fn advance(x: &mut f32, input: &Motion, dt: f32) {
    *x += 120. * dt * input.direction[0];
}

#[test]
fn two_local_clients_follow_authority_across_loss_duplication_and_reconnection() {
    let server = socket();
    let mut players = ServerInputs::<Motion>::new(Limits::default());
    let rate = TickRate::HZ_120;
    let codec = Codec::new(Protocol { schema: 1234, rate });
    let clients = [socket(), socket()];
    let addresses = clients.each_ref().map(|s| s.local_addr().unwrap());
    for c in &clients {
        c.connect(server.local_addr().unwrap()).unwrap();
    }
    let mut peers = [0, 1].map(|id| players.connect(PlayerId(id)).unwrap());
    let mut x = [0.; 2];
    let mut predictions = peers.map(|peer| {
        Prediction::new(players.snapshot(peer, 0.).unwrap(), rate, 32, advance).unwrap()
    });
    let mut scratch = [0; 1201]; // one extra byte detects an oversize datagram
    let mut wire = [0; 1200];
    let mut delayed = None;
    for tick in 1..=240 {
        for i in 0..2 {
            let frame = predictions[i]
                .predict(Motion {
                    direction: [if i == 0 { 1. } else { -1. }, 0.],
                    ..Default::default()
                })
                .unwrap();
            if tick == 7 && i == 0 {
                delayed = Some(frame);
                continue;
            }
            clients[i]
                .send(codec.encode(&frame, &mut wire).unwrap())
                .unwrap();
            let (n, addr) = server.recv_from(&mut scratch).unwrap();
            // Map the source using the two known, pre-bound local connections.
            let index = addresses.iter().position(|a| *a == addr).unwrap();
            let input = codec.decode::<InputFrame<Motion>>(&scratch[..n]).unwrap();
            players.submit(peers[index], input).unwrap();
            if tick == 9 && i == 0 {
                for stale in [input, delayed.take().unwrap()] {
                    clients[0]
                        .send(codec.encode(&stale, &mut wire).unwrap())
                        .unwrap();
                    let (n, _) = server.recv_from(&mut scratch).unwrap();
                    assert_eq!(
                        players.submit(peers[0], codec.decode(&scratch[..n]).unwrap()),
                        Err(NetError::Stale)
                    );
                }
            }
        }
        for step in players.step() {
            if let Some(input) = step.input {
                advance(&mut x[step.peer.player().0 as usize], &input, rate.delta());
            }
        }
        // Lower snapshot rate than the simulation. Force a server correction.
        if tick == 88 {
            x[0] = 20.;
        }
        if tick % 4 == 0 {
            for i in 0..2 {
                let snap = players.snapshot(peers[i], x[i]).unwrap();
                server
                    .send_to(codec.encode(&snap, &mut wire).unwrap(), addresses[i])
                    .unwrap();
                let n = clients[i].recv(&mut scratch).unwrap();
                let snapshot = codec.decode(&scratch[..n]).unwrap();
                assert_eq!(predictions[i].reconcile(snapshot), Ok(0));
                assert_eq!(predictions[i].state(), &x[i]);
                assert_eq!(predictions[i].server_tick(), tick);
            }
        }
        if tick == 120 {
            let old = peers[1];
            let prior = players.snapshot(old, x[1]).unwrap();
            players.disconnect(old).unwrap();
            peers[1] = players.connect(old.player()).unwrap();
            predictions[1] =
                Prediction::new(players.snapshot(peers[1], x[1]).unwrap(), rate, 32, advance)
                    .unwrap();
            assert_eq!(predictions[1].reconcile(prior), Err(NetError::Disconnected));
        }
    }
    assert_eq!(x, [172., -240.]);
    let stats = players.stats();
    assert_eq!(
        (stats.consumed, stats.rejected, stats.peak_pending),
        (479, 2, 2)
    );
}

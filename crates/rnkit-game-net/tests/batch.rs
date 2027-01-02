use rnkit_game_net::*;

const CODEC: Codec = Codec::new(Protocol {
    schema: 7,
    rate: TickRate::HZ_120,
});

fn frame(stream: StreamId, sequence: u64, x: f32) -> InputFrame<Motion> {
    InputFrame {
        stream,
        sequence,
        input: Motion {
            direction: [x, 0.],
            ..Default::default()
        },
    }
}
fn batch(peer: Peer, sequences: std::ops::RangeInclusive<u64>) -> InputBatch<Motion> {
    let frames: Vec<_> = sequences.map(|s| frame(peer.stream(), s, 1.)).collect();
    InputBatch::new(frames.iter()).unwrap()
}
fn host(queue: usize) -> (ServerInputs<Motion>, Peer) {
    let mut host = ServerInputs::new(Limits::new(1, queue, 128).unwrap());
    let peer = host.connect(PlayerId(1)).unwrap();
    (host, peer)
}

#[test]
fn a_held_control_costs_little_more_than_one_input() {
    let mut buffer = [0; 1200];
    let stream = StreamId(1);
    let one = CODEC
        .encode(&frame(stream, 90, 1.), &mut buffer)
        .unwrap()
        .len();
    let held: Vec<_> = (1..=90).map(|s| frame(stream, s, 1.)).collect();
    let held = InputBatch::new(held.iter()).unwrap();
    assert_eq!((held.oldest(), held.newest(), held.len()), (59, 90, 32));
    assert!(CODEC.encode(&held, &mut buffer).unwrap().len() <= one + 2);

    // The worst case, a stick that never rests, still fits one packet.
    let moving: Vec<_> = (1..=90).map(|s| frame(stream, s, s as f32 / 90.)).collect();
    let mut moving = InputBatch::new(moving.iter()).unwrap();
    let bytes = CODEC.encode(&moving, &mut buffer).unwrap();
    assert!(bytes.len() < 420);
    assert_eq!(CODEC.decode::<InputBatch<Motion>>(bytes).unwrap(), moving);
    moving.truncate(3);
    assert!(moving.frames().map(|f| f.sequence).eq(88..=90));
    let mut held = held;
    held.truncate(0);
    assert_eq!((held.oldest(), held.newest()), (90, 90));
}

#[test]
fn a_batch_never_crosses_a_gap_or_a_stream() {
    let (a, b) = (StreamId(1), StreamId(2));
    let gap = [frame(a, 4, 1.), frame(a, 6, 1.), frame(a, 7, 1.)];
    assert_eq!(InputBatch::new(gap.iter()).unwrap().oldest(), 6);
    let streams = [frame(a, 5, 1.), frame(b, 6, 1.)];
    assert_eq!(InputBatch::new(streams.iter()).unwrap().len(), 1);
    assert!(InputBatch::<Motion>::new([].iter()).is_none());
}

#[test]
fn forged_lengths_and_sequences_are_refused_while_decoding() {
    // Same layout as the packet body, without its limits.
    let forged = |newest: u64, runs: &[(u8, Motion)]| {
        let mut body = [0; 1100];
        let body = postcard::to_slice(&(StreamId(1), newest, runs), &mut body).unwrap();
        let mut packet = [0; 1200];
        let header = batch_header(body.len());
        packet[..20].copy_from_slice(&header);
        packet[20..20 + body.len()].copy_from_slice(body);
        CODEC.decode::<InputBatch<Motion>>(&packet[..20 + body.len()])
    };
    let rest = Motion::default();
    assert_eq!(forged(32, &[(31, rest)]).unwrap().len(), 32);
    assert_eq!(forged(40, &[(32, rest)]), Err(NetError::Malformed));
    assert_eq!(
        forged(40, &[(20, rest), (20, rest)]),
        Err(NetError::Malformed)
    );
    assert_eq!(forged(40, &[(0, rest); 33]), Err(NetError::Malformed));
    assert_eq!(forged(3, &[(3, rest)]), Err(NetError::Malformed));
    assert_eq!(forged(3, &[]), Err(NetError::Malformed));
}
fn batch_header(length: usize) -> [u8; 20] {
    let mut buffer = [0; 1200];
    let (_, peer) = host(1);
    let packet = CODEC.encode(&batch(peer, 1..=1), &mut buffer).unwrap();
    let mut header: [u8; 20] = packet[..20].try_into().unwrap();
    header[18..].copy_from_slice(&(length as u16).to_le_bytes());
    header
}

#[test]
fn the_next_packet_restores_lost_and_overtaken_inputs_once() {
    let (mut host, peer) = host(32);
    assert_eq!(host.submit_batch(peer, &batch(peer, 1..=1)), Ok(1));
    // 2 and 3 are lost, 5 overtakes 4.
    assert_eq!(host.submit_batch(peer, &batch(peer, 1..=5)), Ok(4));
    assert_eq!(
        host.submit_batch(peer, &batch(peer, 1..=4)),
        Err(NetError::Stale)
    );
    // Nothing repeats 6 and 7 any more.
    assert_eq!(host.submit_batch(peer, &batch(peer, 8..=9)), Ok(2));
    let mut bad: Vec<_> = (9..=11).map(|s| frame(peer.stream(), s, 1.)).collect();
    bad[1].input.direction[0] = f32::NAN;
    let bad = InputBatch::new(bad.iter()).unwrap();
    assert_eq!(host.submit_batch(peer, &bad), Err(NetError::Input));
    assert_eq!(
        host.submit_batch(peer, &batch(peer, 120..=129)),
        Err(NetError::Sequence)
    );
    let applied: Vec<_> = (0..8)
        .map(|_| host.step()[0].clone())
        .filter(|s| s.input.is_some())
        .map(|s| s.acknowledged)
        .collect();
    assert_eq!(applied, [1, 2, 3, 4, 5, 8, 9]);
    let s = host.stats();
    assert_eq!((s.accepted, s.recovered, s.missed), (7, 4, 2));
    assert_eq!((s.rejected, s.pending, s.dropped_late), (3, 0, 0));
}

#[test]
fn a_full_queue_keeps_the_newest_inputs() {
    let (mut host, peer) = host(4);
    assert_eq!(host.submit_batch(peer, &batch(peer, 1..=10)), Ok(10));
    let s = host.stats();
    assert_eq!((s.pending, s.peak_pending, s.dropped_late), (4, 4, 6));
    let step = &host.step()[0];
    assert_eq!((step.acknowledged, step.late), (7, None));
    host.disconnect(peer).unwrap();
    let s = host.stats();
    assert_eq!(s.pending, 0);
    assert_eq!(s.accepted, s.consumed + s.dropped_late + s.cleared_on_leave);
}

#[test]
fn catching_up_never_outruns_the_clock_and_keeps_a_jitter_buffer() {
    let (mut host, peer) = host(32);
    host.catch_up();
    // A burst sent without having waited for it is not a way to move faster.
    host.submit_batch(peer, &batch(peer, 1..=32)).unwrap();
    for _ in 0..32 {
        assert_eq!(host.step()[0].inputs().count(), 1);
    }
    // Twenty ticks of silence, then everything at once while still moving.
    for _ in 0..20 {
        assert_eq!(host.step()[0].inputs().count(), 0);
    }
    let mut most = 0;
    for tick in 0..200 {
        host.submit_batch(peer, &batch(peer, 33..=53 + tick))
            .unwrap_or_else(|_| {
                // The 32 newest are enough once the first packet was taken.
                unreachable!()
            });
        let step = &host.step()[0];
        most = most.max(step.inputs().count());
        assert_eq!(step.late.is_some(), step.inputs().count() == 2);
        assert!(host.stats().consumed <= host.tick());
        if tick == 14 {
            // Down to the part that may be jitter within a few ticks.
            assert!(host.stats().pending <= 8, "{:?}", host.stats());
        }
    }
    assert_eq!(most, 2);
    // A remainder that never ran out was only delay.
    assert_eq!(host.stats().pending, 0);
    assert_eq!(host.stats().late, 20);
    assert_eq!(host.stats().consumed, 252);
}

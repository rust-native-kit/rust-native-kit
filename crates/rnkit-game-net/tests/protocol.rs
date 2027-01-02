use rnkit_game_net::*;
const CODEC: Codec = Codec::new(Protocol {
    schema: 42,
    rate: TickRate::HZ_120,
});
#[test]
fn typed_protocol_rejects_wrong_rates_versions_lengths_and_extra_fields() {
    let mut buf = [0; 1200];
    let msg = InputFrame {
        stream: StreamId(4),
        sequence: 11,
        input: Motion::default(),
    };
    let wire = CODEC.encode(&msg, &mut buf).unwrap();
    let decode = |packet: &[u8]| CODEC.decode::<InputFrame<Motion>>(packet);
    assert_eq!(decode(wire), Ok(msg));
    for n in 0..wire.len() {
        assert_eq!(decode(&wire[..n]), Err(NetError::Malformed));
    }
    assert_eq!(CODEC.decode::<Snapshot<f32>>(wire), Err(NetError::Kind));
    let wrong = Codec::new(Protocol {
        schema: 42,
        rate: TickRate::HZ_60,
    });
    assert_eq!(
        wrong.decode::<InputFrame<Motion>>(wire),
        Err(NetError::Rate)
    );
    for offset in [0, 4, 7] {
        let mut changed = wire.to_vec();
        changed[offset] ^= 1;
        assert_eq!(decode(&changed), Err(NetError::Schema));
    }
    let mut extended = wire.to_vec();
    extended.push(3);
    extended[18] += 1;
    assert_eq!(decode(&extended), Err(NetError::Malformed));
    assert_eq!(decode(&[0; 1201]), Err(NetError::Size));
    assert_eq!(CODEC.encode(&msg, &mut [0; 21]), Err(NetError::Size));
    assert_eq!(CODEC.encode(&msg, &mut [0; 1]), Err(NetError::Size));
    assert!(CODEC.with_budget(10).is_err());
    assert!(CODEC.with_budget(90_000).is_err());
}

#[test]
fn a_retired_request_cannot_be_executed_again() {
    let mut receipts = Receipts::new(2).unwrap();
    let mut count = 0;
    let request = |id| Request { id, body: 12 };
    for id in [1, 1, 2, 1, 3, 2] {
        let ack = receipts
            .apply(request(id), |body| {
                count += 1;
                if body == 12 && id != 2 {
                    Ok(id * 5)
                } else {
                    Err("denied")
                }
            })
            .unwrap();
        assert_eq!(ack.result, if id == 2 { Err("denied") } else { Ok(id * 5) });
    }
    assert_eq!(count, 3);
    for (id, error) in [
        (0, NetError::Sequence),
        (1, NetError::Stale),
        (9, NetError::Sequence),
    ] {
        assert_eq!(
            receipts.apply(request(id), |_| panic!("should not execute")),
            Err(error)
        );
    }
    assert_eq!(receipts.last_id(), 3);
}

#[test]
fn a_stalled_receiver_holds_one_snapshot_and_a_bounded_ordered_queue() {
    let stream = StreamId(4);
    let mut out = Outbox::new(stream, 2).unwrap();
    assert!(out.enqueue(1).is_ok());
    assert!(out.enqueue(2).is_ok());
    assert_eq!(out.enqueue(3), Err(3));
    let frame = |tick| Snapshot {
        tick,
        stream,
        state: 123,
        acknowledged: 0,
    };
    for i in 0..100_000 {
        out.publish(frame(i)).unwrap();
    }
    assert_eq!((out.pending(), out.replaced()), (3, 99_999));
    assert_eq!(out.front(), Some(&1));
    assert_eq!(out.take_snapshot(), Some(frame(99_999)));
    assert_eq!(out.publish(frame(99_998)), Err(NetError::Stale));
    assert_eq!(
        out.publish(Snapshot {
            stream: StreamId(1),
            ..frame(100_000)
        }),
        Err(NetError::Disconnected)
    );
    assert_eq!((out.pop(), out.pop(), out.pop()), (Some(1), Some(2), None));
}

#[cfg(feature = "lightyear")]
#[test]
fn lightyear_uses_separate_directional_channels_and_the_same_rate_check() {
    use bevy::prelude::App;
    use lightyear_connection::prelude::NetworkingMetadata;
    use lightyear_transport::{
        channel::registry::ChannelKind,
        prelude::{ChannelMode, ChannelRegistry},
    };
    use rnkit_game_net::lightyear::*;
    type InputBytes = Envelope<InputFrame<Motion>>;
    let mut app = App::new();
    app.init_resource::<NetworkingMetadata>()
        .add_plugins(Channels::<Motion, f32, u16, u32>::default());
    let channels = app.world().resource::<ChannelRegistry>();
    for kind in [
        ChannelKind::of::<InputChannel>(),
        ChannelKind::of::<SnapshotChannel>(),
    ] {
        let settings = channels.settings(kind).unwrap();
        assert!(matches!(settings.mode, ChannelMode::SequencedUnreliable));
        assert!(!settings.retry_unsent_messages);
    }
    assert!(matches!(
        channels
            .settings(ChannelKind::of::<OrderedChannel>())
            .unwrap()
            .mode,
        ChannelMode::OrderedReliable(_)
    ));
    let msg = InputFrame {
        stream: StreamId(1),
        sequence: 3,
        input: Motion::default(),
    };
    let wrapped = InputBytes::encode(&CODEC, &msg).unwrap();
    let mut buf = [0; 2048];
    let bytes = postcard::to_slice(&wrapped, &mut buf).unwrap();
    let rx: InputBytes = postcard::from_bytes(bytes).unwrap();
    assert_eq!(rx.decode(&CODEC), Ok(msg));
    let other = Codec::new(Protocol {
        schema: 42,
        rate: TickRate::HZ_60,
    });
    assert_eq!(rx.decode(&other), Err(NetError::Rate));
    assert!(postcard::from_bytes::<Envelope<Request<u16>>>(bytes).is_err());
    let mut sender = MessageSender::default();
    rx.send(&mut sender);
    let huge = vec![0; 1201];
    let bytes = postcard::to_slice(&huge, &mut buf).unwrap();
    assert!(postcard::from_bytes::<InputBytes>(bytes).is_err());
}

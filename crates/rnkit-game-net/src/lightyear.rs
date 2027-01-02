//! Optional Lightyear 0.31 channel adapter. Add [Channels] on the server
//! and client after their Lightyear plugins, using the same four body types.
//! A connection plugin and IO backend remain choices of the application.
use crate::{
    ClientInput, Codec, InputBatch, InputFrame, NetError, NetResult, Packet, PacketKind, Receipt,
    Request, Snapshot,
};
use bevy::prelude::*;
use lightyear_connection::prelude::NetworkDirection;
use lightyear_messages::prelude::AppMessageExt;
pub use lightyear_messages::prelude::{MessageReceiver, MessageSender};
use lightyear_transport::prelude::{AppChannelExt, ChannelMode, ChannelSettings};
use serde::{
    Deserialize, Deserializer, Serialize, Serializer,
    de::{self, DeserializeOwned, Visitor},
};
use std::{fmt, marker::PhantomData};

pub struct InputChannel;
pub struct SnapshotChannel;
pub struct OrderedChannel;

/// The transport deserializes only a size-limited envelope. Decoding the
/// application body requires the local protocol and tick frequency.
#[derive(Debug)]
pub struct Envelope<M> {
    bytes: Box<[u8]>,
    marker: PhantomData<fn() -> M>,
}
impl<M: Packet> Envelope<M> {
    pub fn encode(codec: &Codec, message: &M) -> NetResult<Self>
    where
        M: Serialize,
    {
        let mut storage = [0; Codec::DEFAULT_BUDGET];
        let bytes = codec.encode(message, &mut storage)?.into();
        Ok(Self {
            bytes,
            marker: PhantomData,
        })
    }
    pub fn decode(&self, codec: &Codec) -> NetResult<M>
    where
        M: DeserializeOwned,
    {
        codec.decode(&self.bytes)
    }
    pub fn send(self, sender: &mut MessageSender<Self>)
    where
        M: 'static,
    {
        match M::KIND {
            PacketKind::Input | PacketKind::Inputs => sender.send::<InputChannel>(self),
            PacketKind::Snapshot => sender.send::<SnapshotChannel>(self),
            PacketKind::Request | PacketKind::Receipt => sender.send::<OrderedChannel>(self),
        }
    }
}
impl<M> Serialize for Envelope<M> {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_bytes(&self.bytes)
    }
}
impl<'de, M: Packet> Deserialize<'de> for Envelope<M> {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct Bytes<M>(PhantomData<fn() -> M>);
        impl<M: Packet> Visitor<'_> for Bytes<M> {
            type Value = Envelope<M>;
            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a bounded RNKit packet")
            }
            fn visit_bytes<E: de::Error>(self, v: &[u8]) -> Result<Self::Value, E> {
                if !(Codec::HEADER..=Codec::DEFAULT_BUDGET).contains(&v.len()) {
                    return Err(E::custom(NetError::Size));
                }
                if v[5] != M::KIND as u8 {
                    return Err(E::custom(NetError::Kind));
                }
                Ok(Envelope {
                    bytes: v.into(),
                    marker: PhantomData,
                })
            }
        }
        d.deserialize_bytes(Bytes(PhantomData))
    }
}

/// I is movement input, S is snapshot state, C and R are the ordered
/// request and result types. Replaceable traffic never waits behind a lost
/// ordered message in the same channel.
pub struct Channels<I, S, C, R>(PhantomData<fn(I, S, C, R)>);
impl<I, S, C, R> Default for Channels<I, S, C, R> {
    fn default() -> Self {
        Self(PhantomData)
    }
}
impl<I: ClientInput, S: 'static, C: 'static, R: 'static> Plugin for Channels<I, S, C, R> {
    fn build(&self, app: &mut App) {
        use NetworkDirection::{Bidirectional, ClientToServer, ServerToClient};
        let latest = || ChannelSettings {
            mode: ChannelMode::SequencedUnreliable,
            retry_unsent_messages: false,
            ..default()
        };
        app.add_channel::<InputChannel>(latest())
            .add_direction(ClientToServer);
        app.add_channel::<SnapshotChannel>(latest())
            .add_direction(ServerToClient);
        app.add_channel::<OrderedChannel>(ChannelSettings {
            mode: ChannelMode::OrderedReliable(default()),
            ..default()
        })
        .add_direction(Bidirectional);
        app.register_message::<Envelope<InputFrame<I>>>()
            .add_direction(ClientToServer);
        app.register_message::<Envelope<InputBatch<I>>>()
            .add_direction(ClientToServer);
        app.register_message::<Envelope<Snapshot<S>>>()
            .add_direction(ServerToClient);
        app.register_message::<Envelope<Request<C>>>()
            .add_direction(ClientToServer);
        app.register_message::<Envelope<Receipt<R>>>()
            .add_direction(ServerToClient);
    }
}

use super::Socket;
use crate::{SocketError as Error, SocketMessage as Message};
type Result<T> = std::result::Result<T, Error>;
use futures_util::{SinkExt, StreamExt};
use tokio_tungstenite::{
    MaybeTlsStream, WebSocketStream,
    tungstenite::{Error as Cause, Message as Frame, protocol::WebSocketConfig},
};
pub(super) type Channel = WebSocketStream<MaybeTlsStream<tokio::net::TcpStream>>;
fn map(error: Cause) -> Error {
    match error {
        Cause::Http(reply) => Error::Rejected(reply.status().as_u16()),
        Cause::Capacity(_) => Error::TooLarge,
        Cause::ConnectionClosed | Cause::AlreadyClosed => Error::Closed(None),
        _ => Error::Transport,
    }
}
pub(super) async fn open(socket: &Socket) -> Result<Channel> {
    let config = WebSocketConfig::default()
        .max_message_size(Some(socket.max_bytes))
        .max_frame_size(Some(socket.max_bytes));
    tokio_tungstenite::connect_async_with_config(socket.endpoint.as_ref(), Some(config), true)
        .await
        .map(|(channel, _)| channel)
        .map_err(map)
}
pub(super) async fn receive(channel: &mut Channel) -> Result<Message> {
    loop {
        match channel
            .next()
            .await
            .ok_or(Error::Closed(None))?
            .map_err(map)?
        {
            Frame::Text(s) => return Ok(Message::Text(s.to_string())),
            Frame::Binary(b) => return Ok(Message::Binary(b.to_vec())),
            Frame::Close(info) => return Err(Error::Closed(info.map(|v| v.code.into()))),
            Frame::Ping(_) | Frame::Pong(_) | Frame::Frame(_) => continue,
        }
    }
}
pub(super) async fn send(channel: &mut Channel, message: Message) -> Result<()> {
    channel
        .send(match message {
            Message::Text(s) => Frame::Text(s.into()),
            Message::Binary(b) => Frame::Binary(b.into()),
        })
        .await
        .map_err(map)
}
pub(super) async fn close(channel: &mut Channel) -> Result<()> {
    channel.close(None).await.map_err(map)
}

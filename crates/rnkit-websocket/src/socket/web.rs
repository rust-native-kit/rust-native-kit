use super::Socket;
use crate::{SocketError as Error, SocketMessage as Message};
type Result<T> = std::result::Result<T, Error>;
use futures_util::{Sink, SinkExt, StreamExt};
use gloo_net::websocket::{Message as Frame, State, WebSocketError};
pub(super) type Channel = gloo_net::websocket::futures::WebSocket;
pub(super) async fn open(socket: &Socket) -> Result<Channel> {
    let mut ws = Channel::open(&socket.endpoint).map_err(|_| Error::InvalidUrl)?;
    std::future::poll_fn(|cx| std::pin::Pin::new(&mut ws).poll_ready(cx))
        .await
        .map_err(|_| Error::Transport)?;
    if matches!(ws.state(), State::Open) {
        Ok(ws)
    } else {
        Err(Error::Transport)
    }
}
pub(super) async fn receive(channel: &mut Channel) -> Result<Message> {
    match channel.next().await {
        Some(Ok(Frame::Text(s))) => Ok(Message::Text(s)),
        Some(Ok(Frame::Bytes(b))) => Ok(Message::Binary(b)),
        Some(Err(WebSocketError::ConnectionClose(e))) => Err(Error::Closed(Some(e.code))),
        Some(Err(_)) => Err(Error::Transport),
        None => Err(Error::Closed(None)),
    }
}
pub(super) async fn send(channel: &mut Channel, message: Message) -> Result<()> {
    channel
        .send(match message {
            Message::Text(s) => Frame::Text(s),
            Message::Binary(b) => Frame::Bytes(b),
        })
        .await
        .map_err(|_| Error::Transport)
}
pub(super) async fn close(channel: &mut Channel) -> Result<()> {
    SinkExt::close(channel).await.map_err(|_| Error::Transport)
}

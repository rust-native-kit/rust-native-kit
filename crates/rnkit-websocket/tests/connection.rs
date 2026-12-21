#![cfg(not(target_family = "wasm"))]

use futures_util::{SinkExt, StreamExt, pin_mut};
use rnkit_websocket::{Socket, SocketConnection, SocketError as Error, SocketMessage, SocketState};
use std::time::Duration;
use tokio::{
    net::{TcpListener, TcpStream},
    time::timeout,
};
use tokio_tungstenite::{WebSocketStream, accept_async, tungstenite::Message};

async fn bounded<F: Future>(future: F) -> F::Output {
    timeout(Duration::from_secs(4), future)
        .await
        .expect("local socket timed out")
}

async fn server() -> (TcpListener, Socket) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let client = Socket::from_url(format!("ws://{}/live", listener.local_addr().unwrap()));
    (listener, client)
}

async fn accept(listener: &TcpListener) -> WebSocketStream<TcpStream> {
    accept_async(listener.accept().await.unwrap().0)
        .await
        .unwrap()
}

async fn open(
    listener: &TcpListener,
    client: &Socket,
) -> (WebSocketStream<TcpStream>, SocketConnection) {
    let (stream, handle) = tokio::join!(accept(listener), client.connect());
    (stream, handle.unwrap())
}

async fn wait_for(handle: &SocketConnection, target: SocketState) {
    let states = handle.states();
    pin_mut!(states);
    while let Some(state) = states.next().await {
        if state == target {
            return;
        }
    }
    panic!("socket ended in {:?}, expected {target:?}", handle.state());
}

#[test]
fn validates_urls_and_reports_missing_runtime() {
    for endpoint in [
        "wss://user:token@localhost/",
        "https://localhost",
        "ws://localhost#id",
        "",
    ] {
        assert_eq!(Socket::new(endpoint).start().err(), Some(Error::InvalidUrl));
    }
    assert_eq!(
        Socket::new("wss://localhost").start().err(),
        Some(Error::NoRuntime)
    );
}

#[tokio::test]
async fn independent_subscriptions_json_errors_binary_and_close() {
    bounded(async {
        let (listener, client) = server().await;
        let (mut peer, handle) = open(&listener, &client.max_message_bytes(32)).await;
        peer.send(Message::text("15")).await.unwrap();
        let messages = handle.messages::<i32>();
        pin_mut!(messages);
        assert_eq!(messages.next().await, Some(Ok(15)));
        let other = handle.frames();
        pin_mut!(other);
        peer.send(Message::text("x")).await.unwrap();
        peer.send(Message::binary(b"23".to_vec())).await.unwrap();
        assert_eq!(messages.next().await, Some(Err(Error::Decode)));
        assert_eq!(messages.next().await, Some(Ok(23)));
        assert_eq!(
            other.next().await,
            Some(Ok(SocketMessage::Text("x".into())))
        );
        assert_eq!(
            other.next().await,
            Some(Ok(SocketMessage::Binary(b"23".to_vec())))
        );
        assert_eq!(handle.send_bytes(vec![0; 33]).await, Err(Error::TooLarge));
        handle.send(vec![1, 2]).await.unwrap();
        assert_eq!(peer.next().await.unwrap().unwrap(), Message::text("[1,2]"));
        handle.send_bytes([2, 3]).await.unwrap();
        assert_eq!(
            peer.next().await.unwrap().unwrap(),
            Message::binary(vec![2, 3])
        );
        handle.close();
        handle.set_active(true);
        assert_eq!(messages.next().await, None);
        assert_eq!(other.next().await, None);
        assert_eq!(handle.state(), SocketState::Closed);
        assert_eq!(handle.send(4).await, Err(Error::NotConnected));
    })
    .await
}

#[tokio::test]
async fn slow_reader_can_detect_missing_messages_and_resync() {
    bounded(async {
        let (listener, client) = server().await;
        let (mut peer, handle) = open(&listener, &client.capacity(1)).await;
        let fast = handle.messages::<u32>();
        let slow = handle.messages::<u32>();
        pin_mut!(fast, slow);
        for value in 1..=3 {
            peer.send(Message::text(value.to_string())).await.unwrap();
            assert_eq!(fast.next().await, Some(Ok(value)));
        }
        assert_eq!(slow.next().await, Some(Err(Error::Lagged(2))));
        assert_eq!(slow.next().await, Some(Ok(3)));
    })
    .await
}

#[tokio::test]
async fn resumes_after_pause_reconnects_on_loss_and_does_not_replay_writes() {
    bounded(async {
        let (listener, client) = server().await;
        let (mut peer, handle) = open(&listener, &client.reconnect(true).backoff(20, 40)).await;
        let incoming = handle.frames();
        pin_mut!(incoming);
        handle.send(1).await.unwrap();
        assert_eq!(peer.next().await.unwrap().unwrap(), Message::text("1"));
        drop(peer);
        assert!(matches!(
            incoming.next().await,
            Some(Err(Error::Transport | Error::Closed(_)))
        ));
        assert_eq!(handle.send(2).await, Err(Error::NotConnected));
        let mut peer = accept(&listener).await;
        wait_for(&handle, SocketState::Open).await;
        handle.send(3).await.unwrap();
        assert_eq!(peer.next().await.unwrap().unwrap(), Message::text("3"));
        handle.set_active(false);
        wait_for(&handle, SocketState::Paused).await;
        assert!(peer.next().await.unwrap().unwrap().is_close());
        assert_eq!(handle.send(4).await, Err(Error::NotConnected));
        handle.set_active(true);
        let mut peer = accept(&listener).await;
        wait_for(&handle, SocketState::Open).await;
        peer.send(Message::text("5")).await.unwrap();
        assert_eq!(
            incoming.next().await,
            Some(Ok(SocketMessage::Text("5".into())))
        );
        handle.close();
        wait_for(&handle, SocketState::Closed).await;
        assert_eq!(incoming.next().await, None);
    })
    .await
}

#[tokio::test]
async fn last_stream_owns_connection_and_cancels_on_drop() {
    bounded(async {
        let (listener, client) = server().await;
        let (mut peer, handle) = open(&listener, &client.reconnect(true)).await;
        {
            let messages = handle.messages::<u8>();
            pin_mut!(messages);
            drop(handle);
            peer.send(Message::text("7")).await.unwrap();
            assert_eq!(messages.next().await, Some(Ok(7)));
        }
        assert!(peer.next().await.unwrap().unwrap().is_close());
    })
    .await
}

#[tokio::test]
async fn oversized_incoming_frame_is_terminal() {
    bounded(async {
        let (listener, client) = server().await;
        let (mut peer, handle) =
            open(&listener, &client.reconnect(true).max_message_bytes(16)).await;
        let frames = handle.frames();
        pin_mut!(frames);
        peer.send(Message::binary(vec![0; 64])).await.unwrap();
        assert_eq!(frames.next().await, Some(Err(Error::TooLarge)));
        assert_eq!(frames.next().await, None);
        assert_eq!(handle.state(), SocketState::Closed);
    })
    .await
}

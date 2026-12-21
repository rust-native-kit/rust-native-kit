# rnkit-websocket

Bounded, shared WebSocket connections with opt-in reconnect for Rust
Native Kit. Enable `websocket` for the RNKit prelude.
[Guide and screen-owned subscriptions](https://rnkit.dev/guide/networking#websocket).

```rust
use rnkit_websocket::{Socket, SocketError};

async fn publish(title: String) -> Result<(), SocketError> {
    let socket = Socket::new("wss://example.org/live").connect().await?;
    socket.send(&title).await?;
    socket.close();
    Ok(())
}
```

Use `start()` to observe the initial connection and handle offline
retries. A clone shares one connection. Use `frames()` for raw messages
or `messages::<T>()` for JSON. Handle `Lagged` and resubscribe at the
application level after reconnecting. Writes are never replayed. Pause
with `set_active(false)`. Dropping the last handle and stream stops the
worker. Native clients run on Tokio. Web clients use browser WebSockets.

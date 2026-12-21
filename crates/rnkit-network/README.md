# rnkit-network

The debug event buffer shared by RNKit HTTP, WebSocket and gRPC clients.
[DevTools and inspection](https://rnkit.dev/guide/networking#devtools).
Use `rnkit inspect --target web network --json` in a running dev session.
Enable the optional `network` facade feature to read the buffer through
`rust_native`. Client crates record without extra app configuration.

```rust
use rnkit_network::network_events;

let page = network_events(0, 32);
for event in page.events {
    println!("{:?} {:?} {} ms", event.protocol, event.outcome, event.elapsed_ms);
}
let after = page.next.unwrap_or(page.cursor);
```

The process retains up to 256 events when debug assertions are enabled.
The recorder excludes URLs, headers, payloads and arbitrary error text.
Only provide non-sensitive, constant operation labels. Poll from the
previous cursor. A new process starts a separate sequence. Release
profiles with debug assertions disabled and screen VM builds retain no
events.

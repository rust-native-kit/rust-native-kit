# Networking

Enable the clients your app uses. Put requests in `src/api.rs`, share data in a
`#[model]` and read the result in a screen. HTTP, WebSocket and gRPC report
their activity to [DevTools](../devtools.md) in debug hosts.

| Need | Cargo feature | Package | First call |
| --- | --- | --- | --- |
| JSON, binary data, upload or download | `http` | [rnkit-http](https://crates.io/crates/rnkit-http) | `ApiClient::new` |
| Reuse a read across screens or load pages | `query` | [rnkit-query](https://crates.io/crates/rnkit-query) | `QueryCache::new` or `pager` |
| Text, binary or JSON frames on a bidirectional socket | `websocket` | [rnkit-websocket](https://crates.io/crates/rnkit-websocket) | `Socket::new` |
| An existing protobuf service | `grpc` | [rnkit-grpc](https://crates.io/crates/rnkit-grpc) | `GrpcClient::new` |
| Read bounded diagnostics in Rust | `network` | [rnkit-network](https://crates.io/crates/rnkit-network) | `rust_native::network_events` |

A one-off screen can use [resource](./state.md) without a cache. A core
library can depend directly on an individual crate. The imports there are
`rnkit_http::ApiClient` or `rnkit_grpc::GrpcClient`. In an RNKit app the
client names come from `rust_native::prelude::*`.

## Enable features

Keep the version and any existing features from `rnkit init`. For the first
two examples, edit the existing entry in the workspace root. Keep the app's
`rust-native-kit.workspace = true`.

```toml
[workspace.dependencies]
rust-native-kit = { version = "=0.4.0", features = ["http", "query"] }
```

Run `cargo check` once to update the lockfile. Use `rnkit check --target macos
--locked --json` or another enabled target. Adding a dependency, changing
features or changing a native function requires a new host build. For a
shipping app, include those changes in a new binary before targeting its
screens with an [OTA update](../ota.md). Replacing a screen can discard
transient queries. Keep durable data in the host.

### Host and screen

- Put clients, credentials, generated clients and native service handles in
  the host. Put `#[api]` on free functions. Return owned data and small
  serializable errors. The [API guide](./api-functions.md) covers serde and
  callbacks.
- Gate host-only imports, statics and helpers with `#[cfg(not(rnkit_vm_guest))]`.
  The macro handles the marked function body. Its argument and return types
  must exist on both sides. Browser builds also compile to WebAssembly.
- Call native async methods inside `task`, `resource`, `query`, an action or a
  service. The RNKit host enters a Tokio runtime there. A standalone Rust
  client needs a Tokio runtime with I/O and time enabled. Browser clients
  run on the browser event loop.
- Use HTTPS and WSS in production. For a simulator or standard Android
  emulator, `rust_native::dev::local_server(8080)` and
  `rust_native::dev::local_socket(8080)` find the development computer.
  Use a reachable endpoint on a physical device. Check
  [Android Internet access](./permissions.md), local transport policy, and
  the browser's [CORS rules](https://developer.mozilla.org/en-US/docs/Web/HTTP/Guides/CORS).

## HTTP

In `src/api.rs`, define one client per origin. The sample expects a JSON
string such as `"North"`. Replace the origin and route with your own service.

```rust
use rust_native::prelude::*;

#[cfg(not(rnkit_vm_guest))]
static BOOKS: ApiClient = ApiClient::new("https://api.example.org/v1/")
    .connect_timeout(5)
    .timeout(15)
    .retry(1)
    .max_response_bytes(512 * 1024);

#[api]
pub async fn title(id: u64) -> Result<String, ApiError> {
    BOOKS.get(format!("books/{id}/title"))
        .label("books.title")
        .json()
        .await
}

#[api]
pub async fn rename(id: u64, title: String) -> Result<(), ApiError> {
    BOOKS.put(format!("books/{id}/title"))
        .body(title)
        .send()
        .await
}
```

`ApiClient::from_url` accepts a runtime string. Relative paths, including
a single leading slash, stay under the base path. Use `.query("q", term)`
to encode a parameter. The client rejects absolute paths to other origins,
credentials in URLs, fragments and paths that resolve outside the prefix.
Keep server-provided identifiers separate from raw paths.

| Call | Behavior |
| --- | --- |
| `get`, `head`, `post`, `put`, `patch`, `delete` | Start an owned request builder borrowing the client |
| `header`, `bearer`, `auth` | Set an explicit header, a bearer token or a refreshable session |
| `body(value)` | Serialize one JSON body. A string becomes a quoted JSON string |
| `upload(bytes)` | Send the exact bytes. Set the content type required by the endpoint |
| `json::<T>().await` | Require success, deserialize JSON and report `ApiError::Decode` on invalid data |
| `bytes().await` | Return a `Vec<u8>` |
| `send().await` | Accept success, including an empty 204 reply, and discard the collected body |
| `response().await` | Read success status, headers and bytes on the host. Convert them to a DTO before returning |

Defaults are 30 seconds per attempt, 10 seconds for a native connection,
16 MiB per response and zero retries. `retry(n)` permits up to five extra
attempts on GET and HEAD for a transport error, a timeout or HTTP 502–504.
A timeout can leave a write committed on the server. Reconcile it with the
server before resubmitting. Native requests disable redirects. Browser
requests follow the platform's [Fetch behavior](https://developer.mozilla.org/en-US/docs/Web/API/Fetch_API).
The browser controls connection timing and access to response headers.

Map `ApiError::Status(code)` to a product decision. Handle timeouts, offline
state, decoding and `ResponseTooLarge` distinctly. The enum is non-exhaustive.
Display localized copy in the screen. A successful transport can still
produce a decode error.

### Session refresh

Create one `BearerSession::new(&token, refresh)` per signed-in account.
`refresh` is an async factory returning `Result<String, ApiError>`. Use
an independent client or a request without that session for the refresh.
Call `BOOKS.get("me").auth(&session).json::<Profile>().await` on the host.
A 401 on GET or HEAD permits one refresh and one replay. Concurrent reads
of the same token share a successful refresh. Writes are never replayed
automatically. Call `session.clear()` on sign-out and discard account data.
A late refresh cannot revive a cleared session. Keep tokens out of screen
state, URLs, diagnostic labels and logs.

### Transfers

For a trusted signed storage URL, create a separate
`ApiClient::signed_urls()`. This client accepts absolute HTTP(S) URLs and
rejects `bearer` and `auth`. Only supply the headers required by the signer.

```rust
use rust_native::prelude::*;

#[api]
pub async fn upload(
    signed_url: String,
    bytes: Vec<u8>,
    progress: Callback<TransferProgress>,
) -> Result<(), ApiError> {
    ApiClient::signed_urls().put(signed_url)
        .header("content-type", "image/png")
        .upload(bytes)
        .progress(move |event| { progress.call(event); })
        .send()
        .await
}
```

This small-file example moves bytes through the screen boundary. For a
private signed URL or a large transfer, pass a file ID instead and obtain
both URL and bytes in the host. The clients buffer the body in memory.
Progress carries direction, bytes, optional total and attempt number.
Allow an unknown total and reset a progress display on the next attempt.
Browser upload progress reports buffer submission. Wait for the response
to confirm success.

## Queries

The following model uses the two HTTP functions above. Add `mod api;` and
import the model where needed. Keep the screen's reactive key small.

```rust
use rust_native::prelude::*;
use crate::api;

#[model]
pub struct Library {
    #[model(handle)]
    titles: QueryCache<u64, String, ApiError>,
}

impl Library {
    pub fn title(self, id: State<u64>) -> Query<u64, String, ApiError> {
        let env = environment();
        self.titles.query(move || id.get(), api::title)
            .refresh_on_focus(move || env.active())
    }

    pub async fn rename(self, id: u64, title: String) -> Result<(), ApiError> {
        self.titles.optimistic(id, title.clone(), api::rename(id, title)).await
    }
}
```

A screen reads `let title = model::<Library>().title(selected_id);` and
binds to `title.with(...)` or `title.get()`. Handle `AsyncState::Idle`,
`Pending`, `Ready(value)` and `Failed(error)`. Place `switch_view` around
the part that changes. Keeping the scrolling container and input controls
mounted preserves position and focus when a connection status changes.

- The default model handle caches 64 entries for 30 seconds. For a custom
  cache use `QueryCache::new(ttl)` or `QueryCache::bounded(ttl, capacity)`
  in a shared owner. Page-sized snapshots can use `Rc` within the UI.
- Include **every** dimension of a read in the key. A private book might
  need account, space, book, filters, date and language. Use one loader
  for each key space. A single numeric ID is sufficient only for the
  public sample.
- Equal keys share a pending fetch. Each screen owns its result state.
  Dropping the last waiter drops pending work. Failures are never cached.
  `fetch(key, loader)` is the one-shot form. `peek(&key)` reads a fresh
  value without subscribing.
- Expiry affects subsequent reads. `refresh_on_focus` checks for stale
  data on an inactive-to-active transition. It schedules no periodic timer.
  `query.reload()` and `cache.invalidate(&key)` refetch mounted readers.
  `set(key, value)` publishes a confirmed value. When signing out, clear
  the cache and change the active account or unmount its screens together.
- `optimistic` shows the replacement immediately. Failure or cancellation
  restores the last confirmed value if no newer operation superseded it.
  Serialize dependent writes in a `task_queue`. A dropped request cannot
  undo a mutation the server already accepted.

### Cursor pagination

Return `Result<QueryPage<Item, Cursor>, E>` from a loader taking
`Option<Cursor>`. Create `let pages = pager(api::load_page);` and call
`pages.load_more()` on first appearance and at the list's end. Read
`pages.rows()`, `pages.status()` and `pages.has_more()`. A pending call
blocks duplicates. A failed page keeps previous items and the cursor for
retry. Return `next: None` at the end. A repeated cursor stops further
loads. Call `pages.reset()` on a filter or account change, then load the
first page again.

## WebSocket

Enable `websocket`. The following native subscription accepts one JSON
string per frame. The screen supplies a callback owned by the subscription's
screen or component.

```rust
use rust_native::prelude::*;

#[api]
pub async fn watch_titles(
    events: Callback<Result<String, SocketError>>,
) -> Result<(), SocketError> {
    let socket = Socket::new("wss://example.org/live")
        .reconnect(true)
        .backoff(500, 30_000)
        .start()?;
    events.forward(socket.messages::<String>())
        .map_err(|_| SocketError::NoRuntime)
}
```

Start once in the owner, for example
`task(api::watch_titles(callback(move |event| latest.set(Some(event)))));`.
`Callback::forward` is a native helper. It drops the stream when that owner
leaves or the guest is replaced. For browser code, read the stream in a
screen-owned async task with `futures_util::StreamExt` and pin the stream
before calling `next().await`. Use `socket.frames()` for plain text or
binary data. A stream keeps its socket alive.

- `connect().await` waits for the first handshake and returns the initial
  error. `start()` returns a handle immediately. Cloning the handle shares
  the connection. Starting twice opens two connections.
- `states()` yields the current state and subsequent changes. Fast updates
  may coalesce. `state()` reads one snapshot. Use `set_active(false)` to
  pause and `set_active(true)` to resume. `close()` is terminal.
- Reconnection is opt-in. A transient failure is reported to subscribers
  before retry. Reestablish any application subscription and resynchronize
  on reconnect. A normal close with code 1000 is terminal.
- `send(&message)` encodes JSON. `send_text` and `send_bytes` send frames.
  Successful writes indicate acceptance by the transport. The server
  defines delivery receipts. Disconnected writes fail and are never
  replayed after reconnection.
- Defaults are a 10-second handshake or write timeout, a 1 MiB message
  limit, and a queue capacity of 32. Configure `timeout`,
  `max_message_bytes` or `capacity` before starting. Handle `QueueFull`,
  `Lagged(n)`, `Decode` and `TooLarge`. Resync a lagging consumer.

## gRPC

Enable `grpc` and keep the generated tonic 0.14 code in your protocol crate.
RNKit supplies the transport. Service definitions, authentication, metadata,
compression and stream resumption remain with the application. For example,
with the generated health service from `tonic-health = "0.14"` in the host
dependencies, a unary request looks like this.

```rust
use rust_native::prelude::*;

#[api]
pub async fn health(origin: String) -> Result<i32, GrpcError> {
    use tonic_health::pb::{HealthCheckRequest, health_client::HealthClient};
    let channel = GrpcClient::new(origin)?;
    let mut health = channel.client(HealthClient::new);
    let request = GrpcClient::unary(
        HealthCheckRequest::default(),
        std::time::Duration::from_secs(5),
    );
    Ok(health.check(request).await?.into_inner().status)
}
```

Use a configured origin in real apps. Reuse one `GrpcClient` for repeated
calls. Its clones share the native channel. Initialize it in a service
when several windows use the same server. `GrpcEndpoint::new(origin)` adds
`connect_timeout(seconds)`, `keep_alive(interval_seconds, timeout_seconds)`
and `keep_alive_while_idle(bool)` before `connect_lazy()`. Connection setup
is lazy. An origin must be HTTP(S) without a path, query or credentials.

On native hosts, generated clients use HTTP/2. The unary helper attaches a
gRPC deadline. Choose a separate cancellation policy for a long stream.
Map generated messages to serializable app values before sending them to a
screen. Stop the reader when the owner leaves. A status crossing the API
boundary becomes `GrpcError::Status(code)`.

On the web, point the client at a
[gRPC-Web endpoint or proxy](https://github.com/grpc/grpc-web).
Allow the required request and response headers in CORS. Use unary calls
or server streaming supported by that endpoint. Native HTTP/2 keepalive
and raw `channel()` access are native-only facilities. Test the server's
actual streaming mode and proxy buffering.

## DevTools

The clients record automatically in a debug host. Start `rnkit dev` and
open **Network** in [DevTools](../devtools.md). The extra `network` feature
is needed only for reading or clearing records directly through the facade.

```sh
rnkit inspect --target macos network --json
rnkit api ApiRequest::json --common
rnkit api QueryCache::query --common --json
rnkit api Socket::connect --common
rnkit api GrpcClient::client --common
```

The recorder retains at most 256 recent events per process. It records
operation, protocol, elapsed time, observed byte counts, outcome and status
where available. A static `label` can distinguish HTTP operations. Use
short operation names without account information. gRPC reports the method
name. URLs, headers, request and response bodies, close reasons and free-form
errors are excluded. Other logging in your application is separate.

For custom tooling call `rust_native::network_events(after, limit)`, starting
at zero. Page with `next` and then poll from `cursor`. `dropped` counts
overwritten entries. `clear_network_events()` clears the process buffer.
Release profiles with debug assertions disabled retain no records. The
screen VM never records host traffic itself. The MCP tool `rnkit_network`
returns the latest 32 events.

## Before shipping

Test a failed request, expiry, cancellation on navigation, simultaneous
reads, reconnect and sign-out during refresh. Verify that reconnecting
does not replace unrelated views. Test both the native and web endpoints
you ship. Confirm the release profile has debug assertions disabled.
Keep the CLI, installed app and lockfile on the same
[release line](../start/upgrade.md).

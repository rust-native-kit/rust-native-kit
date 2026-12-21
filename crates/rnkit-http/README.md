# rnkit-http

Reusable JSON and binary HTTP clients for Rust Native Kit and standalone
Rust hosts. [Guide and feature setup](https://rnkit.dev/guide/networking#http).

In an app, enable `http` on `rust-native-kit` and use the prelude. Put
the static in a host-only module and mark the async function with `#[api]`.
A separate Rust library can use this crate directly.

```rust
use rnkit_http::{ApiClient, ApiError};

static API: ApiClient = ApiClient::new("https://api.example.org/v1/")
    .timeout(15)
    .retry(1);

async fn titles() -> Result<Vec<String>, ApiError> {
    API.get("titles").label("titles.list").json().await
}
```

A native runtime needs Tokio I/O and time. Web clients use Fetch and
the browser's redirect and CORS policies. GET and HEAD allow bounded
retries and a shared `BearerSession` refresh. Writes are never automatically
replayed. Use `signed_urls()` for trusted storage URLs. Keep credentials in
the host. Bound response sizes because transfers use in-memory buffers.

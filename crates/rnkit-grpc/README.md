# rnkit-grpc

Connect generated tonic 0.14 clients to native HTTP/2 and browser gRPC-Web.
Enable `grpc` on `rust-native-kit` for the RNKit prelude.
[Guide and generated client example](https://rnkit.dev/guide/networking#grpc).

```rust
use rnkit_grpc::{GrpcClient, GrpcEndpoint, GrpcError};

fn open(origin: String) -> Result<GrpcClient, GrpcError> {
    GrpcEndpoint::new(origin).connect_timeout(5).connect_lazy()
}
```

Pass an origin such as `https://api.example.org`. Build once and share
the channel with `channel.client(BooksClient::new)` for a generated
`BooksClient`. Use `GrpcClient::unary(message, deadline)` on unary calls.
Choose a separate stream lifetime. The app owns protobuf code generation,
authorization metadata, retry and resumption. Native clients need Tokio.
Web clients need a gRPC-Web server or proxy.

# rnkit-dispatch

Part of [Rust Native Kit](https://github.com/rust-native-kit/rust-native-kit), which builds native apps for iOS, Android, macOS, Windows and the web in Rust.

A worker thread uses it to tell the UI thread that a result is ready. Many calls close together cause one wakeup.

> **You probably want [`rust-native-kit`](https://crates.io/crates/rust-native-kit) instead.** This crate is an internal part of it. Its API can change in any release.

To start an app:

```sh
cargo install rnkit
rnkit init my-app
```

The [documentation](https://rust-native-kit.github.io/rust-native-kit/) shows what comes next.

## License

Licensed under either of [Apache License 2.0](https://github.com/rust-native-kit/rust-native-kit/blob/main/LICENSE-APACHE) or [MIT](https://github.com/rust-native-kit/rust-native-kit/blob/main/LICENSE-MIT), at your option.

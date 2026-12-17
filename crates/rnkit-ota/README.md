# rnkit-ota

Optional signed updates for apps made with [Rust Native Kit](https://github.com/rust-native-kit/rust-native-kit). An app downloads an update in the background, checks its signature and uses it from the next launch. If an update fails to start, the app goes back to an earlier working version.

You do not add this crate yourself. Name your server and key in the app's `Cargo.toml`, and `rnkit build` includes it in release builds:

```toml
[package.metadata.rnkit.ota]
app_id = "dev.example.notes"
root = "<root public key in hex>"
host_api = 1
code_version = 100

[package.metadata.rnkit.ota.feeds]
ios = "https://updates.example.org/notes/ios"
```

The `rnkit ota` commands create the keys and sign each update. Read the [update guide](https://rust-native-kit.github.io/rust-native-kit/ota) before you turn it on.

## License

Licensed under either of [Apache License 2.0](https://github.com/rust-native-kit/rust-native-kit/blob/main/LICENSE-APACHE) or [MIT](https://github.com/rust-native-kit/rust-native-kit/blob/main/LICENSE-MIT), at your option.

# rnkit-windows-sdk

WinUI 3, WebView2 and the rest of the Windows App SDK 1.8, callable from Rust. The code comes from Microsoft's `windows-bindgen`, so the calls look like those of the [`windows`](https://crates.io/crates/windows) crate, and its types are shared.

Part of [Rust Native Kit](https://github.com/rust-native-kit/rust-native-kit). In an app made with the kit, the same types are at `rust_native::windows::sdk`.

```toml
[target.'cfg(windows)'.dependencies]
rnkit-windows-sdk = { version = "0.1", features = ["UI_Xaml_Controls"] }
```

Each namespace is a Cargo feature: `UI_Xaml_Controls` for `Microsoft.UI.Xaml.Controls`. See the [Windows guide](https://rust-native-kit.github.io/rust-native-kit/native/windows).

## License

Licensed under either of [Apache License 2.0](https://github.com/rust-native-kit/rust-native-kit/blob/main/LICENSE-APACHE) or [MIT](https://github.com/rust-native-kit/rust-native-kit/blob/main/LICENSE-MIT), at your option.

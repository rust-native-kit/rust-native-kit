# rnkit-swift-sdk

Members of the Apple SDKs that exist only in Swift, callable from Rust. Part of [Rust Native Kit](https://github.com/rust-native-kit/rust-native-kit).

Select frameworks with Cargo features. The build compiles a small Swift bridge for those frameworks and needs Xcode on a Mac.

```toml
[target.'cfg(any(target_os = "ios", target_os = "macos"))'.dependencies]
rnkit-swift-sdk = { version = "0.1", features = ["PencilKit"] }
```

```rust
fn copy_drawing(bytes: &[u8]) -> Result<Vec<u8>, rnkit_swift_sdk::Error> {
    use rnkit_swift_sdk::PencilKit::PKDrawing;
    // SAFETY: The app calls this on its main thread.
    unsafe {
        let drawing = PKDrawing::new_data(bytes)?;
        drawing.data_representation()
    }
}
```

See the [Swift guide](https://rust-native-kit.github.io/rust-native-kit/swift).

## License

Licensed under either of [Apache License 2.0](https://github.com/rust-native-kit/rust-native-kit/blob/main/LICENSE-APACHE) or [MIT](https://github.com/rust-native-kit/rust-native-kit/blob/main/LICENSE-MIT), at your option.

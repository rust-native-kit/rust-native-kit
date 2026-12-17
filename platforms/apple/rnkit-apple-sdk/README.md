# rnkit-apple-sdk

The classes, methods and constants of the macOS and iOS SDKs that the [`objc2`](https://crates.io/crates/objc2) framework crates do not have. It works next to those crates and uses their types.

Part of [Rust Native Kit](https://github.com/rust-native-kit/rust-native-kit). In an app made with the kit, the same types are at `rust_native::ios::sdk` and `rust_native::macos::sdk`.

```rust
use objc2::AnyThread;
use objc2_foundation::NSString;
use rust_native::ios::sdk::Matter::MTRSetupPayload;

// A class of a framework that no objc2 crate binds.
let payload = unsafe {
    MTRSetupPayload::initWithPayload(MTRSetupPayload::alloc(), &NSString::from_str(code))
};
```

Each framework is a Cargo feature. See the [Apple guide](https://rust-native-kit.github.io/rust-native-kit/native/apple).

## License

Licensed under either of [Apache License 2.0](https://github.com/rust-native-kit/rust-native-kit/blob/main/LICENSE-APACHE) or [MIT](https://github.com/rust-native-kit/rust-native-kit/blob/main/LICENSE-MIT), at your option.

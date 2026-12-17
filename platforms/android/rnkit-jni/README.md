# rnkit-jni

The JNI layer under [`rnkit-android-sdk`](https://crates.io/crates/rnkit-android-sdk), from [Rust Native Kit](https://github.com/rust-native-kit/rust-native-kit).

A Java object is a plain Rust reference here: `&TextView` is the JNI handle itself, with no wrapper and no reference count. It stays valid until the native call that produced it returns. Use `Global` to keep an object longer or to move it to another thread.

The generated bindings need this crate. To call Android from Rust, start with [`rnkit-android-sdk`](https://crates.io/crates/rnkit-android-sdk). To build an app, start with [`rust-native-kit`](https://crates.io/crates/rust-native-kit).

## License

Licensed under either of [Apache License 2.0](https://github.com/rust-native-kit/rust-native-kit/blob/main/LICENSE-APACHE) or [MIT](https://github.com/rust-native-kit/rust-native-kit/blob/main/LICENSE-MIT), at your option.

# rnkit-android-libraries

AndroidX Core 1.18.0 and Material 1.13.0, callable from Rust. Part of [Rust Native Kit](https://github.com/rust-native-kit/rust-native-kit).

Turn on the Cargo feature of each package you use, such as `androidx-core-graphics` or `com-google-android-material-color`. The features `androidx-core` and `material` turn on a whole library.

```toml
[target.'cfg(target_os = "android")'.dependencies]
rnkit-android-libraries = { version = "0.1", features = ["com-google-android-material-color"] }
```

`rnkit` adds the matching Android library to the app. See the [Android guide](https://rust-native-kit.github.io/rust-native-kit/native/android#androidx-and-material).

## License

Licensed under either of [Apache License 2.0](https://github.com/rust-native-kit/rust-native-kit/blob/main/LICENSE-APACHE) or [MIT](https://github.com/rust-native-kit/rust-native-kit/blob/main/LICENSE-MIT), at your option.

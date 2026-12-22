# rnkit-crash

Crash reports of released Rust Native Kit apps. Enable the `crash` feature of
`rust-native-kit` and use `rust_native::crash`.
[Guide](https://rnkit.dev/guide/crashes).

A panic is written to a file of the app. A crash outside Rust comes from the
system: MetricKit on iOS and macOS and `ApplicationExitInfo` on Android. The
app reads the reports at its next start and sends them where it wants.
Nothing leaves the device by itself.

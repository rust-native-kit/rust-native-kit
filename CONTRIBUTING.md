# Contributing

Rust Native Kit is at an early stage and its API still changes. Open an issue before you start on a larger change.

## Verify

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo test --workspace --release --locked
```

Run `python3 scripts/docs.py` after a change to the documentation or the public API. It compiles the Rust code of every page. When a block needs a name from the text around it, add that to `CONTEXT` in the script.

GitHub runs the [push checks](.github/workflows/checks.yml) on Linux and Windows for every push. The [Mac checks](.github/workflows/mac.yml) run for a pull request, each week and for a `release/...` branch, because a Mac runner is often not available. Run the tests on a Mac before you merge a change to `platforms/apple`.

The test commands include compile-fail documentation examples. The [workflow](.github/workflows/ci.yml) defines cross-target compilation, native host builds and a browser test. The other interactive checks run separately. A successful `cargo check` covers type checking only. Frame timing and comparisons with other frameworks are pending.

## Workspace

| Area | Crates |
| --- | --- |
| Project setup, build, launch and watching | `tools/rnkit`, `tools/rnkit-build`, `tools/rnkit-dev` |
| Live editing in debug hosts | `tools/rnkit-live-syntax`, `rnkit-live-protocol`, `rnkit-live` |
| App interface and attributes | `rust-native-kit`, `rnkit-macros` |
| Declarations, controls, layout and paint | `rnkit-view`, `rnkit-components`, `rnkit-layout`, `rnkit-style` |
| IDs, instance lifetime and screen results | `rnkit-core`, `rnkit-lifecycle`, `rnkit-navigation` |
| UI event delivery, async work and computation | `rnkit-dispatch`, `rnkit-task` |
| State, dependency tracking and batching | `rnkit-reactive`, `rnkit-scheduler` |
| Property animation, interactive offsets and timelines | `rnkit-animation` |
| Mounting, event dispatch and host mutations | `rnkit-runtime`, `rnkit-renderer` |
| Thread-local storage for JNI and COM callbacks | `crates/rnkit-thread-bound` |
| Keyed lists, row measurements and native bridge | `rnkit-list`, `rnkit-list-bridge` |
| Single-line fields and composition state | `rnkit-input` |
| UI-thread input and close notifications | `rnkit-platform` |
| Shared Apple callbacks, AppKit and UIKit | `platforms/apple/rnkit-apple`, `rnkit-macos`, `rnkit-ios` |
| Android Views, Windows WinUI, browser DOM | `platforms/android/rnkit-android`, `platforms/windows/rnkit-windows`, `platforms/web/rnkit-web` |
| Android platform bindings, their JNI runtime and generator | `platforms/android/rnkit-android-sdk`, `platforms/android/rnkit-jni`, `tools/rnkit-codegen` |
| Windows App SDK bindings, from the same generator | `platforms/windows/rnkit-windows-sdk` |
| Bindings for what the macOS and iOS SDKs declare and the objc2 crates leave out, from the same generator | `platforms/apple/rnkit-apple-sdk` |
| Tables of the macOS and iOS SDKs against those crates | `platforms/apple/api-macos.tsv`, `api-ios.tsv` |
| Bindings for what the web standards declare and `web-sys` and `js-sys` leave out, from the same generator | `platforms/web/rnkit-web-sdk` |
| Tables of the web standards and the language against those three crates | `platforms/web/api.tsv`, `api.overloads.tsv`, `api-js.tsv` |
| Example entry points and host projects | `examples/counter/hosts` |
| Recording host, headless example and UI scenarios | `rnkit-test`, `rnkit-ui-test` |

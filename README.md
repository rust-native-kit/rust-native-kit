<p align="center">
  <img src="https://rnkit.dev/icon.svg" width="112" alt="">
</p>

<h1 align="center">Rust Native Kit</h1>

<p align="center">
  <b>Native apps, written in Rust.</b><br>
  One codebase for iOS, Android, macOS, Windows and the web.
</p>

<p align="center">
  <img src="https://img.shields.io/badge/status-early%20development-FF6A1F" alt="Early development">
  <img src="https://img.shields.io/badge/platforms-iOS%20%7C%20Android%20%7C%20macOS%20%7C%20Windows%20%7C%20Web-0B0D14" alt="iOS, Android, macOS, Windows and web">
  <img src="https://img.shields.io/badge/Rust-2024%20edition-E5300C" alt="Rust 2024 edition">
</p>

<p align="center">
  <a href="https://rnkit.dev/start/quick-start">Get started</a> ·
  <a href="https://rnkit.dev/">Documentation</a> ·
  <a href="https://rnkit.dev/start/first-app">Tutorial</a> ·
  <a href="https://github.com/rust-native-kit/rust-native-kit/blob/main/CONTRIBUTING.md">Contributing</a>
</p>

<p align="center">
  <img src="https://rnkit.dev/hero.webp" alt="The same travel app on iPhone, macOS, in a browser and on Android">
</p>

Rust Native Kit lets you write an app once in Rust and gives each platform its own controls. A button is a `UIButton` on iPhone, an Android `Button`, a WinUI `Button` on Windows and a `<button>` in the browser.

```rust
use rust_native::prelude::*;

#[screen]
pub fn counter() -> impl View {
    let count = state(|| 0);
    col! {
        text(move || count.get().to_string()).font_size(48),
        row! {
            button("−").on_press(move || count.dec()),
            button("+").on_press(move || count.inc()),
        }
        .gap(12),
    }
    .gap(16)
    .padding(24)
}
```

## Features

- **Native controls.** Scrolling, text input, back gestures and accessibility come from the platform.
- **Hot reload.** Save a file and the open app follows, on a simulator or a real phone. It stays on the same screen.
- **Over-the-air updates.** Send a signed fix to a released app from your own server.
- **Small updates.** A change in state updates only the properties that read it.
- **The whole SDK within reach.** Place any platform view in a screen and call its API from Rust.
- **Made for AI assistants too.** A new app brings a guide for them, and tools to see the running app, press its buttons and read what changed.
- **One test for every platform.** Write a UI scenario in Rust and run it against the real app.

## Quick start

```sh
cargo install rnkit --locked
rnkit doctor       # shows which platform tools are missing

rnkit init my-app
cd my-app
rnkit dev web      # or ios, android, macos, windows
```

The [quick start](https://rnkit.dev/start/quick-start) lists the tools each platform needs.

## Hot reload

Keep `rnkit dev` running and watch its output when you save. `Patched` applies a supported property edit. `Hot reloaded` replaces screen code in the running app and can restore compatible state and scroll positions. A native API or dependency change can require a rebuild and a new process. [How hot reload works](https://rnkit.dev/start/hot-reload)

## Networking

Enable `http`, `query`, `websocket` or `grpc` on `rust-native-kit` as
needed. Keep transport code in `#[api]` and share query state with
`#[model]`. Debug clients report timing, sizes and outcomes to the
Network panel. [Client examples and feature guide](https://rnkit.dev/guide/networking)

## DevTools

Press `d` in the terminal of `rnkit dev`. Pick a view on the live screen to see its size, colors, state and line of code, replay what a press changed, and spread the layers apart. Write a note on a view and hand it to your AI assistant. [Open DevTools](https://rnkit.dev/devtools)

## Over-the-air updates

A released iOS, Android, macOS or Windows app can download a new version of its Rust screens and use it from the next launch. You host the files and hold the keys, and the app accepts only updates signed with them. If an update fails to start, the app goes back to an earlier working version. This is off until you turn it on. [Set up updates](https://rnkit.dev/ota)

RNKit 0.2 uses screen format 7. Keep the original lockfile for older installations and ship a new native build before sending format 7 updates.

## Documentation

- [Embed 2D and 3D games with rnkit-game](crates/rnkit-game/README.md) · [Studio project guide (한국어)](docs/game/studio.ko.md) · [Sunward example](examples/sunward/README.md)
- [Upgrade from 0.1 to 0.2](https://rnkit.dev/start/upgrade)
- [Test screen transitions and keyboard behavior](https://rnkit.dev/transition-testing)
- [Build your first app](https://rnkit.dev/start/first-app)
- [State, layout, lists and navigation](https://rnkit.dev/guide/state)
- [Platform APIs](https://rnkit.dev/native/)
- [Testing](https://rnkit.dev/testing) and [DevTools](https://rnkit.dev/devtools)

## Status

The project is in early development. The API still changes between versions. Try it, and tell us what breaks in an [issue](https://github.com/rust-native-kit/rust-native-kit/issues).

## License

Licensed under either of [Apache License 2.0](https://github.com/rust-native-kit/rust-native-kit/blob/main/LICENSE-APACHE) or [MIT](https://github.com/rust-native-kit/rust-native-kit/blob/main/LICENSE-MIT), at your option.

Unless you state otherwise, any contribution you submit for inclusion in this project, as defined in the Apache License 2.0, is dual licensed as above, without additional terms or conditions.

<p align="center">
  <img src="docs/public/icon.svg" width="112" alt="">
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
  <a href="https://rust-native-kit.github.io/rust-native-kit/start/quick-start">Get started</a> ·
  <a href="https://rust-native-kit.github.io/rust-native-kit/">Documentation</a> ·
  <a href="https://rust-native-kit.github.io/rust-native-kit/start/first-app">Tutorial</a> ·
  <a href="CONTRIBUTING.md">Contributing</a>
</p>

<p align="center">
  <img src="docs/public/hero.webp" alt="The same travel app on iPhone, macOS, in a browser and on Android">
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
- **Edit while the app runs.** Save a file and the running app follows, on a simulator or a real phone.
- **Small updates.** A change in state updates only the properties that read it.
- **The whole SDK within reach.** Place any platform view in a screen and call its API from Rust.
- **One test for every platform.** Write a UI scenario in Rust and run it against the real app.

## Quick start

```sh
git clone https://github.com/rust-native-kit/rust-native-kit
cd rust-native-kit && ./scripts/install.sh && cd ..

rnkit init my-app
cd my-app
rnkit dev web      # or ios, android, macos, windows
```

The [quick start](https://rust-native-kit.github.io/rust-native-kit/start/quick-start) lists the tools each platform needs.

## Documentation

- [Build your first app](https://rust-native-kit.github.io/rust-native-kit/start/first-app)
- [State, layout, lists and navigation](https://rust-native-kit.github.io/rust-native-kit/guide/state)
- [Platform APIs](https://rust-native-kit.github.io/rust-native-kit/native/)
- [Testing](https://rust-native-kit.github.io/rust-native-kit/testing) and [DevTools](https://rust-native-kit.github.io/rust-native-kit/devtools)

## Status

The project is in early development. The API still changes, and nothing is published to crates.io yet. Try it, and tell us what breaks in an [issue](https://github.com/rust-native-kit/rust-native-kit/issues).

## License

Licensed under either of [Apache License 2.0](LICENSE-APACHE) or [MIT](LICENSE-MIT), at your option.

Unless you state otherwise, any contribution you submit for inclusion in this project, as defined in the Apache License 2.0, is dual licensed as above, without additional terms or conditions.

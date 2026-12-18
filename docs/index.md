---
layout: home
title: Rust Native Kit
titleTemplate: Native iOS, Android, macOS, Windows and web apps in Rust
description: Build native iOS, Android, macOS, Windows and web apps from one Rust codebase, with the platform's own controls, hot reload and over-the-air updates.
hero:
  name: Rust Native Kit
  text: Native apps, written in Rust
  tagline: One Rust codebase for iOS, Android, macOS, Windows and the web. Each platform draws its own controls.
  image:
    src: /icon.svg
    alt: Rust Native Kit
  actions:
    - theme: brand
      text: Get started
      link: /start/quick-start
    - theme: alt
      text: Build your first app
      link: /start/first-app
    - theme: alt
      text: GitHub
      link: https://github.com/rust-native-kit/rust-native-kit
features:
  - title: The platform's own controls
    details: A button is a UIButton on iPhone, an Android Button on Android, a WinUI Button on Windows and a button element in the browser.
    link: /guide/controls
  - title: Hot reload
    details: Save a file and the open app follows, on a simulator or a real phone. It stays on the same screen and keeps simple state.
    link: /start/hot-reload
  - title: Over-the-air updates
    details: Send a signed fix to a released app from your own server. An update that fails is taken back by itself.
    link: /ota
  - title: Your AI can see the app
    details: A new app teaches assistants the kit and lets them look at the running app, press its buttons and check their own work.
    link: /start/ai
  - title: The whole SDK within reach
    details: Place any view class of a platform in a screen, or call its SDK from Rust when the shared API is not enough.
    link: /native/
  - title: Updates only what changed
    details: A property subscribes to the state it reads. A change updates that property and leaves the rest of the screen alone.
    link: /guide/state
  - title: Navigation that belongs
    details: Declare tabs, stacks and links once. Back gestures, the system Back button and browser history work as people expect.
    link: /guide/navigation
  - title: One test, five platforms
    details: Write a UI scenario in Rust and run it against the real app on each platform.
    link: /testing
---

<img class="showcase" src="/hero.webp" alt="The same travel app on iPhone, macOS, in a browser and on Android">

## A screen is a Rust function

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

::: warning Early development
The API still changes between versions.
:::

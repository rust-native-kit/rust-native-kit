# Quick start

Create an app and open it in a few commands. The web target needs the fewest tools, so it is a good first run.

## 1. Install

You need [Rust](https://rustup.rs) and, for the web target, [wasm-pack](https://wasm-bindgen.github.io/wasm-pack/installer/).

```sh
cargo install rnkit --locked
rustup target add wasm32-unknown-unknown
```

Run `rnkit doctor` to see which platform tools are installed. For a missing one it shows the command that adds it and asks whether to run it.

Already have an app? See [Upgrade to 0.4](./upgrade) before moving a
project or publishing an OTA update.

## 2. Create an app

```sh
rnkit init my-app
cd my-app
```

Pick your platforms with the arrow keys and Space. The app starts with two tabs and a details screen.

## 3. Run it

```sh
rnkit dev web
```

Use `ios`, `android`, `macos` or `windows` in place of `web`. On iOS and Android the CLI asks which phone, tablet or simulator to use. Leave the command running and save a file to see the change.

## Tools for each platform

| Platform | You need |
| --- | --- |
| Web | wasm-pack and the `wasm32-unknown-unknown` Rust target |
| iOS | A Mac with Xcode |
| macOS | A Mac with Xcode |
| Android | JDK 17, Android SDK 36, NDK 27.1 and Gradle 9.4.1 |
| Windows | Windows x64 with MSVC, the Windows SDK and the .NET 8 SDK |

See [Create a project](projects.md) for exact versions and build outputs.

## Next

- [Build your first app](first-app.md) step by step.
- Learn how [state](../guide/state.md) and [layout](../guide/layout.md) work.
- See [what the new app contains](projects.md#what-you-start-with).

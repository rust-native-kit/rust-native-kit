# Quick start

Create an app and open it in a few commands. The web target needs the fewest tools, so it is a good first run.

## 1. Install

You need [Rust](https://rustup.rs) and, for the web target, [wasm-pack](https://wasm-bindgen.github.io/wasm-pack/installer/).

```sh
git clone https://github.com/rust-native-kit/rust-native-kit
cd rust-native-kit
./scripts/install.sh
rustup target add wasm32-unknown-unknown
```

On Windows run `./scripts/install.ps1` in PowerShell. Keep the checkout, because new projects use the kit from there.

## 2. Create an app

```sh
cd ..
rnkit init my-app
cd my-app
```

Pick a starting screen and your platforms with the arrow keys and Space.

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

`rnkit doctor` lists what is installed and what is missing. See [Create a project](projects.md) for exact versions and build outputs.

## Next

- [Build your first app](first-app.md) step by step.
- Learn how [state](../guide/state.md) and [layout](../guide/layout.md) work.
- Start from a template with tabs, routes or a conversation in [Create a project](projects.md#pick-a-starting-screen).

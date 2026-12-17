# Create a project

What `rnkit init` writes, the build tools of each platform and the starter templates.

Install the CLI with `cargo install rnkit`. New apps then use the published crates of the same version. A CLI built from a checkout with `./scripts/install.sh` uses local paths to that checkout instead, so keep the directory available. Choose one with `--registry` or `--kit-path PATH`. See the [release rehearsal](../release.md) to try exact Cargo versions with locally packaged crates.

```sh
cargo install rnkit
rnkit init reader --targets macos,ios,android,windows,web
cd reader
cargo test
rnkit doctor
rnkit doctor --target web --tools
rnkit build web --locked
```

Run `rnkit init my-app` in an interactive terminal to choose a starter and then platforms with the arrow keys, Space and Enter. Passing `--targets` skips the picker and uses the reader unless you specify `--example`. For the current directory use `rnkit init . --name reader --targets web`. Every app gets an [AGENTS.md and a connection for AI assistants](ai.md). Pass `--no-ai` to leave them out. Init checks for conflicts before writing. Use `--kit-path <checkout>` when the CLI was built elsewhere. Keep the SDK and app in the same relative locations or update the local workspace dependency paths in Cargo.toml.

The first build suggestion in the CLI and generated README uses the first selected target if its host OS matches. Otherwise it looks for the local desktop and then another selected target supported on this OS. `rnkit doctor <platform>` checks the tools.

Start with the platforms you need. Later, run `rnkit target add ios,android` from the application directory. The command keeps existing hosts, source files and custom profile settings. If a new file would conflict, it stops before installing the requested hosts. Run `rnkit check --target ios` with the appropriate toolchain or `cargo generate-lockfile` to resolve new dependencies before using `--locked`. Review the resulting lockfile.

The new application owns a Cargo workspace. Edit [the reader](../../tools/rnkit-build/templates/src/screens/reader.rs), its [model](../../tools/rnkit-build/templates/src/model.rs) and the selected [native entry points](../../tools/rnkit-build/templates/hosts). Each host links the same app crate. The template contains a single reader screen with two controls and a page label.

Run `rnkit doctor` from any directory to see what each platform needs. Inside an app it also checks that project's settings and host files. It finds the Android SDK, JDK and Gradle where Android Studio, Homebrew and the Gradle wrapper put them, so `ANDROID_HOME` and `JAVA_HOME` are optional. The install scripts add Cargo's binary directory to the user PATH when missing. Alternatively use `cargo install --locked --path tools/rnkit` with Cargo already on PATH.

| Platform | Develop | Build release |
| --- | --- | --- |
| iOS | `rnkit dev ios` | `rnkit build ios` |
| Android | `rnkit dev android` | `rnkit build android` |
| macOS | `rnkit dev macos` | `rnkit build macos` |
| Windows | `rnkit dev windows` | `rnkit build windows` |
| Web | `rnkit dev web` | `rnkit build web` |

Use `--debug` to build an unoptimized artifact. A build never installs an app. The legacy `rnkit build --target PLATFORM` keeps its debug default and iOS simulator destination.

`rnkit build` automatically selects a single platform. For multiple platforms use `--target` or the terminal picker. Use `--manifest-path <app>/Cargo.toml` outside the application. Run `cargo generate-lockfile` or `cargo test` once and commit Cargo.lock before using `--locked`. This flag checks Cargo's lockfile. Native tools resolve their own dependencies. Positional commands such as `rnkit build ios` produce release builds. Use `--debug` for debugging. The legacy `--target` form retains its debug default. Build prints the artifact path under `target/rnkit` and leaves installation and launch to the developer.

| Target | Build tools used by the starter | Output |
| --- | --- | --- |
| macos | Mac with Xcode and the native Rust toolchain | AppKit .app with a local ad hoc signature |
| ios | Mac with Xcode and `aarch64-apple-ios` | Unsigned device .app. Use `--simulator` with `aarch64-apple-ios-sim` for a simulator build |
| android | `aarch64-linux-android`, JDK 17, SDK 36, NDK 27.1.12297006, Gradle 9.4.1 | ARM64 APK for API 28 and up by default. [Choose other ABIs](../release.md#android-cpu-targets). Use `--release --android-bundle` for an AAB. Release outputs are unsigned by default |
| windows | Windows x64 with MSVC, Windows SDK, .NET 8 Desktop and `x86_64-pc-windows-msvc` | WinUI App.exe with adjacent files. Use `--release --windows-msix` for an [unsigned MSIX](../release.md#windows-packages) or `--release --windows-portable` for a ZIP including the runtimes |
| web | `wasm32-unknown-unknown` and wasm-pack | Serve the printed site directory over HTTP |

For Android set `ANDROID_HOME` and optionally `ANDROID_NDK_HOME`. The build uses the executable in `GRADLE`, a wrapper added to the host, or Gradle on PATH. The starter declares its MainActivity in the manifest and registers it in Rust with `components!`. On iOS edit the Swift delegate in App.swift. On macOS the Rust entry calls AppKit through `macos::run_with_window`.

The CLI builds the workspace layout created by `init`. Existing native projects, including the counter below, keep their own host commands.

## What you start with

The new app has two tabs, Home and Docs, and a details screen that Home opens. It follows light and dark mode.

| File | What it holds |
| --- | --- |
| `src/screens/` | One file for each screen. Start in `home.rs`. |
| `src/router/tabs.rs` | The tabs with their titles and icons |
| `src/router/routes.rs` | The addresses, such as `/home/details` |
| `src/components/` | What the screens share |
| `src/theme.rs` | Colors for light and dark mode |
| `tests/ui.rs` | The `open_details` test that drives the running app |

The app comes with an `AGENTS.md` for [AI assistants](ai.md).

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

Run `rnkit init my-app` in an interactive terminal to choose a starter and then platforms with the arrow keys, Space and Enter. Passing `--targets` skips the picker and uses the reader unless you specify `--example`. For the current directory use `rnkit init . --name reader --targets web`. Pass `--ai` to include AGENTS.md. Init checks for conflicts before writing. Use `--kit-path <checkout>` when the CLI was built elsewhere. Keep the SDK and app in the same relative locations or update the local workspace dependency paths in Cargo.toml.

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

## Pick a starting screen

```sh
rnkit init notes --example conversation --targets macos,ios,android,windows,web
cd notes
cargo generate-lockfile
rnkit run --target macos --locked
```

Use the host you have installed. The CLI includes all five examples.
They generate editable Rust sources, native host projects and UI tests.
Use `--ai` to generate guidance for that specific project.

| `--example` | Edit first | UI test |
| --- | --- | --- |
| `reader` (default) | `src/app.rs` | `reader_pages` |
| `conversation` | `src/app.rs` | `conversation`, `send_from_keyboard` |
| `tabs` | `src/app.rs` | `retained_tabs` |
| `routing` | `src/app.rs` | `story_routes` |
| `list-tabs` | `src/app.rs` | `reading_positions`, `list_edits`, `list_offset`, `scroll_axes`, `swapping` |

The conversation uses in-memory data, a 100,000-message history and
16 generated drawings shipped with the project. No photo service or Python
installation is needed. In the [network fixture](../../scripts/inbox/README.md),
the same screen instead exercises a local HTTP server and delayed loads.
For independent screens and local state, start with `rnkit init shelf --example tabs --targets web`.
To learn stacks, run `rnkit init stories --example routing --targets web`. Both keep the tab declaration in `src/app.rs`, shared bar settings in `src/router/tabs.rs` and screen bodies in `src/screens/`. The routing sample also resolves an application path in `src/router/routes.rs`. It demonstrates a direct push and opening a detail from another tab. On the web, open `/library/river` directly or use browser Back and Forward in both `rnkit dev web` and the release site. Neither sample requires an external service.

The [four-tab reader](../../scripts/layout/README.md) covers scrolling, resizing
rows, moving items and keeping a selection through tab switches.

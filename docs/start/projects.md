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

Run `rnkit init my-app` in an interactive terminal to choose platforms with the arrow keys, Space and Enter. Passing `--targets` skips the picker, and `--id com.example.reader` sets the [identifier for the stores](settings.md#identifier-and-version). The default app has Home and Docs tabs. For the current directory use `rnkit init . --name reader --targets web`. Every app gets an [AGENTS.md and a connection for AI assistants](ai.md). Pass `--no-ai` to leave them out. Init checks for conflicts before writing. Use `--kit-path <checkout>` when the CLI was built elsewhere. Keep the SDK and app in the same relative locations or update the local workspace dependency paths in Cargo.toml.

The CLI, generated README and assistant guide suggest the first selected target if its host OS matches. Otherwise it looks for the local desktop and then another selected target supported on this OS. `rnkit doctor <platform>` checks the tools.

Start with the platforms you need. Later, run `rnkit target add ios,android` from the application directory. The command keeps existing hosts, source files and custom profile settings. If a new file would conflict, it stops before installing the requested hosts. Run `rnkit check --target ios` with the appropriate toolchain or `cargo generate-lockfile` to resolve new dependencies before using `--locked`. Review the resulting lockfile.

The new application owns a Cargo workspace. Each [native entry point](../../tools/rnkit-build/templates/hosts) links the same app crate. Start with the [Home screen](../../tools/rnkit-build/templates/app/src/screens/home/mod.rs). The generated [app entry](../../tools/rnkit-build/templates/app/src/app.rs) connects the tabs and their routes.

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
| `src/app.rs` | The root screen that composes the app |
| `src/screens/home/mod.rs` | The `#[screen]` entry for Home |
| `src/screens/details/mod.rs` | The details screen and its back action |
| `src/screens/docs/mod.rs` | The Docs tab |
| `src/screens/docs/link.rs` | The `#[component]` for a documentation link |
| `src/router/tabs.rs` | The tabs with their titles and icons |
| `src/router/routes.rs` | The addresses, such as `/home/details` |
| `src/components/` | What the screens share |
| `src/theme.rs` | Colors for light and dark mode |
| `tests/ui.rs` | The `open_details` test that drives the running app |

### Adding a feature

Keep each screen in `src/screens/<name>/mod.rs`. Place a component used
only on that screen in a sibling file. For example, `screens/docs/mod.rs`
declares `mod link;` to use the link in `screens/docs/link.rs`. Put controls
that several screens use in `src/components/`.

The shared `page` gives each screen 20 units of horizontal padding.
Its content uses `.fill_width().max_width(480)`. The native parent measures
it on the first frame and on resize, including during hot reload.

Add these modules when the feature needs shared state or native work.
Declare them in `src/lib.rs` with `mod models;` and `mod api;`.

| Add when needed | Example |
| --- | --- |
| `src/models/inbox.rs`, exported by `src/models/mod.rs` | Define `#[model] struct Inbox` and an `impl Inbox` with a `mark_read` method. A button can call `model::<Inbox>().mark_read(id)`. |
| `src/api.rs` | Put `#[api]` functions here. Use `Service` for a shared native client and `Callback::forward` to watch its changes. |

See [model methods and ordered saves](../guide/state.md#model-methods-and-ordered-saves)
and [native services](../guide/api-functions.md#open-a-native-service).
These file locations are a convention. The same macros work in existing
projects that organize modules differently.

The app comes with an `AGENTS.md` for [AI assistants](ai.md).
Run `rnkit ai` to refresh the commands after changing targets.

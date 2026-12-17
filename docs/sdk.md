# Rust Native Kit SDK preview

This local development bundle contains a host CLI, its matching Rust sources, five platform catalogs, and the example source files used by API lookup. The CLI runs on the host named in `rnkit-sdk.json`. Keep the folder intact. The same source packages build for the target systems supported by your machine.

1. Check the archive hash against a trusted copy before unpacking. Use a new directory.
2. Add this SDK's `bin` directory to PATH, or call `bin/rnkit` directly. Use `bin\rnkit.exe` on Windows.
3. Create a project outside the SDK. The SDK must remain reachable at the paths recorded in the new Cargo.toml.

```sh
rnkit --version
rnkit api button --common
rnkit api UIButton --native --target ios
rnkit api --summary --target ios
rnkit init reader --targets web
cd reader
rnkit doctor --target web --tools
cargo generate-lockfile
rnkit test --locked
# Optional UI test with Playwright and Chromium installed
rnkit test reader_pages --target web --locked --json
rnkit run --target web --locked
rnkit build --target web --release --locked
```

Use `rnkit api --summary --json` to count mappings, overloads needing review,
and reasons for missing Rust paths. Include `--target ios --simulator` to
apply the Swift simulator changes. These are declaration counts. Layers
overlap, and device availability still depends on the selected OS.

Install Rust with Cargo and rustup. Choose the target toolchains before building. Cargo still needs access to third-party dependencies or an already populated cache. No platform SDK, OS binary, signing identity, or third-party package cache is included.

| Target | Development environment |
| --- | --- |
| Web | wasm32-unknown-unknown and wasm-pack 0.15.0 |
| macOS | Xcode command-line tools on macOS |
| iOS | Xcode, aarch64-apple-ios-sim or aarch64-apple-ios |
| Android | JDK 17, SDK 36, NDK 27.1.12297006, Gradle 9.4.1, aarch64-linux-android by default. |
| Windows | Windows x64 with MSVC, Windows SDK, .NET 8 Desktop, x86_64-pc-windows-msvc. Set your identity in `hosts/windows/Package.template.xml` |

Use `rnkit target add ios,android` to extend a generated project later. Check new toolchains and refresh the app lockfile before the next locked build. The app's README describes the next steps. The bundle includes three starter apps and additional test scripts. Use the source repository for the full test suite. Use `rnkit init --registry` only with a registry or local Cargo patches supplying exactly the CLI's version. This preview does not publish any packages.

## Build and package an app

Use an installed Rust 2024 toolchain (tested with Rust 1.94). Run these
commands inside an app that includes the selected host. Run
`rnkit doctor --target <target> --tools` there before the first build.

| Output | Command |
| --- | --- |
| Site directory | `rnkit build --target web --release --locked` |
| Local macOS app | `rnkit build --target macos --release --locked` |
| Arm64 iOS simulator app | `rnkit build --target ios --release --locked` |
| Unsigned iOS device app | `rnkit build --target ios --ios-device --release --locked` |
| Android APK or App Bundle | `rnkit build --target android --release --locked` for an APK. Add `--android-bundle` for an AAB |
| Portable Windows ZIP | `rnkit build --target windows --release --locked --windows-portable` |
| Unsigned Windows MSIX | `rnkit build --target windows --release --locked --windows-msix` |

The CLI prints the output path. Set `ANDROID_HOME` and make Gradle
available on PATH or set `GRADLE`. Android builds use ARM64 by default.
For a second ABI install the Rust target with
`rustup target add x86_64-linux-android` and set
`abis = ["arm64-v8a", "x86_64"]` under `[package.metadata.rnkit.android]`
in Cargo.toml. Configure your own app identity, signing and provisioning
before distribution. Android release outputs are unsigned by default.

For new iOS projects, Xcode writes `App.app.dSYM` next to each release
`App.app` and strips the executable's debug map. Keep the matching dSYM
privately for crash reports. Existing projects retain their Xcode settings.

## Choose a development device

Run `rnkit dev ios` or `rnkit dev android` from the app. Choose a connected
device or a virtual device in an interactive terminal. The iOS picker
supports filtering by name and version. Use `--device <id>` to skip the
picker. A physical iPhone needs Xcode pairing, Developer Mode and a
development signing identity. For wireless testing, first check that Xcode
can reach the paired device.

The iOS CLI tries a short-lived listener on the Mac's paired CoreDevice
tunnel. Only the selected device can join the session. The app connects
outbound. The CLI sends each module against the last acknowledged image
when a compact change is possible. It falls back to full modules for large
changes and to CoreDevice file transfer when a stream is unavailable.
The inspector and native restart handoff use app-private files.

Use `RNKIT_TRACE_WATCH=1 rnkit dev ios` to see the selected transport, guest
build time, translation time, payload size and receipt time. Watch traces
include local paths. The first `Ready` includes native setup. Later
`Patched` and `Updated` lines report individual saves. Restart an existing
dev session once after upgrading the CLI or native host.

## Run the example apps

Start in a directory outside the SDK with `rnkit` on PATH. The CLI ships
the examples and their Rust UI tests. Select one or more targets separated
by commas. Specify `--ai` to include an AGENTS.md for the selected app.

Open `src/app.rs` first. Each host calls the same entry exported by
`src/lib.rs`. Put each screen in `src/screens/`. The tabs and routing
examples define shared controls in `src/components/`, colors and spacing
in `src/theme/`, and the tab bar in `src/router/tabs.rs`. The routing
example also maps incoming paths in `src/router/routes.rs`. Add
`src/store/` for shared state and `src/data/` for data sources when needed.
Keep native startup and configuration in `hosts/`.

Run `rnkit init my-app` to choose an example and platforms interactively, or
`rnkit init my-app --example routing --targets ios,android,macos,windows,web`
to create a tabbed app with a detail screen on all five targets.

| `--example` | First screen | UI test |
| --- | --- | --- |
| `reader` (default) | `src/screens/reader.rs` | `reader_pages` |
| `tabs` | `src/screens/library.rs` | `retained_tabs` |
| `routing` | `src/screens/library.rs` | `story_routes` |
| `conversation` | `src/screens/inbox.rs` | `conversation`, `send_from_keyboard` |
| `list-tabs` | `src/screens/edits.rs` | `reading_positions`, `list_edits`, `list_offset`, `scroll_axes`, `swapping` |

```sh
rnkit init notes --example conversation --targets web
cd notes
cargo generate-lockfile
rnkit test --locked
rnkit run --target web --locked
```

All five examples include a test you can run without a device. For
example, the conversation test checks that Return sends committed text
only once. The list test checks that a hidden tab rejects an old tap and
keeps its editing step when you return. Device and browser tests in
`tests/ui.rs` run separately with the scenario names in the table.
Each starts with a fresh app. For example, `rnkit test list_offset --target
web --release --locked --json` opens the Fix tab before measuring it.
`reading_positions` exercises all four tabs in the same app instance.

The conversation has 100,000 messages and 16 generated illustrations.
Use either the send button or the keyboard action. Run
`rnkit test send_from_keyboard --target web --release --locked --json`
with the web testing tools below.
It uses no external image service. Replace a drawing under `assets/walk/`
and rebuild. Add new image paths to `images` under
`[package.metadata.rnkit.app]` in Cargo.toml and use the same spelling in
`image("assets/walk/0.png")`. Package public, static resources only.
Keep the web `rnkit-images/` directory next to `index.html` and serve both
from the same origin. Native apps read the files locally. The web app
fetches them on demand.

The additional layout and network probes use Python 3.11 or later.
Their scripts accept `--cli` for an absolute path to this SDK's CLI and
`--targets` to select hosts.

For web tests, install Node.js and Playwright. For example, run the
following in a POSIX shell.

```sh
npm install --prefix .browser --no-save playwright@1.62.1
export NODE_PATH="$PWD/.browser/node_modules"
node "$NODE_PATH/playwright/cli.js" install chromium
```

### Compare native layouts

The list-tabs example creates a four-tab app.
On a Mac with Xcode and the web tools installed, set `sdk` to the
unpacked rnkit directory and run the same checks in AppKit and Chromium.

```sh
sdk="$HOME/SDK/rnkit"
"$sdk/bin/rnkit" init "Reading App" --name reading --example list-tabs --targets macos,web
cd "Reading App"
cargo generate-lockfile
rnkit test reading_positions --target macos --release --locked --json > mac.json
rnkit test reading_positions --target web --release --locked --json > web.json
rnkit compare-layout mac.json web.json --max-spread 2
```

For Windows, use PowerShell in the parent directory. Redirect JSON as
UTF-8 when saving reports for later comparison.

```powershell
$sdk = Join-Path $HOME 'SDK\rnkit'
$cli = Join-Path $sdk 'bin\rnkit.exe'
& $cli init "Reading App" --name reading --example list-tabs --targets windows
Set-Location "Reading App"
cargo generate-lockfile
& $cli test reading_positions --target windows --release --locked --json
```

Choose a booted iOS simulator with `--target ios --device <UDID>`. On an
Android emulator use `--target android --device <serial>` and add
`--android-test-key` for a temporary signed copy of a release APK.
Collect reports from all five targets for `rnkit compare-layout --require-all`.
The comparison checks distances and sizes in logical units. Review the
rendered screens separately for clipping, colours and typography.

For a separate test app, run the [layout script](scripts/layout/prepare.py).
For example, run `python3 "$sdk/scripts/layout/prepare.py" Details --screen pages`.
The default script screen uses the same list-tabs starter.

| Script argument | UI test | What to check |
| --- | --- | --- |
| Default | `reading_positions` | Switch between four tabs, edit a 100,000-row list, keep selections and scroll positions |
| Default | `swapping` | Restore the same cell after 32 round trips |
| `--screen pages` | `bounded_pages` | Resize a detail and its parent while switching tabs |
| `--screen insets` | `content_insets` | Change padding with and without a border |
| `--screen edits` | `list_edits` | Keep a row under the same point during edits |
| `--screen offset` | `list_offset` | Keep an absolute scroll offset during a height change |
| `--screen scroll` | `scroll_axes` | Move horizontal and vertical views independently |

### Check packaged images

The [image script](scripts/pictures/prepare.py) creates a small app with
two declared images and a third file that should stay out of the package.

```sh
python3 "$sdk/scripts/pictures/prepare.py" Pictures --cli "$sdk/bin/rnkit"
cd Pictures
rnkit test packaged_images --target web --release --locked --json
```

### Test a local HTTP image service

In a separate terminal on the host machine, run
`python3 "$sdk/examples/counter/photos.py"` with the same SDK path.
The [image fixture](examples/counter/photos.py) serves generated
pictures on 127.0.0.1 port 18637. From a fresh working directory,
use the [conversation script](scripts/inbox/prepare.py).

```sh
python3 "$sdk/scripts/inbox/prepare.py" "Conversation App" --cli "$sdk/bin/rnkit"
cd "Conversation App"
rnkit test conversation --target web --release --locked --json
```

The sample uses in-memory data. It loads older messages, edits a detail,
archives and sends a draft. The Android sample allows HTTP to loopback.
For a dedicated emulator with a free port use
`adb -s <serial> reverse tcp:18637 tcp:18637` first, then remove that
mapping with `adb -s <serial> reverse --remove tcp:18637` when done.
Stop the local server with Ctrl+C.

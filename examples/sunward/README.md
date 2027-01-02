# RNKit Game

[한국어 제작 가이드](README.ko.md) · [패키지 선정과 현재 구조](ARCHITECTURE.ko.md) · [실행 검증 기록](VALIDATION.ko.md)

An experimental game workspace for Rust Native Kit. Sunward includes a side-scrolling platformer, a small 3D arena and an editor that works with the mouse, keyboard or touch. Each game has a playable objective and an input recording that can finish the original level.

## Start in this checkout

Use rustup. The game workspace pins Rust 1.97.1 and Bevy 0.20.1. It has its own Cargo.lock so building an ordinary RNKit app does not link the renderer. From the repository root on a Mac or Windows PC, build the CLI and start the samples.

```sh
cargo build --locked -p rnkit
target/debug/rnkit game demo
target/debug/rnkit game studio
```

This workspace and `rnkit game init` projects use [local lifetime fixes](vendor/README.md) to release imported shaders and explicitly return Vulkan command buffers during Android teardown. The Android ranchu emulator also rotates heavily reused Vulkan descriptor pools after their last live sets have been returned. For an existing host, copy the `[patch.crates-io]` entries from [Cargo.toml](Cargo.toml) into the host workspace root, adjust the paths to this SDK, and check each origin with `cargo tree -i <package>`. A 3D-only host can omit the sprite renderer patch. The wgpu-hal change only affects Android Vulkan builds. Cargo ignores patches in a dependency's manifest.

On Windows use `target\debug\rnkit.exe`. For sound effects add `--sfx` to `game demo` on a desktop with a working audio device. The standard packages keep audio optional. The first optimized build compiles the renderer and can take several minutes. Press Tab to switch scenes, F2 to edit or play, F3 for frame intervals and F5 for an original-map replay. During play, tap the score to toggle the same live frame statistics on a touch screen.

## Make a separate project

```sh
target/debug/rnkit game init my-world --dimension 3d --with-studio
target/debug/rnkit game test --project my-world
target/debug/rnkit game studio --project my-world
target/debug/rnkit game demo --project my-world
target/debug/rnkit game build --project my-world --target macos
```

Use a new directory with an ASCII package name. `--with-studio` includes both games, the source for their rules and presentation, and two editable maps. Without it, a small 2D or 3D example only enables its own renderer. Each project has local SDK paths in its manifest. Keep the checkout in place or update those paths after moving it. Commit the project's Cargo.lock after initial resolution. The CLI can find the SDK from a subdirectory of the checkout or via `game --kit-path /path/to/rust-native-kit`.

Each generated game has a project-specific library name and uses Cargo's normal project-local build directory. This keeps intermediate files separate even when two checkouts have the same package name. The first build compiles the renderer. Later builds in that project reuse its own cache. If you set `CARGO_TARGET_DIR` or `CARGO_BUILD_BUILD_DIR`, choose a separate path per project.

For the built-in games, saved files live in `game/levels` when run from the CLI. A generated game uses its own `levels` directory. Set `RNKIT_LEVELS` to change the runtime folder. Packaging validates and embeds saved maps at build time. Set `RNKIT_BAKE_LEVELS` to override the build input. Saved maps in the app's data directory take precedence over bundled defaults. F5, the default SDK benchmark and the local race use the original layouts.

Studio checks the active file about twice a second while editing. A valid external change loads into the undo history when there are no unsaved edits. If local and external versions both changed, use LOAD to inspect the disk version, then Undo to recover the local version. A malformed map cannot replace the running document. See the [controls and map format](README.ko.md).

Studio projects also embed `art/player.png`. Use one static PNG with six equal frames in a horizontal row, up to 512×512 pixels per frame and 4 MiB per file. The CLI supplies the art directory to Studio. On edits, the decoder runs on the I/O pool and the previous sprite stays visible if the new file is invalid. The build validates the same format. Set `RNKIT_ART` to change the live preview directory.

## Size a game view

RNKit sizes the outer control in logical units. Use `.fill()`, `.fill_width().grow(1)` inside a column or `.dimensions(320, 180)` for a preview. The [Android example](android/demo/src/lib.rs) keeps the primary session mounted when toggling a second one. The [Apple example](apple/examples/embedded.rs) publishes the score to a native label.

Use [GameViewport](src/viewport.rs) to map a logical rectangle to centered game coordinates. Choose `ViewFit::Contain`, `Cover` or `PixelPerfect`. Supply the device scale for integer physical pixel alignment. The two samples use a 960×456 playable region between controls. [Layout](gallery/src/layout.rs) shares rectangles between hit testing and drawing, wraps narrow toolbars and moves controls to side panels in very wide views. Press X or tap 2x to magnify the selected cell, then tap Fit to restore the entire map. Reselecting a brush clears it.

## Package a local build

All commands use `target/debug/rnkit game build --target <name>`. Omit `--project` for Sunward. The `play` profile uses optimization level 3 without link-time optimization. Add `--run` on a host that can run the result. Paths below are relative to the game's target directory.

| Target | Prerequisites and local output |
| --- | --- |
| `macos` | macOS with Xcode command line tools. `Sunward.app` is ad hoc signed for local use. |
| `windows` | Windows with MSVC build tools and PowerShell. `Sunward.exe` and the Studio smoke test run locally. On a Mac or Linux host set `LLVM_MINGW_PREFIX` to an unpacked UCRT LLVM-MinGW distribution and install the `x86_64-pc-windows-gnullvm` rustup target. Cross builds go in `windows-x64` and require a Windows machine to run. |
| `android` | A Bash host with JDK, zip, cargo-ndk, NDK, SDK platform 36, build tools 36.0.0, adb and the `aarch64-linux-android` rustup target. Set `ANDROID_HOME`, `ANDROID_NDK_HOME` and optionally `BUILD_TOOLS`. The debug-signed `android/Sunward.apk` targets arm64 and API 26 or later. Select one emulator or development device with `ANDROID_SERIAL`. |
| `ios-sim` | Apple Silicon, Xcode, a booted simulator and the `aarch64-apple-ios-sim` target. Output is `aarch64-apple-ios-sim/play/Sunward.app`. |
| `ios` | Xcode with the iOS SDK and the `aarch64-apple-ios` target. Output is `aarch64-apple-ios/play/Sunward-unsigned.app` until a development signature is supplied. |

To install on a physical iPhone or iPad, supply a matching `IOS_BUNDLE_ID`, `IOS_SIGN_IDENTITY`, `IOS_PROFILE` (path to a provisioning profile), `IOS_ENTITLEMENTS` (plist path) and `IOS_DEVICE_ID`. Then use `game build --target ios --run`. Keep these local. The scripts produce development builds. Publishing, store signing and notarization are separate steps. Generated apps use their project name in place of Sunward.

## Runtime and extension points

| Module | Ownership and update policy |
| --- | --- |
| [Session and Game](src/lib.rs) | An input buffer delivers actions once at 60 fixed ticks per second. At most six ticks can run in one frame. Pause clears pending input and time debt. Use `alpha()` for interpolation. |
| [Host](src/host.rs) | Mount a game with `host::mount`. Supply `Bindings` to rebind controls. Order application systems with `Stage::Input`, `Stage::Simulate` and `Stage::Present`. Gamepads require a backend that populates Bevy gamepad entities. |
| [2D](src/sprites.rs) and [3D](src/model.rs) | Pack static rectangles or colored boxes into mesh batches. Use independent actors for animation and occlusion. `Model` loads glTF scenes and shares clip handles. |
| [Rules](rules/src/lib.rs) | The two sample games implement tile collision, traversal, combat and reusable pathfinding without a renderer. Adjacent NPCs share a distance field. |
| [Physics](tests/physics.rs) | Enable `physics2d` or `physics3d` and add `PhysicsPlugin` for Rapier on Bevy's FixedUpdate. A body belongs to one simulation. The samples use custom kinematic rules. |
| [Native](src/native.rs) and [Apple](apple/src/lib.rs) | A canvas helper is available through `native`. The Apple adapter renders into a retained NSView or UIView on the owning UI thread. Each mounted view has its own FrameDriver. The [Android adapter](android/src/lib.rs) renders into a TextureView with a dedicated render thread per game. The Windows example runs in a standalone window. |
| [Audio](gallery/src/sound.rs) | Seedling and Firewheel synthesize short effects once the device rate is available. |

For a local race start `game server` and then `game demo --race --seat 1` and `game demo --race --seat 2` in separate terminals. The server listens on loopback UDP port 31972 and simulates two separate runs of Mint Grove. A missing input stream becomes neutral after 250 ms and a peer expires after three seconds. The prototype has no remote multiplayer service, matchmaking or rollback prediction.

## Android embedded demo

For a dismissible panel, give each mounted game its own `GameViewHandle` and use `game_view_with_handle`. On dismissal, ignore repeated taps and call `handle.close(callback)` once. Keep the view mounted until the render worker has finished its last frame and released the game. Remove the panel in the callback, as in the [two-view example](android/demo/src/lib.rs).

From the repository root, run `target/debug/rnkit --manifest-path game/android/demo/Cargo.toml build android --debug` with the game toolchain, Android SDK, NDK, Gradle and a JDK. The host targets ARM64 and API 28+. Install `game/android/demo/target/rnkit/android/debug/App.apk`. Open the demo and use **Two views** to add the second world. Each view owns a separate world and render device. A worker releases its world when the view closes and retains its device for up to five idle seconds. The UI thread keeps at most two idle workers.

Android can deliver the destruction callback after RNKit unmounts the panel. The listener holds a weak screen reference and a channel to retire the texture once rendering has detached. To check lifetime regressions, use the [shader tests](vendor/README.md) and [trace verifier](verify_lifetimes.py) described in the [validation notes](VALIDATION.ko.md). Compare live objects at the same idle point across cycles. Process memory also includes cached pages and driver allocations.

To exercise a dedicated emulator, start in the harbor with **Resize game** and **Two views** visible. Run `python3 game/android/stress.py --serial emulator-5554 --cycles 100 --out game/target/host-run` with its actual emulator ID and a new output directory. The test checks the focused app before taps and records surface sizes, process memory and screenshots. It checks the sunset and grove colors after each transition to detect blank views. Adapt the thresholds if you change the artwork. The wait times in `*-pixels.json` include screenshot transfer and validation.

Add `--mode resume` and choose a fresh output directory to test Home and foreground transitions. This opens both games, checks the same process and both surfaces after each return, then closes the second game and takes an idle sample. Use an emulator with the standard launcher.

Use `--mode remount --idle-checks` to compare memory after cache expiry. The script compares the first and every tenth close with another reading six seconds later, without forcing garbage collection. Compare `remount.json` with `remount-idle.json`. Both measure the whole process, including the running first game.

## Verify

Run `target/debug/rnkit game demo --sfx` for optional sound effects. For a separate test with a desktop output device, run the following from the game directory. The test opens and closes three apps in one process. For each app it sends 30 silent samples to the default output, checks each player's removal and checks that the three sound handles are released at shutdown.

```sh
cargo test --locked --profile play -p rnkit-gallery --features sfx --lib sound::tests::one_shot_players_finish_and_handles_follow_their_game -- --exact --ignored
```

Start the main checks at the repository root.

```sh
target/debug/rnkit game test
target/debug/rnkit game test --full
target/debug/rnkit game test --vendor
target/debug/rnkit game profile --rounds 5
cd game
cargo fmt --all --check
cargo clippy --workspace --all-features --all-targets --locked -- -D warnings
cargo test --workspace --locked --features physics2d,physics3d
cargo run --locked -p rnkit-game-apple --example embedded
apple/ios.sh run booted --dual --stress
apple/ios.sh run booted --dual --reopen
apple/ios.sh run booted --toggle --cycles 200
```

The last three commands need a Mac. The simulator host writes `Documents/resize.json` or `Documents/remount.json` inside its container. Each reports the primary tick count and sampled memory footprint over 100 transitions. Pass `--cycles 500` after `--reopen` for a longer run.

The quick test compiles the simulation, maps and rules without the renderer. It runs input recordings, checks the saved levels and tests local UDP on loopback. For a generated Studio project add `--project my-world` to test the game's own rules and maps. The checks validate property ranges and detect isolated 3D shards. A custom map still needs a playthrough. The small single-scene templates compile their renderer and run a movement and reset test. Use `--full` to test all workspace members with all features.

Add `--fixed-step` to profile the same simulation ticks on each display. This advances one game tick per frame while recording real intervals. Playback speed depends on the device in this mode. Use the default real-time mode for player-facing performance. Add `--project my-world` to profile a generated Studio game's active saved maps with the provided input sequences. Check the tick counts, scores and positions in the resulting report before comparing runs.

Open `frames.html` in a browser to inspect the slowest frame, switch between scenes and rounds, and see how often the frame intervals exceed the selected refresh budget. The report runs offline. To regenerate it for a recorded profile, run `target/debug/rnkit game report PATH_TO_CAPTURE` with the folder containing `report.json` and `frames.csv`.

Profiling writes two PNG files, `report.json` for each round, per-frame intervals and main schedule times in microseconds in `frames.csv`, and `summary.json` for the pooled samples in `game/target/captures`. Each round runs both reference games, skips 60 warm-up frames per scene, and samples 180 application frame intervals. The main schedule metric covers First through the capture system in Last. Rendering can run concurrently. Intervals include scheduling and display pacing. They do not measure input-to-photon latency or GPU execution time. Use `--render-stats` for available per-pass diagnostics with additional overhead. Keep the window visible, avoid concurrent builds, and compare the same resolution, scene, refresh rate and device.

Run `python3 game/verify_profiles.py game/target/captures` from the repository root. The offline checker uses Python and Pillow. It decodes the actual screenshots and checks the sunset and grass in addition to the numeric report. A fixed replay also checks that the white player is visible during a dash. These are spot checks for the bundled art. Adapt them if the palette or input recording changes. Pass several fixed replay directories together to compare simulation outcomes across devices.

For a mobile test use `game profile --target android` or `game profile --target ios-sim`. These commands install the development app and restart it on the device selected by `ANDROID_SERIAL` or `IOS_SIMULATOR`. Save any current edits first. Keep the device unlocked and the app in the foreground. The command copies the report and screenshots into a new subdirectory of `game/target/captures/<platform>/`. The simulator and software Vulkan renderer have very different timing from physical devices.

The checker validates screenshot dimensions, frame counts and totals for every round in both scenes. It compares positions and outcomes after 240 ticks across fixed-step runs. Real-time runs can advance different numbers of ticks.

Add `--min-fps 55 --max-p95-ms 22` to set example limits for each scene across all rounds. A miss returns a nonzero status and retains the captures. Use `--out NEW_DIR` for a specific new directory, or let the command choose a fresh directory for each budget check. The same options work for Studio projects and mobile runs.

For the bundled maps, `python3 -B game/verify_profiles.py --require-trace NEW_DIR` recomputes the summary and the individual round metrics from the CSV and checks both screenshots. Each CSV run number selects a one-based row in `report.json`. Mean FPS uses total elapsed time including stalls. The main schedule may overlap rendering.

The UIKit host can open a second game with **Two views** and close it with **One view**. Use `--toggle --cycles 200` to exercise the same button 200 times. From `game/`, build the ARM64 device example with `RNKIT_IOS_TARGET=device GAME_PROFILE=play bash apple/ios.sh`. An unsigned build needs a provisioning profile and a development signature to run. For a signed install, set `IOS_DEVICE_ID`, `IOS_BUNDLE_ID`, `IOS_SIGN_IDENTITY`, `IOS_PROFILE` and `IOS_ENTITLEMENTS` for this app and append `run`.

The Android `--control-from` experiment writes an offline `comparison.html` alongside `control.json`. Replay paired captures with `python3 -B android/view_report.py remount-idle.json control.json --html comparison-new.html` from the game directory. The chart compares changes since the first closed view, using the same elapsed times for both runs.

### Apple view clocks

Use [`game_view`](apple/src/lib.rs) for automatic playback on the UI thread. It follows the display refresh on iOS and macOS 14 or later and uses a local 60 Hz timer on older Macs. Removing the view detaches its observer. If an observer closes and remounts a game, the current frame keeps its old world valid until the callback returns.

When the app owns its display link, mount one `FrameDriver::view` per driver, call `frame` once per update and stop calling it after `suspend` until the app resumes. The [iOS example](apple/examples/ios_host.rs) uses this mode.

### Checking repeated view teardown

On the iOS Simulator, add `--auto-clock` to `target/debug/rnkit game lifetime --simulator booted --cycles 100` to test automatic playback. The checker requires the observer to be gone by the time the close call returns and checks for further ticks. To test close and suspend from inside an observer, run `cd game && cargo test --locked --profile play -p rnkit-game-apple --lib` on a Mac.

Run `target/debug/rnkit game lifetime --cycles 100` on a Mac to open and close alternating game views in one window, keep the TSV under `game/target/`, and verify it with Python 3. Add `--simulator booted` for a running iOS Simulator or `--emulator emulator-5554` with the serial of a dedicated ARM64 Android emulator. These commands instrument a temporary copy, install and launch a separate `dev.rnkit.gameqa` app and keep the records under `game/target/lifetime-*`. From any host, pass a recorded trace with `--macos FILE`, `--ios FILE` or `--android FILE` and the expected `--cycles`. Android's `--after-gc --require-collected` also checks whether all tracked Java view and texture wrappers were collected. Android may defer collection even after a native texture was released. Compare `android/before-open.json` against `android/checkpoints.json` to separate startup from repeated opens. iOS alternates 2D and 3D and checks GPU ownership at close and after ten display callbacks. Use `--early-close` on the simulator to exercise shutdown during startup. Add `--require-immediate` to fail on any handles left at the moment of closure.

The [lifetime report](VALIDATION.ko.md) separates active game objects, GPU handles, Rust allocations and total process memory. On Android, a UI thread may keep two idle rendering threads. A worker releases its cached graphics device after five seconds of inactivity. Check a single closed view after that interval, then repeat with a second view while the first game keeps running.

Unmounting a panel clears its matching weak handle. When Android finalizes local callbacks on a different thread, the first queued release wakes the owner through the UI dispatcher. The owner can then drop the listeners even if the app stays idle. The [diagnostic builds](diagnostics/README.ko.md) compare Rust allocations at cache expiry and after requesting garbage collection. Production builds leave collection to Android.

Live `rnkit game lifetime` runs save an offline chart in `lifetime.html`. When reading an existing trace, add `--html NEW_FILE` to create a chart. The report keeps failed byte limits and late iOS releases visible. Use the sample selector to inspect the failing close.

Use [verify_lifetimes.py](verify_lifetimes.py) for the single-view [instrumented traces](diagnostics/README.ko.md). It checks the lifecycle callbacks and reports live Rust allocations relative to the tenth close. Add `--max-extra-allocations` and `--max-extra-bytes` to enforce a known budget. The normal demo and `game profile` do not generate these diagnostic traces.

On macOS, the [lifetime example](apple/examples/lifetime.rs) alternates 2D and 3D panels within the same live window. From `game/`, run `cargo run --locked --profile play -p rnkit-game-apple --example lifetime -- target/mac-lifetimes.tsv 500` with a new TSV filename, then `python3 -B verify_lifetimes.py --macos target/mac-lifetimes.tsv --cycles 500`.

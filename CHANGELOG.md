# Changelog

All notable changes to Rust Native Kit are listed here. The version of the kit
is the one of `rust-native-kit` and `rnkit`. A release publishes those and the
packages that changed, so the other packages keep the version of their last
release.

## 0.4.9 - unreleased

- `Link::quic` connects a game as fast as UDP and with encryption, to a server in
  any language with a QUIC library. `rnkit game add --quic` adds it.
- `rnkit_game::net::Together` plays the whole game on every device and sends only
  the inputs, as for a fight or a race. It corrects itself when one comes late.
- On Windows `pick_file`, `files()`, `take_photo`, `share`, `notify` and a
  `Notice` for now work with the dialogs of Windows. They answered `Unsupported`.
- `rnkit game doctor`, `test`, `run` and `build` download a finished tool on a Mac
  and on Windows the first time. Cargo built it for about two minutes before.
- `rnkit game test` ends with what passed and how to play a recorded check.
- `.background` takes a color with alpha, such as `Color::WHITE.opacity(0.6)`,
  `Color::rgba(0, 0, 0, 40)` or a `Token` of two of them.
- `.radius` rounds an image also when it has no background.
- A checkbox, radio button and spinner without `.tint` are the same gray as a
  switch on every platform. `.tint` also colors the first two on a Mac.
- A `select`, `date_picker` and `time_picker` with a border or background have
  room around their words. On an iPhone the words of a wide `select` begin at the
  start, and on the web its arrow follows the padding.
- A screen that is only a `list` keeps clear of the clock.
- A build on a computer without `wasm-pack` or the Rust target of the platform
  says so first, with the command that installs it. It stopped at
  `cannot run wasm-pack` or `can't find crate for core`.

## 0.4.8 - 2027-01-02

- On a Mac a long `text` without any size or style wraps too. It still pushed the
  page out of the window in 0.4.7.
- An app that updates only some packages of the kit in its `Cargo.lock` builds.
  With 0.4.7 it could stop at `missing field inset`.

## 0.4.7 - 2027-01-02

- Text wraps. It was cut off after one line. Use `.lines(1)` for a single line.
  `.ellipsis()` still means one line, unless `.lines` says more.
- The content of a screen keeps clear of the clock and the other bars of the
  system without `.safe_area()`. Use `.edge_to_edge()` to fill the whole screen.
  A screen that uses `.safe_area()`, `.safe_top()` and the like, or reads
  `environment().safe_area()`, looks as before.
- A button with `.enabled(false)` looks faint. `.disabled(...)` or an opacity of
  your own takes the place of that.
- `text` takes `.background`, `.padding`, `.radius`, `.border` and `.shadow`.
- On a Mac a button with an icon and a `stack!` are as wide as their content, as
  on the other platforms. Use `.fill_width()` for the full width. A long text no
  longer pushes the page out of the window.
- An app with images or device features builds on Intel Macs again. It used a
  method of AppKit that begins with macOS 11.
- `rnkit run macos` and `rnkit build macos` on an Intel Mac make an app that
  starts. It ended at once with `Library not loaded: @rpath/libswiftCore.dylib`.
- Android hides what is typed into a field with `.secret()`. It was readable.
- On Android a switch shows its knob on a white page, `.tint` colors a slider
  and a progress bar, and an image with `ImageFit::Cover` stays in its frame.
- A `select`, `date_picker` and `time_picker` take `.padding`, and `Color::rgba`
  makes a color with alpha.
- The hint of a text field on a Mac is as faint as on the other platforms.
- `rnkit dev web` and `rnkit run web` also open at `localhost`.

## 0.4.6 - 2027-01-02

- `rnkit studio` is the one command for Studio. It takes the options that
  `rnkit game studio` had, which is gone: `rnkit studio my-game --with-game`.
- `rnkit studio` downloads the finished Studio also when it opens a project.

## 0.4.5 - 2027-01-02

- `rnkit_game::net` has the parts for playing together with a server in any
  language: `Link` connects over WebSocket, UDP or anything on Tokio, `Peers`
  and `Smooth` show the others, `Predicted` shows your own moves at once, and
  `Sent` and `Received` deliver what must arrive. `rnkit game add --net` adds it.
- `Later` can use HTTP and gRPC clients with the feature `net`.

## 0.4.4 - 2027-01-02

- `rnkit-game` is new: an engine for 2D and 3D games in a window, in an app and
  on phones. It has scenes, physics, animation, sound, particles, effects,
  navigation, AI, saves, touch controls and controllers.
- `rnkit game` makes, edits, checks, measures and packages a game. RNKit Studio
  is a visual editor for Mac and Windows. The CLI installs the tools it needs
  the first time.
- `rnkit studio` opens Studio from any folder, with a list of your projects and
  six ways to begin a new one.
- `rnkit-scores` is new: leaderboards and achievements of Game Center and
  Google Play Games.
- `rnkit_store::updates` reports purchases that finish later.

## 0.4.3 - 2026-12-29

- `rnkit dev web` builds with `wasm-bindgen` 0.2.131. A new app that got this
  version stopped with `type annotations needed` in `rnkit-list`.

## 0.4.2 - 2026-12-29

- `rnkit upgrade` moves every version of the kit in a project: open requirements
  such as `rnkit-renderer = "0.3"`, and the crates of the same repository that
  the app uses by path, with their workspace. Before, those stayed behind and a
  second copy of a package could end up in the app. `--check` lists the files.
- `rnkit upgrade` merges a native file where the app and the kit have the same
  code and only a comment differs. When a person has to choose, it prints only
  what the file still lacks.
- `scripts/install.sh` replaces an `rnkit` that Cargo did not install.
- The first app of the documentation starts from the project that `rnkit init`
  makes, without warnings about unused code.

## 0.4.1 - 2026-12-23

- DevTools, `rnkit inspect` and the assistant keep their selected view when an edit only changes a text, color or size.

## 0.4.0 - 2026-12-23

This release starts the 0.4 line. See [Moving from 0.3](docs/start/upgrade.md#moving-from-03).

- `rnkit upgrade` now updates the native projects in `hosts` too. It merges what
  the kit changed since the app was made and keeps the changes of the app. Where
  both changed the same lines, it prints the change instead. `rnkit doctor` and
  `rnkit upgrade --check` list the files that are behind.
- Enums and structs that can grow, such as `Permission`, `Connection`, `Curve`
  and `CrashReport`, are `non_exhaustive`. A later release can add to them
  without breaking an app.
- Parts of the kit for renderers and hosts left the documentation of
  `rust-native-kit`. They still compile.
- Apps build with Rust 1.100, where Cargo keeps libraries in another folder.
  Before, the kit did not find the native extensions of an app there, and
  `Instant::now()` stopped a screen during hot reload.
- `rnkit init` on Windows works when the checkout of the kit is on another drive.
- The `list-tabs` example of `rnkit init` compiles again.
- Described [what stays compatible](docs/start/stability.md) between releases.

### Files

- A picked file can be of any size. It was 3 MB, and the screen stood still
  while the file was read. `device::files()` asks for some types only and can
  give [the path of a copy](docs/guide/device.md#pick-a-file-of-any-size).
- A screen that runs in the VM can use 1 GB of memory instead of 64 MB.

### Text

- Added [`.secret()`](docs/guide/text-input.md#passwords) for passwords.
- Added `selection` and `select` to the handle of a text field.
- Added `.underline()` and `.strikethrough()` to `text`.

### Scrolling and sheets

- Added [`.reveal`, `.hold_scroll` and `.scroll_to_start_on`](docs/guide/scrolling.md#ask-from-a-view-inside)
  for a view that has no handle of the scroll view around it.
- A `text_area` in a scroll view scrolls its own text on Android. Before, the
  scroll view took the finger.
- Added `.max_width` for a sheet on a phone on its side or on a tablet.
- The rows of a sheet go on behind the bar of the system, and a sheet that
  measures its content follows it when it changes.

### Toolbar

- Added [`toolbar_action`](docs/guide/navigation.md#toolbar-actions), a button
  with words that is of glass on iOS.

### Editors, players and games

New packages for apps that draw on their own:

- `rnkit-gl`, [a view for an engine of your own](docs/guide/gl.md) with OpenGL
  ES 3.
- `rnkit-raster`, [letters and pictures as pixels](docs/guide/raster.md) with
  the fonts and codecs of the system.
- `rnkit-editor`, [the keyboard for text that the app draws](docs/guide/editor.md).
- `rnkit-av`, [samples and film files](docs/guide/av.md): the microphone, a
  speaker for sound that the app makes, and an MP4 from pixels.
- `rnkit-output`, [printing and pictures of the clipboard](docs/guide/output.md).

### Packages and hosts

- A package can declare Android content providers.
- Added `rust_native::android::with_context` for a package that asks something
  of the Android system.
- On Android, picking a file and asking for a permission work in a screen that
  another app shows in an Activity of its own.

### Fixed

- A button that opens a sheet no longer looks pressed after the sheet is gone.
- `rnkit inspect` names the native view behind each view during hot reload.

## 0.3.2 - 2026-12-22

- `splash` is no longer in the prelude, where 0.3.1 put it. An app with a
  module of that name did not compile. Write `use rust_native::splash`.
- `rnkit upgrade` of a CLI built from a checkout now updates an app that uses
  crates.io. Apps that use the checkout by path still follow it.

## 0.3.1 - 2026-12-22

### Set up an app in Cargo.toml

- Added [identifier and version](docs/start/settings.md#identifier-and-version),
  [launch screen](docs/start/settings.md#launch-screen), a layered Android icon,
  [environments](docs/start/settings.md#environments) with `--env`, and
  [web links](docs/start/settings.md#web-links). The build puts them over the
  files in `hosts` and never writes into those. An app without the settings
  builds as before.
- Added `rust_native::app` for the identifier, version, environment and
  variables of the running app, and `splash::keep` and `splash::hide`.
- Added per-app languages for the settings of iOS and Android.

### Release

- Added `rnkit build --signed` for iOS, Android, macOS and MSIX, and
  `rnkit doctor --release`. See [Release an app](docs/start/release-app.md).
- iOS builds contain a privacy manifest with what the kit uses.

### Features of an app

- Added [translations](docs/guide/translations.md) and
  [crash reports](docs/guide/crashes.md) as features of `rust-native-kit`.
- Added notifications with a link and a time, permission status, a way to the
  settings of the system, network state and `keep_awake` to
  [`device`](docs/guide/device.md#notifications-of-the-device).

- Added the packages `rnkit-webview` for a [web view](docs/guide/webview.md) and
  `rnkit-media` for [video, sound and recording](docs/guide/media.md).
- Added the packages `rnkit-push` for [push messages](docs/guide/push.md) and
  `rnkit-store` for [purchases](docs/guide/store.md). A package can now declare
  Android services and metadata.

### Fixed

- An iOS app now links the `frameworks` that a package names. Cargo dropped
  them from the static library, and such an app ended at its start.
- Android builds give Gradle 2 GB of memory unless `gradle.properties` sets
  `org.gradle.jvmargs`. A release with a few libraries ran out of memory.
- iOS reports a tap on a notification that started the app. Hosts made before
  this release need [one call in App.swift](docs/guide/device.md#notifications-of-the-device).
- Rebuilt the Android Material sheet on the edge-to-edge theme of the
  library. The sheet rises with the keyboard without being cut off, slides
  in and out without fading, and keeps its contents while it closes.
- `floating_grabber` on Android uses the Material handle on an opaque row
  instead of a blurred edge. The handle of a sized sheet no longer scrolls
  away, and a sheet follows a drag that starts on content at its top.

## 0.3.0 - 2026-12-21

### Upgrade

- Move the CLI, shared crates and application to [0.3 together](docs/start/upgrade.md).
  The inspector now uses protocol 3 for network diagnostics. Hot reload
  and OTA retain screen format 7. Rebuild a host before using new native
  APIs from replacement screens.

### Networking

- Added optional [HTTP, query, WebSocket and gRPC clients](docs/guide/networking.md).
  Use feature flags in the facade or depend on the individual packages.
- Added bounded network diagnostics in DevTools, the CLI and MCP.
  The recorder excludes URLs, headers and payload content. Production
  builds with debug assertions off collect no entries.
- Added feature selection, host boundaries, error handling and examples
  to `rnkit api`, project AI instructions and the documentation index.

### Application development

- Added native services, scoped callback streams, task queues, model
  handles, native data directories and key storage. Kept window and
  environment context with scoped models and reactive reads.
- Updated the generated project structure, platform toolbar controls,
  Android layout, scroll-to-end behavior, iOS toolbars and Apple scrolling.
- Prevented duplicate startup subscriptions while the first prepared
  development guest connects. Improved VM dependency handling and
  diagnostics when native API changes require rebuilding the host.

## 0.2.0 - 2026-12-21

### Upgrading

- Move the CLI, app and shared Rust UI packages together. The new
  [0.2 line](docs/start/upgrade.md) keeps 0.1 apps from resolving
  incompatible renderer types during a dependency update.
- The screen format used for live updates and OTA is now version 7.
  Existing store builds using format 6 reject format 7 updates. Keep the
  original lockfile for those builds. After upgrading, rebuild the app
  and record its new store build before generating OTA updates.
- If you use the lower-level renderer API, `SheetOptions::grabber` now
  takes `Option<SheetGrabber>`. Use `Hidden` or `System` for the old
  boolean values. The sheet builder still accepts `.grabber(bool)`.

### Changed

- A background tap or click in a native window or sheet releases editor
  focus. Mobile drags preserve focus.
- `switch_view` replaces `keyed` for switching part of a screen when a value
  changes. The arguments and state lifetime are unchanged. The old name
  remains available with a deprecation warning.
- The watcher keeps private, screen-only UI constructor imports out of the
  native key in simple modules. Native changes report their declaration and
  location. The CLI distinguishes dispatched button events from device taps.
- [Light touch feedback](docs/guide/device.md#touch-feedback) requests
  Android's `KEYBOARD_TAP` effect. The selection effect is unchanged.

### Added

- UI scenarios can check that a mounted editor lost focus with
  `field.expect_unfocused()`.
- Containers support maximum dimensions, aspect ratios, fitted groups,
  pointer pass-through, per-corner radii, alpha gradients and custom shadows.
- Animation supports cubic Bézier timing, timed button feedback and opt-in
  transitions for `switch_view`.
- Mobile UI scenarios can tap by coordinates, rotate and check keyboard clearance.
- A root `stack!` supports [keyboard overlay](docs/guide/text-input.md#the-keyboard-on-a-phone)
  on mobile. Sized sheets support a [floating handle](docs/guide/dialogs.md#choose-the-mobile-sheet-size-and-surface)
  over scrolling content.

### Fixed

- Window hosts preserve resize notifications received during a renderer
  update. Live reload restores scroll positions before finishing the update.
- On iOS, switching away from a focused field now lays out the incoming
  page before dismissing the keyboard. A fade could previously stretch
  the new page from the top-left corner.
- iOS also commits pending layout changes when a focused editor leaves
  a plain `switch_view` or `when`. Fixed headers stay in place during blur.
- On Android, rapid successive taps on the same button keep native click
  handling when an earlier release clears the next pressed state.
- iOS keeps the last visible contents of a closing sheet and can transfer
  focus to an editor on the arriving page during dismissal.
- Page switches clear stale outgoing content on rapid replacement or resize.
  Interrupting an iOS swap preserves unrelated layer animations.
- AppKit preserves the center of a rotated control while scaling it on press.
- Mobile sheet lists can scroll from a press on a row. Android resolves a
  percentage height once for both the sheet and its scroll viewport.

## 0.1.7 - 2026-12-21

- Root views fill the window by default. Use explicit safe insets on
  content that needs them. See the [layout guide](docs/guide/layout.md)
  for host changes in projects generated with older versions.

## 0.1.6 - 2026-12-21

### Added

- `drawer(open, menu, content)` keeps both children mounted. Its platform
  defaults use an AppKit sidebar, a WinUI SplitView, an iOS reveal and an
  Android overlay. [Drawer configuration](docs/guide/dialogs.md#drawer)
- Mobile sheets accept fixed, percentage and content heights, a height limit,
  a surface color, a corner radius and a separate grabber setting.
  [Sheet configuration](docs/guide/dialogs.md#choose-the-mobile-sheet-size-and-surface)
- Native text fields and text areas accept a font family, size and weight.

### Changed

- The screen format is now 6. Apps built with format 5 or earlier reject
  these updates. Ship a new store build before distributing format 6 updates.
  To patch an existing store build, use its source and original lockfile.

### Fixed

- An inspector action that mounts a screen can safely read the current
  build identifier again. Opening a login sheet with `rnkit press` on
  Android could previously stop the development app.
- Hot reload skips edits to ordinary test modules gated by `#[cfg(test)]`
  and excludes those tests from the shared API keys. Apps with affected
  keys should check OTA compatibility against their store build record.
- The Android activity keeps safe area padding for layout and allows
  explicitly offset decorations and shadows to draw into those insets.
- Android preserves fractional glyph advances for bundled fonts. Explicit
  line heights include the first and last line even on single-line labels.
- macOS keeps the same text baseline when a label is limited to one line.
  Large titles and small captions now use the same layout as wrapping labels.
- Windows filters images when decoding them at smaller sizes, smoothing
  diagonal edges on high-resolution artwork and small logos.

## 0.1.5 - 2026-12-20

### Added

- `State::map` and `Memo::map` borrow a value and cache a projection. Chain
  them or use `memo(move || ...)` to combine inputs. All three return a
  read-only `Memo<T>` that updates subscribers only when its result changes.

### Deprecated

- `derived()` and `Derived<T>` still work. Use `memo()` and `Memo<T>` in new code.

### Fixed

- Apple overlays read the layer background as a Core Graphics color. This
  fixes a debug crash when the pointer hits the background of a macOS stack.

## 0.1.4 - 2026-12-20

### Added

- Hot reload preserves a unique `state` holding `Option<String>`, optional
  numbers, booleans and characters across compatible screen edits. Integer
  state now also covers `i128` and `u128`. Clearing a selection survives a
  reload. Automatic state still resets when the native app restarts.

- OTA-enabled native releases save a local record of their linked
  `#[api]` functions and `#[native_view]` factories. `rnkit ota pack` and
  `rnkit ota verify` check matching records automatically. Use
  `--store-build <JSON>` to check one or more archived releases.

- On macOS, iOS and Android, hot reload can keep an unchanged
  `#[native_view]` alive when a sibling changes. The host checks the
  factory, key, arguments, value and layout. Views with screen callbacks
  receive new handlers on a fresh mount.

- On a native VM preview, `NativeProp::hold_reload()` keeps the current
  platform view attached during a stroke. The latest screen can take over
  when the last interaction ends. On macOS, iOS and Android, `watch_pointer`
  reports input samples to the host. On macOS and iOS, `watch_size` also
  reports view size changes.

- On macOS, iOS and Android, `native_with_cleanup` runs a cleanup action for each
  mounted platform view. A GPU editor can detach the old surface before
  hot reload connects its document to a new one.

- `#[native_view]` registers a platform control with the app so its screen
  can hot reload. `NativeProp` supplies reactive values and `NativeEvent`
  returns UI events. OTA builds list the required factories and the host
  checks them before the first render. `NativeProp::session` lets a new
  control reuse its document's editing state during hot reload.

- `#[api]` marks a function that uses the network, a file, a database, a
  thread, or a library that uses them. An app with such code
  could not hot reload at all. Now its screens reload in place and call
  the function, which stays machine code in the app. Plain and `async`
  functions work, with arguments and a result that serde can write and
  read. In a finished app the mark does nothing. A change to such a
  function, to code beside it, or to a module that is kept out of the
  screens builds the app again, and `rnkit dev` says so. See the new guide
  "Network, files and databases".
- `SystemTime::now()`, `Instant::now()` and `elapsed()` work in a screen
  during hot reload and after an update over the air. They stopped the
  screens before, because the interpreter has no clock: the app now lends
  its own.
- `Callback<T>` lets an `#[api]` function tell a screen when something
  happens, from any thread and as often as it likes: a message from a
  server, a step of a download. A screen makes one with `callback(|value|
  ...)`. It ends with the screen, and the function hears that.
- An update over the air can call the `#[api]` functions of the app in the
  store. `rnkit ota pack` lists them, and an app refuses an update that
  asks for one it does not have or one that changed.

- `spinner()`, the activity indicator of each platform.
- Fonts of the app. List `.ttf` and `.otf` files as `fonts = [...]` in
  Cargo.toml and name the family: `text("Hello").font("Pretendard")`. The
  weight of the text picks the file. A package can bring fonts too.
- `.line_height(points)` and `.letter_spacing(points)` on a text.
- `environment().active()` tells whether the app is in front, and
  `environment().locale()` the first language of the person.
- `StatusBar`: light or dark letters in the bar at the top of a phone, or
  no bar.
- `image(url).on_load(|ok| ...)` tells when a picture has arrived or could
  not be loaded, for a spinner or a text in its place.
- `scroll_view(...).refresh(refreshing, load)` and
  `list(...).refresh(refreshing, load)`: pull the content down to load it
  again, on iOS and Android.

### Changed

- During VM previews, the watcher parses a saved Rust file once for
  API changes, syntax errors and property updates.

- On compatible Rust source edits, `rnkit dev` compiles the app and VM
  entry points in a single compiler invocation. The first edit can reuse
  the recorded commands even when Cargo just created the lockfile.
  The initial Cargo build and OTA build still use separate crates.

- In an active VM preview, `rnkit dev` waits 8 ms for more file events
  when one nonempty Rust source changes. Batches containing multiple
  sources, a manifest or a lockfile retain the 35 ms wait.

- An automatic development restart can restore small, explicitly named
  `dev::state` values from the active screen. Pressing `R` still resets them.
- In packages with `#[api]`, changes to helpers and types in other Rust
  files under `src/` trigger a rebuild. Updates that call an API now require
  matching shared code in the installed app.
- A failed replacement keeps the previous screen's callbacks alive. Passing
  the same callback twice keeps both senders connected.
- Elapsed time uses a monotonic clock. If a screen needs a browser time
  zone import, the CLI points to the call to move into an `#[api]` function.

- The format between the screens and the app is 5. It had changed since
  0.1.3 without a new number. An app built with 0.1.3 or older refuses an
  update that was made with this kit, and needs a new store build first.
- `rnkit dev` says why an app does not hot reload and what to do: it names
  the package that cannot be compiled for the screens and the table of
  Cargo.toml to move it to. Before, it said `Using native dev (the app does
  not compile)` for every cause.

- A released Android app writes what it prints to the system log under
  the tag `rnkit`, as a debug build does. Before, the message of a panic
  and the reason an update was left out were lost.

- A new app with an Android host can use the network: `rnkit init` and
  `rnkit target add android` write `internet = true` under
  `[package.metadata.rnkit.permissions]`. Take the line out of an app that
  never goes online.

### Documentation

- [Make a part of your own](docs/guide/parts.md), with a complete package
  as an example: `examples/rating`.

### Fixed

- OTA releases the store lock when an operation ends, even if a process
  starting at the same time still holds a copy of the file descriptor.
- When packaging an update for a project on 0.1.3 or earlier, the CLI
  checks the resolved bridge version before labeling the update as format 4.

- On macOS, a retained button from a replaced screen is disabled on
  removal. AppKit can no longer report a successful press on it.

- On iOS, the final Xcode link could leave API and native view
  registrations in the Rust archive. OTA releases and VM previews now
  load those registrations even when no bundled screen calls them.

- If an input finishes a gesture and releases a waiting hot reload,
  `rnkit press`, `rnkit type` and `rnkit set` can read the replacement
  screen without sending the input twice.

- A duplicate native view key in a replacement screen could cause
  `rnkit dev` to restart the app and lose an editing session. It now reports
  the key and keeps the current screen available for input.

- `rnkit ota pack` signs an update with the format of the kit that the app
  locked, and not with the one of the installed tool. The two can be
  different releases, and every app would have refused such an update.

- An update over the air is no longer lost when the app is closed early.
  Before, closing the app within ten seconds of any launch threw the
  update away for good, even one that had been in use for weeks. Now
  only a new update is on trial, it gets a second launch before it is
  rejected, and an update that was confirmed once stays.

- An Android app without the internet permission no longer ends when it
  shows an image from the network. The image fails to load, and the log
  names the line for Cargo.toml.
- Hot reload takes an app that uses `task`, `sleep`, `resource`,
  `async_action`, `latest` or `compute`. Such an app did not build for it,
  and every save built the native app again.
- Hot reload takes a screen that reads very much data as it opens. A list of
  100,000 rows went over the limit of the interpreter: the terminal said
  "Updated" and the app stayed on the old screen. The limit is thirty times
  higher, a loop without end still stops within about a second, and the
  message says what to look for.
- A new desktop app opens in a window of 960 by 640. On a Mac it opened at 400
  by 286, with the button of its first screen outside.

## 0.1.3 - 2026-12-19

### Changed

- A release no longer publishes all 55 packages. Each package names the others
  by a range (`0.1.3` and later of `0.1`) and not by one exact version, and
  `rust-native-kit` names the version of every package that it was tested
  with as the lowest one that fits. An app still names only `rust-native-kit`.
- `rnkit` works with an app whose kit starts with the same numbers, `0.1` now
  and the first number alone from `1.0` on. Before, both had to be the same
  release.
- `rnkit upgrade` writes an exact version only for the packages that every
  release publishes.

## 0.1.2 - 2026-12-19

### Fixed

- `rnkit dev` after `rnkit upgrade`: an app that had used hot reload could not
  build it again after moving to a new release, because Cargo chose the hot
  reload packages from an index it had cached before that release. The lock
  file of an app now holds every package of the kit that `rnkit` can turn on,
  so an upgrade moves them together. This also covers the canvas, updates over
  the air, the Swift SDK and the Android libraries.
  The lock file of a new app lists about 50 more packages for it. A build
  compiles the same ones as before.

## 0.1.1 - 2026-12-19

### Fixed

- Windows: the pages of a tab scaffold fill the window, so the tab bar sits at
  the bottom instead of right below the content.
- Windows: content shorter than its scroll view starts at the top instead of
  the middle.
- Hot reload and over-the-air updates: an input that no view takes, such as a
  late event of a covered screen, is no longer reported as
  `Input failed: invalid command batch`. An update is not given up for it.
- `rnkit api` and the assistant tools know `asset!`. The packaged index of
  0.1.0 was made before it.

## 0.1.0 - 2026-12-18

The first public release.

### Apps

- Write an app once in Rust and run it on iOS, Android, macOS, Windows and the
  web. Each platform shows its own controls: `UIButton` and `UISwitch` on
  iPhone, Android views, AppKit on the Mac, WinUI on Windows and HTML elements
  in the browser.
- Views: `text`, `button` (text, an icon or any view inside), `image`, `icon`,
  `text_field`, `text_area`, `switch`, `checkbox`, `radio`, `select`,
  `slider`, `progress`, `date_picker`, `time_picker`, lists for 100,000 rows,
  scroll views, drawing with `canvas`, dialogs, sheets and toasts.
- Layout with `col!`, `row!` and stacks, with gaps, padding, alignment,
  borders, corner radius, shadows and themes for light and dark mode.
- State with `state`, `derived` and `effect`. A change updates only the
  properties that read it.
- Navigation with screens, tabs, a stack with native back gestures, deep links
  and extra windows on the desktop.
- Animation with `animate` and timelines, and gestures such as tap, drag,
  pinch, rotation and swipe.
- Images from the app bundle and from the network, with a shared cache.
  Library packages can ship their own images with `asset!`. Apps that depend
  on them bundle the files by themselves.
- Permissions for camera, location, photos and more, declared once in
  Cargo.toml for every platform.
- The whole platform SDK from Rust: generated bindings for Apple, Android,
  Windows and web APIs, and any native view inside a screen.
- Native packages: a Rust package can carry Swift, Kotlin, C# or JavaScript
  sources that the build adds to the app.

### Tools

- `rnkit init` creates a working app with two tabs, an icon, tests and hosts
  for every platform.
- `rnkit dev` runs the app and follows every save. Colors, text and sizes
  change without compiling. Code changes apply in about a second on the web and
  keep the open screen, scroll position and simple state.
- DevTools: press `d` in `rnkit dev` to pick a view on the live screen, see
  its size, colors, state and line of code, press buttons from the panel and
  leave notes for an AI assistant.
- Help for AI assistants: new apps include `AGENTS.md`, `CLAUDE.md` and MCP
  settings. `rnkit look`, `press`, `type`, `set`, `logs` and `notes` let an
  assistant see the running app, use it and check its work. `rnkit ai` adds
  the same to an existing app.
- `rnkit build` makes release builds: an iOS app, an APK or app bundle, a Mac
  app, an MSIX or portable ZIP for Windows and a static web site.
- Over-the-air updates: send a signed fix to a released app from your own
  server.
- `rnkit test` runs one UI scenario written in Rust against the real app on
  every platform.
- `rnkit doctor` shows which platform tools are missing.

### Documentation

- Guides, a tutorial and the API reference at
  <https://rust-native-kit.github.io/rust-native-kit/>, with `llms.txt` for AI
  assistants.

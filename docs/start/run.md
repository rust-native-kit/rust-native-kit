# Run and edit an app

Choose a device, keep the app running while you edit, and see what a save can change in place.

```sh
rnkit dev ios
rnkit devices ios
rnkit devices android --json
rnkit run ios --device "iPhone 17 Pro" --locked
rnkit run android --device emulator-5554 --locked
rnkit dev macos --locked
rnkit dev windows --watch ../shared
rnkit dev web --port 0 --no-open
rnkit test --filter changing_pages
rnkit test --target web --locked
# With Playwright and Chromium installed
rnkit test reader_pages web --locked --json
```

Every command works from any folder inside the app.

## Keys while `rnkit dev` runs

Saving a file reloads the app. These keys do the rest.

| Key | What it does |
| --- | --- |
| `r` | Builds the source again and reloads the app, keeping its state |
| `R` | Builds the native app again and starts it with fresh state |
| `d` | Opens [DevTools](../devtools.md) for this app |
| `h` | Shows the keys |
| `q` | Stops the session |

If the new code panics while it starts, the app keeps the last working screen. Fix the code and save again.

## Print from the app

`println!`, `eprintln!`, `dbg!` and panic messages appear in the same terminal on every platform, marked with `app |`. On the web, so do `console.log` and browser errors.

```text
app | count is 2
app | panicked at src/app.rs:15:85:
app | index out of bounds: the len is 0 but the index is 2
```

On a real iPhone the output needs the live connection that `rnkit dev` opens over USB or Wi-Fi. A release build prints nothing there.

## Choose a device

`rnkit devices` lists the phones, simulators and emulators that are ready. An emulator that runs without a window is marked. Only one session can use a device at a time. A new one takes the device over, and the older one ends by itself.

In an interactive terminal, `rnkit dev ios` and `rnkit run ios` list paired iPhones, iPads and available simulators. Type a model, OS version or ID prefix to filter and press Enter to select. A real device needs Xcode pairing, Developer Mode and an Apple Development certificate. `rnkit doctor ios` checks all three. If no signing profile covers the app, the CLI offers to create one through Xcode. This registers the app and the device with your Apple account. With several teams, set `team` under [`[package.metadata.rnkit.ios]`](settings.md). The CLI signs a temporary copy. The iOS device service supports USB and Xcode-paired wireless devices.

On Android, select an authorized adb device, running emulator or installed AVD. The CLI starts a stopped AVD when selected. Wireless devices must already be paired and visible to adb. Run `rnkit devices ios` or `rnkit devices android` to see the selection IDs. Pass `--device ID` for unattended operation. A running session stays pinned to the selected device. UI tests use booted simulators and authorized adb devices.

`rnkit test` runs Cargo tests in the app workspace. An explicit target adds a host build after the tests. Give a [UI scenario](../testing.md) by name to launch the built app and verify its behavior. The starter's `reader_pages` scenario has 30 steps across all five targets. It checks the page text and both button states through the host's accessibility or browser driver.

For a [visual regression test](../testing.md#compare-rendered-pixels), add
`app.element("note.title").expect_snapshot("title")` after a stable assertion
and select a profile with `--snapshots`. The first run saves review images
and reports missing references. A repeat run compares the pixels to the
reviewed images. The [layout sample](../../scripts/layout/README.md) includes both
distance checks and cropped comparisons.

`rnkit dev` watches the app source, resources, manifest, lockfile and selected host. Add `--watch PATH` for a local dependency. To try an in-place update, advance the reader twice, then edit just the title in `button("Next page")` in `src/screens/reader.rs`. Keep the test assertions unchanged for this experiment. The button should keep its identity and the reader should stay on page 3.

- Direct literal labels on `text`, `button` and `pressable`, RGB paint, radius, elevation, label font size and uniform row/column spacing and padding can change in place inside `#[screen]` and `#[component]`. This path supports direct constructors and the built-in container macros. A closure or constant used as the value stays under the control of Rust.
- `Patched` sends typed property changes to the mounted guest. `Updated` replaces a guest after recompiling an action, helper or view structure. Both preserve the running host. Native host, dependency and asset changes can trigger a full rebuild. Fix a compiler error and save again to resume.
- Each property change carries a build ID, source coordinates, original values, typed replacements and an increasing sequence. A new browser tab receives the current guest and its latest snapshot. The native CLI timer includes compilation and the host receipt. Browser publishing completes before the browser applies the change. Neither timer measures the time until a frame reaches the display.
- For small non-sensitive values, opt in with `let page = rust_native::dev::state("reader.page", 1, || 1_u32);`. The old app reads the value after the new build succeeds. The new app restores it once when the key, Rust type and version match. Use a stable, unique key for each mounted instance. Increment the version when the meaning changes. The value must round-trip through `Display` and `FromStr`. Duplicate, missing, unparseable and incompatible entries start with the initializer. A key may use 160 bytes, a value 8 KiB and the complete encoded handoff 64 KiB. Never include credentials or personal data. Native hosts use temporary files or app caches. Each web tab uses its own session storage.
- A save rechecks the changed Rust files and any previously unresolved edits. The native host acknowledges a patch with the number of changed mounted slots, including reversions. This acknowledgment precedes the system compositor.
- Only the developer command enables the `live` feature. The release entry points exclude live registration. `rnkit run` and `rnkit build` use the regular host without a watcher. The application keeps ownership of its native source files.

To exercise the generated web reader locally, install the Playwright setup in the [browser workflow](../../.github/workflows/ci.yml) and run `NODE_PATH="$PWD/target/browser-tests/node_modules" RNKIT_CHECK_BROWSER=1 sh tools/rnkit/check-build.sh web` from the kit root.

## Preview structural changes

Install the `wasm32-unknown-unknown` Rust target. Run `rnkit dev ios`, `rnkit dev android`, `rnkit dev macos`, `rnkit dev windows` or `rnkit dev web`. After `VM ready`, try editing a callback, adding a button or rearranging the layout. The CLI reports native fallback when the app requires a different host. Use [the device guide](../sdk.md#choose-a-development-device) to select a phone.

Compatible guest swaps can retain a selected tab, detail route, supported screen arguments and uniquely identified scroll offsets. Native focus, arbitrary objects, typed result routes and ambiguous scroll views can reset. Test the intended state handoff on the target platform.

The bridge handles styled content, pressables, packaged images, window metrics, text editing, levels, scrolling, navigation and a subset of list operations. See [state identity, build requirements and limits](../../vm/README.md#local-macos-preview).

## Inspect an app and trace updates

Keep `rnkit dev` running, open the app, and use another terminal in the same project.

```sh
rnkit devtools --target web
rnkit inspect --target web tree
rnkit inspect --target web start
# Press a button in the app.
rnkit inspect --target web stop
rnkit inspect --target web trace
```

Use the same target as the app. The local panel shows mounted instances, native controls, Rust source locations, subscriptions and a bounded recording. Look for repeated work, merged writes and skipped updates. An editor can use `rnkit inspect rpc` and an MCP client can use `rnkit mcp` with the same `--target`. Read the [DevTools guide](../devtools.md) for access, privacy, limitations and examples.

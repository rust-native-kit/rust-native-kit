# DevTools

See the running app, find the code behind each view and hand changes to an AI assistant.

Press `d` in the terminal of `rnkit dev`. From another terminal, run `rnkit devtools` in the same app. DevTools opens in a browser and follows the app on every platform, a real phone included.

## Pick a view

Move over the picture of the app and click. A frame shows the size of the view and the distance to what surrounds it. Padding is green and gaps are purple. Double-click to zoom in, and press `0` to see the whole screen again.

The right side shows:

- **Size and padding** as a box.
- **Look**: colors, corners, border, font. Click a color to copy it as Rust.
- **State it follows**. Point at a name to see every view that follows the same state.
- **Code**: the line that made the view.
- **Press** runs the action of a button in the app.

The left side lists what is on the screen. Rows and columns that only hold one view stay hidden until you turn on **Show layout wrappers**.

## Network

Open **Network** to follow [RNKit clients](./guide/networking.md). Each
row represents a completed HTTP attempt, a socket event, a gRPC message
or a completed call. Rows from one stream share a call ID. Select a
protocol, show only issues, or pause the view while comparing requests.
Resume catches up with the process buffer. **Clear view** clears this
panel's rows. It leaves the application and other inspectors alone.

The host records at most 256 events. Byte counts describe payload bytes
observed by the client. A timeout, cancellation or failed status can have
zero bytes. Monitor individual attempts to diagnose repeated reads after
navigation. The label is a constant operation name. Keep personal data
out of it. The recorder excludes URLs, headers, credentials, bodies and
free-form error details. It has no access to calls made outside these
clients. Builds without debug assertions disable recording.

The same events are available through `rnkit inspect --target web network
--json` or the `rnkit_network` MCP tool. The tool returns at most the
latest 32 events.

## Replay a press

Press something in the app. It appears under **Recent presses**. Click it to see the screen before and after, with a flash on each view that changed, and to read how many properties were updated and how many views were made again.

## See the layers

Press `L` to spread the screen apart. Drag to turn it. This shows what lies on top of what.

## Give it to an AI

Pick a view, write what should change and press Enter. A number marks the place. Add as many notes as you like. **Copy for AI** copies them with the place in the code, the current values and the state behind each view.

An assistant that is [connected to the app](start/ai.md) reads the notes by itself. Tell it "see my notes".

## Keys

| Key | What it does |
| --- | --- |
| Arrow keys | Move through the list |
| `Esc` | Select what surrounds the view |
| `F` | Zoom to the view |
| `0` | Show the whole screen |
| `L`, `V` | Layers, and back to the screen |
| `N` | Write a note |
| `/` | Find a view |

## Read the raw data

```sh
rnkit inspect --target web session --json
rnkit inspect --target web windows
rnkit inspect --target web tree
rnkit inspect --target web start --duration-ms 15000 --capacity 4096
# Interact with the app.
rnkit inspect --target web stop
rnkit inspect --target web trace --json
rnkit inspect --target web network --json
```

For one instance, use the run, window and view IDs from the current session.

```sh
rnkit inspect --target web view --run "$RUN" --window "$WINDOW" --view "$VIEW"
rnkit inspect --target web dependencies --run "$RUN" --window "$WINDOW" --view "$VIEW"
```

Only one recording can be active per runtime. The normal limits are 2,048 events and 15 seconds. The upper limits are 8,192 events and 60 seconds. The oldest events are evicted first. `dropped` counts all events evicted from the recording. A nonempty `gap` counts those lost since the requested cursor. A new recording clears the previous one.

### Trace a screen during reconnection

Record the scroll container, focused field and a nearby button with
`rnkit look`. Interrupt the test server while leaving this screen open.
Follow the connection attempts in Network. Restore the server, then
compare the same controls in the same run. A new container ID can explain
a lost scroll position. Check which input to `switch_view` changed before
replacing a whole page in response to a status update.

In the hot reload VM, the screen trace clock currently reports zero.
Use event sequence numbers and counts to check creation and removal.
Stop a running profile explicitly with `rnkit inspect stop`. Measure
screen latency in a native build. Network durations use the client
host's clock and are independent of this screen trace.

## Editor integration

Start `rnkit inspect rpc --target web` from the project and exchange UTF-8 [JSON-RPC 2.0](https://www.jsonrpc.org/specification) requests over standard I/O. Use one object per line with a string or unsigned integer ID and named parameters. The bridge serves individual requests in order. It ignores notifications and does not support batches. Limit a diagnostic request to 8 KiB and its response to 512 KiB.

```json
{"jsonrpc":"2.0","id":1,"method":"session.open","params":{}}
```

Use the returned `result.run` on all further calls. Protocol version 3 has these methods.

| Method | Required parameters | Optional parameters |
| --- | --- | --- |
| `session.open` | none | none |
| `window.list` | run | after, limit |
| `tree.snapshot` | run, window | after, limit, revision |
| `view.inspect` | run, window, view | none |
| `state.dependencies` | run, window, view | none |
| `profile.start` | run | duration_ms, capacity |
| `profile.stop` | run | none |
| `trace.since` | run | after, limit |
| `network.since` | run | after, limit |
| `screen.read` | run, window | after, limit, revision |
| `screen.image` | run, window | none |
| `input.press` | run, window, view | none |
| `input.edit` | run, window, view, text | none |
| `input.adjust` | run, window, view, value | none |

Use a page size of 1–128. Pass a non-null `next` as the next page's `after`. For a tree, also pass the revision from the first response. Discard partial pages on `STALE_SNAPSHOT`. Refresh the relevant window or instance on `STALE_VIEW` or `STALE_WINDOW`. On `STALE_RUN`, start again with `session.open`. A dependency report includes totals and up to 128 bindings and 512 edges. Check totals before concluding that all reads have been listed. `screen.image` can answer `IMAGE_PENDING` while a platform still draws. Ask again after a moment. Windows answers `IMAGE_UNSUPPORTED`. See the [wire types](../crates/rnkit-inspect-protocol/src/lib.rs) and [client test](../tools/rnkit/check-stdio.cjs).

For `network.since`, read `result.page.events`. Use `result.page.next` as
`after` while there are more pages, and then use `result.page.cursor` for
the next poll. `dropped` counts events evicted from the bounded buffer.
Restart from zero on a new run. The network buffer is independent of the
profiler and needs no `profile.start` call.

## Local access

DevTools and the web preview listen on this computer only. The [paired iPhone transport](sdk.md#choose-a-development-device) uses the private developer tunnel. The address holds a key for one session, so do not share it, and do not open the port through a public tunnel.

DevTools, `rnkit look` and the AI tools show what the app shows: texts, pictures, and text that you typed into a field. Use test data while you share your screen or let an assistant read the app. `rnkit build` and `rnkit run` leave all of this out.

## Reproduce the runtime measurement

From the framework checkout, use the same optimizer and assertions for the two instrumented comparisons.

```sh
cargo run --release --locked -p rust-native-kit --example inspection_cost
CARGO_PROFILE_RELEASE_DEBUG_ASSERTIONS=true cargo run --release --locked -p rust-native-kit --example inspection_cost
CARGO_PROFILE_RELEASE_DEBUG_ASSERTIONS=true cargo run --release --locked -p rust-native-kit --example inspection_cost --features live
```

The [benchmark](../crates/rust-native-kit/examples/inspection_cost.rs) uses a sink renderer, two state writes per press, a single label and the same mounted tree. It reports the median and p95 across batches of 1,000 presses with the recorder idle, running and stopped. These numbers exclude transport, UI layout and drawing.

## Understand a native rebuild

A private named import such as `use rust_native::fit_box;` can stay in a
screen update when only screen and component builders use it. Shared helpers,
re-exports, wildcard imports, possible trait resolution and modules with
unresolved child dependencies are conservative inputs to the native key.
The CLI collects nearby saves before rebuilding and names the changed
declaration and line when it can. Screen updates retain the process.
A native launch starts a new process. On a missing local guest receipt,
bring the app forward and press `r` to send a full guest or `R` to restart.

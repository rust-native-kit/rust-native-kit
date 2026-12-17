# Inspect a running app

In a generated project, start `rnkit dev web`, open the app, then run `rnkit devtools --target web` in a second terminal in the same directory. Replace `web` with `macos`, `ios`, `android` or `windows` to inspect a native host. The inspector UI runs in a local browser for each target.

For a macOS VM session, wait for `VM ready` and run `rnkit inspect --target macos windows` from the same app. The process ID printed by the CLI stays the same during a successful guest swap. Refresh the tree after a structural edit. The inspector sees host controls, but guest-side bindings and subscriptions may be absent.

## Follow a change

1. Pick the reader's text node in the tree. Check its component, the native class, the declaration and the state read by its text binding. Two instances of the same component have separate IDs.
2. Start a recording. Move to the next page in the app, then stop the recording.
3. Follow the input and writes to the scheduled bindings. A second write can reuse a scheduled calculation. An unchanged result can skip the renderer call. Compare the counters with the number of controls created and removed.
4. Copy the location to find the declaration in the app. Refresh the tree if the app has mounted another screen. A rebuild gives you a new run ID, even if a small piece of state was restored.

A component can also own `effect` and `derived` bindings. Select the component to see them. A derived binding has an `output` state ID. Match it against a control’s reads to follow an update through the shared calculation. Model computations belong to the window root and can outlive the first component that asked for them.

A source location refers to the compiled source. Some helpers, external packages and native children have no location in the local project. A component can own multiple native children. `parent` describes the logical hierarchy, `control_parent` the host hierarchy. State identifiers are opaque strings. Live-editable literals may contribute development-only bindings.

The trace measures work inside the Rust UI runtime. Its **apply** event records a property handed to a renderer. OS layout, display presentation and input-to-photon latency require platform instrumentation. Action IDs link synchronous work within a handled input. A later asynchronous update can have no action ID.

## Use the CLI

```sh
rnkit inspect --target web session --json
rnkit inspect --target web windows
rnkit inspect --target web tree
rnkit inspect --target web start --duration-ms 15000 --capacity 4096
# Interact with the app.
rnkit inspect --target web stop
rnkit inspect --target web trace --json
```

For one instance, use the run, window and view IDs from the current session.

```sh
rnkit inspect --target web view --run "$RUN" --window "$WINDOW" --view "$VIEW"
rnkit inspect --target web dependencies --run "$RUN" --window "$WINDOW" --view "$VIEW"
```

Only one recording can be active per runtime. The normal limits are 2,048 events and 15 seconds. The upper limits are 8,192 events and 60 seconds. The oldest events are evicted first. `dropped` counts all events evicted from the recording. A nonempty `gap` counts those lost since the requested cursor. A new recording clears the previous one.

## Editor integration

Start `rnkit inspect rpc --target web` from the project and exchange UTF-8 [JSON-RPC 2.0](https://www.jsonrpc.org/specification) requests over standard I/O. Use one object per line with a string or unsigned integer ID and named parameters. The bridge serves individual requests in order. It ignores notifications and does not support batches. Limit a diagnostic request to 8 KiB and its response to 512 KiB.

```json
{"jsonrpc":"2.0","id":1,"method":"session.open","params":{}}
```

Use the returned `result.run` on all further calls. Protocol version 1 exposes these methods.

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

Use a page size of 1–128. Pass a non-null `next` as the next page's `after`. For a tree, also pass the revision from the first response. Discard partial pages on `STALE_SNAPSHOT`. Refresh the relevant window or instance on `STALE_VIEW` or `STALE_WINDOW`. On `STALE_RUN`, start again with `session.open`. A dependency report includes totals and up to 128 bindings and 512 edges. Check totals before concluding that all reads have been listed. See the [wire types](../crates/rnkit-inspect-protocol/src/lib.rs) and [client test](../tools/rnkit-cli/check-stdio.cjs).

## AI integration

Configure an [MCP stdio client](https://modelcontextprotocol.io/specification/2026-07-28/basic/transports/stdio) to launch `rnkit` with arguments `["mcp", "--target", "web"]` in the project directory. The [tool list](../tools/rnkit-cli/src/stdio/tools.rs) contains eight read-only calls. Two work even when the app is closed.

- `rnkit_context` returns selected targets, the SDK versions in Cargo.lock and relative project paths. The host listing is restricted to the configured platform.
- `rnkit_api` accepts a `query`, an optional `scope` of `common` or `native`, and bounded `limit` and `offset` values. Pass `simulator: true` for iOS native tables. A native search needs the installed SDK tables. Both calls use the project and target chosen when starting the server. Neither accepts arbitrary paths.

Inspect `lock.status` before using suggestions. The local tools read the current lock on each call without executing Cargo. The values `matching`, `mismatch` and `multiple` compare the locked versions of `rust-native-kit` with the CLI package version. A missing lock or dependency is `unknown`. If a lock is unreadable, context fails and API discovery can still report `unreadable` for a recognized app. Outside an app the API response omits `lock`. A matching version cannot verify a local checkout's contents.

A search with zero hits may include `suggestions`. Each candidate refers to an indexed declaration. Query its name to obtain the signature, feature requirements and platform details before using it. SDK hints still have unverified runtime status.

Start the app with `rnkit dev` for the remaining six calls.

- Start with `rnkit_session`, `rnkit_windows`, then `rnkit_tree`.
- Select an instance with `rnkit_view` and follow `rnkit_dependencies`.
- Read an existing recording with `rnkit_trace`. The developer controls recording in DevTools or the CLI.

The bridge supports the [2026-07-28 protocol](https://modelcontextprotocol.io/specification/2026-07-28/basic/versioning) and [initialization](https://modelcontextprotocol.io/specification/2025-11-25/basic/lifecycle) for the 2025-11-25, 2025-06-18 and 2025-03-26 versions. It exposes no build commands, arbitrary file reads, input injection or evaluation of source code.

## Local access

The inspector and web preview bind to loopback. The optional [paired iPhone transport](sdk.md#choose-a-development-device) uses the private developer tunnel. Keep the local `target/rnkit/<target>/inspector.session` file and the temporary DevTools URL private. Stop both commands when finished. Do not expose either port through a public tunnel. Only connect tools you trust. Component names, relative source locations, native class names, timings and activity can still reveal project details.

The diagnostic protocol omits input values, label text, keystrokes, state values, list keys, raw pointers and screenshots. Live editing and opt-in state restoration have separate data paths. Use only non-sensitive values in `dev::state`. Regular `rnkit build` and `rnkit run` do not start an inspector. Restart the development session if a device disconnects or the development host no longer answers.

## Reproduce the runtime measurement

From the framework checkout, use the same optimizer and assertions for the two instrumented comparisons.

```sh
cargo run --release --locked -p rust-native-kit --example inspection_cost
CARGO_PROFILE_RELEASE_DEBUG_ASSERTIONS=true cargo run --release --locked -p rust-native-kit --example inspection_cost
CARGO_PROFILE_RELEASE_DEBUG_ASSERTIONS=true cargo run --release --locked -p rust-native-kit --example inspection_cost --features live
```

The [benchmark](../crates/rust-native-kit/examples/inspection_cost.rs) uses a sink renderer, two state writes per press, a single label and the same mounted tree. It reports the median and p95 across batches of 1,000 presses with the recorder idle, running and stopped. These numbers exclude transport, UI layout and drawing.

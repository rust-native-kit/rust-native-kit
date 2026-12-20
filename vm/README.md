# RNKit VM

This experimental workspace compiles a subset of WebAssembly into register instructions for a portable interpreter. It has a separate lockfile. The CLI uses the compiler, and development hosts use the interpreter. Release hosts can opt into signed updates. The VM library forbids unsafe Rust and generates no executable machine code.

## Embedded preview

Run `rnkit dev ios`, `rnkit dev android`, `rnkit dev macos`, `rnkit dev windows` or `rnkit dev web` with the Rust target `wasm32-unknown-unknown` installed. The CLI compiles the guest on the development machine. A supported property edit skips guest compilation. Structural edits and event handlers replace a whole guest in the running host. A full build is still required to change the host, packaged resources or dependencies. See [device selection and transport](../docs/sdk.md#choose-a-development-device) and [opt-in signed updates](../docs/ota.md).

For source-only edits, the CLI can use Cargo's recorded app settings to
compile `src/lib.rs` and the VM entry points in one Rust compiler invocation.
The temporary crate includes the original files and uses the app's crate
name, features and dependency paths. Only the output capture helper needs
the compiler's internal output API. The project files stay untouched.

The CLI keeps the separate build for crate-level attributes, inner docs,
custom library roots and unavailable link inputs. If the combined call
fails, the regular calls produce diagnostics. A build script or stale
compiler inputs can still require Cargo. The optimization only applies
to development previews. Set `RNKIT_TRACE_WATCH=1` and look for
`(app and guest)` in the compiler timings to see when it ran.

## Local macOS preview

Build the CLI in the kit checkout with `cargo build --locked -p rnkit`. On a Mac with Xcode and a graphical login, use the following commands from the kit root.

```sh
rustup target add wasm32-unknown-unknown
target/debug/rnkit init /tmp/rnkit-reader --targets macos --kit-path "$PWD"
target/debug/rnkit dev macos --manifest-path /tmp/rnkit-reader/Cargo.toml
```

The macOS app runs the generated AppKit host with the same embedded guest protocol as the other targets. The CLI builds the wrapper under `target/rnkit/vm` from the app library and calls `app()`. It uses a local SDK and a separate lockfile seeded from the project. Workspace profiles and patches can differ. The guest excludes browser bindings and native task APIs.

Once the terminal reports `VM ready`, run `rnkit inspect --target macos windows` or `rnkit devtools --target macos` in another terminal from the application directory. Check the process ID across structural edits. A syntax error keeps the last working screen. Fix it and save to continue.

- The guest supports styled layout, images, keyboard input, buttons with content, scroll, levels, tab and navigation events, and a bounded list adapter. Compatible changes can restore tabs, supported stack routes and unambiguous scroll offsets. Native focus, selection and unsupported route arguments can reset.
- Use a full native run to test platform-only code, arbitrary native callbacks, custom entry points and URL delivery. Locked builds skip guest compilation. Inspector data describes the mounted host controls. A guest's internal Rust subscriptions may be absent.
- A unique `state()` storing a number, `bool`, `char`, `String` or one `Option` around these can resume at the same initializer path, source location and type. For values implementing `Display` and `FromStr` that move between lines use `rust_native::dev::state("reader.page", 1, || 1_u32)`. Use a unique key per instance and change the version when the meaning changes. Repeated source sites, incompatible values and excess state can reset.
- Only local trusted code is supported. The in-memory state handoff is capped at 256 KiB and guest modules at 16 MiB. Live tasks, native references and entire heaps never migrate. No network, OTA service or production interpreter is installed by this mode.

After building the CLI, run `python3 vm/check-dev.py` from the kit root. It creates a temporary project, saves edits, checks the host PID and error recovery, then exercises the exact generated modules with native AppKit button actions. The check opens a temporary preview window. An optional argument selects a different CLI binary.

Run `python3 vm/check-api.py` to check API and state changes in a temporary macOS window. It presses a button, edits its handler, then changes a shared helper, a host-only module and an `#[api]` function. The first edit keeps the process, both counters and a selected reply in an `Option<String>`. Automatic rebuilds only restore the explicitly named counter. Each new screen also reads both clocks.

Run `python3 vm/check-native-view.py` on macOS to exercise a real AppKit switch.
The test inserts a sibling, changes the handler and presses both the old and
new switches. It checks the retained session and the state of the control,
then changes the factory version and checks the restart.

Run `python3 vm/check-native-view.py --ota` on macOS for a headless check
with disposable signing keys. One host built with the OTA feature receives
two signed updates. The new button works with the existing switch. The
second update requires a new switch version and fails before mounting.
The test uses the in-memory renderer and does not upload either update.

Run `python3 vm/check-native-view.py --gpu` in a macOS graphical session.
Add `--simulator <UDID>` to use a booted iOS simulator with Metal support.
Choose a simulator with no other development session. This installs a
temporary app on the simulator and removes it after the check.

The [drawing pad](fixtures/gpu/metal.rs) starts with a 320 × 192 Metal
drawable. The check draws two strokes, zooms, pans and undoes a stroke.
It tries a duplicate key, verifies that the old editor still takes input,
then adds a toolbar button. The same view and Metal surface must still
present the same pixels with one mount and zero cleanups. The test compares
the complete readback, exercises redo and undo, and switches documents
under the same view key. The new document must get a fresh view.

The check then sends a four-point stroke across two structural edits.
On macOS it delivers mouse events to the attached AppKit recognizer. On
iOS it injects pen samples into the same Rust handler used for UIKit input.
Only the latest edit should mount, after the stroke ends. Cancellation must
also release a waiting edit and discard only the unfinished stroke. Finally
the pad fills the window width. The test changes the window size on macOS or
requests a scene rotation on iOS, then checks the actual drawable pixels and
undo history again. Only the test waits for GPU readback on the UI thread.

Run `python3 vm/check-native-view.py --gpu --emulator emulator-5554` with
`adb` on PATH and the serial of a booted arm64 Android emulator. The check
installs a temporary app and uninstalls it when finished. It dispatches
synthetic Android motion events to a [TextureView](fixtures/native/android.rs),
checks that the canvas reports hardware acceleration, then samples the
background and center pixels of the displayed bitmap. It recreates the test
Activity and checks the restored pixels again. An emulator can use a software
graphics driver. Run on hardware separately for device performance.

Run `python3 vm/check-native-view.py --map` in a macOS graphical session.
The [MapKit fixture](fixtures/native/map.rs) changes the region and adds a
pin through MapKit. It reads back the center, longitude span and pin
coordinates. The test uses fixed locations and does not check downloaded tiles.

Both checks hold a reload during an interaction, keep the view when adding
a control, reject a duplicate key and switch documents. The new toolbar
button changes a property of the retained map. Recreating an Android Activity
must restore the document in a fresh view. Both checks also verify
cancellation, process identity and one cleanup per retired mount. The cleanup
count starts at the first inspection of the running guest.

Run `python3 vm/check-native-view.py --gpu --ota` on macOS to exercise the
same pad in an offscreen AppKit window. The first signed update changes
the button and doubles the brush width. Pressing the new button must draw
768 pixels. A second signed update requires an unregistered version of the
pad and must fail before mounting. The host is built once. Each update
starts a new process, so the check makes no assumption about surviving
editor state across an OTA restart. Both updates stay on this Mac.

Run `python3 vm/check-native-view.py --store-build` on macOS to build
an OTA-enabled release and check its linked registry. Add `ios` after
`--store-build` to check the executable in an unsigned iOS device bundle.
The test requires both the unused API and the factory to survive the
final link. It signs a screen edit, checks it against two release records,
then changes a shared helper and a view version. Each incompatible edit
must fail before the CLI reads the signing seed or writes a candidate.
All files stay local.

## Measure a save in a macOS window

In a graphical session, run `cargo build --release --locked -p rnkit` and
`python3 vm/check-reload-frames.py --rounds 10 --out frames.json`. Each
round changes a background color, then adds or removes a button while
changing the color again. The script checks that the first save uses a
property patch and the second replaces the guest in the same process.
Add `--require-combined` to check that every structural edit, including
the first one in the fresh project, uses a single combined compiler call.

The [test app](fixtures/frames/lib.rs) uses ordinary controls. Its only
`#[api]` starts a test-only worker that samples two points in the app's own
window. It saves timestamps and color categories. No images are stored.
Keep the test window visible at its original size. The probe uses the
deprecated Core Graphics window capture API and requires a macOS version
that still provides it.

- `first_ms` measures from the start of the source write until the first
  sample with both the expected new color and a green reference point.
- `watch_ms` and `ack_ms` measure until the CLI reports the file event and
  update, respectively. The guest compilation, translation and delivery
  durations are parts of the update.
- `compiler` lists the timed Rust compiler calls for a direct build. Each
  entry reports the crate name, milliseconds and whether the app and VM
  entry points compiled together. The total `guest_ms` includes build
  preparation and can also cover a Cargo build.
- `unexpected` records unexpected colors or missing samples. The test fails
  on these observations. A flash shorter than a sampling gap can go
  undetected. Check `max_gap_ms` when interpreting the results.

Compare runs with the same fixture, machine and CLI build profile. The
worker adds capture overhead and can miss display refreshes. These timings
exclude the initial build and have no performance threshold.

## Run the checks

Run `rustup target add wasm32-unknown-unknown` once. From the kit root, run the following.

```sh
python3 vm/check.py --out reader-results.json
```

The script requires Python 3, a current stable Rust toolchain with Clippy and rustfmt, and a writable build directory. It leaves an existing report untouched. Omit `--out` for console output. The default and CI paths run functional checks only. On macOS pass `--appkit` to exercise the real NSButton and NSTextField controls in a local AppKit session. The macOS CI job includes this check.

1. Run the workspace tests, including 66 complete files from the WebAssembly 1.0 testsuite bundled by wasm-testsuite 0.7.5. Each file runs with both lowering modes. Negative cases use the version 1 binary grammar. For valid modules the extension-enabled compiler must emit the same RNKB as the version 1 compiler. Accepted modules pass through image encoding and loading before invocation. Some malformed text is rejected by the WAST frontend. The directive count includes definitions, invalid modules and traps. Seven files are outside the current harness (data, elem, exports, globals, imports, linking and names). No full WebAssembly conformance claim is made.
   The coverage test also checks every executable instruction witness and every [module feature fixture](examples/coverage/extensions.rs) accepted by the pinned wasmi 2.0.6. A failure blocks the check. These are functional assertions without a timing gate.
2. Build the actual model and screen sources used by the CLI reader template for wasm32. A small guest facade imports the RNKit crates directly, with browser dispatch disabled. This avoids DOM and JavaScript imports.
3. Compile an image, load it in a separate process with the compiler feature disabled, open two independent readers, reconnect on page three and try a rejected and a successful replacement. Check that callbacks from other windows and previous attachments cannot change the page.
4. Compare all bytes of 27 command batches, including disabled buttons, an invalid view ID and both page boundaries. A wrong result fails the check.
5. With `--appkit`, mount the full VM screen, navigate to page three, rebuild the native controls, continue to page twelve and return to page one. The [fixture adapter](src/bin/host/controls.rs) validates a complete batch before applying it. It supports plain stacks, text, buttons and changes to titles and enabled flags. Other commands are rejected. A separate check mounts the hosted model twice.

## Reusing precompiled integer functions

The opt-in `hybrid` experiment runs parts of a guest using Rust code compiled
into the local test host. It leaves the SDK defaults, `rnkit dev` and signed
updates unchanged. Structural edits still require a complete guest build.
This experiment measures the execution of that guest after loading it.

From the kit root, run the replacement tests and a small arithmetic benchmark.

```sh
cargo test --locked --manifest-path vm/Cargo.toml -p rnkit-vm-hybrid
cargo run --locked --manifest-path vm/Cargo.toml --release -p rnkit-vm-hybrid --example measure
```

On a Mac with the CLI built and a graphical session, run
`python3 vm/check-dev.py --hybrid`. The check captures edits from an ordinary
preview. It then builds a separate AppKit replay host using the initial
Reader Wasm as the baseline and runs the stored generations in that host.
Only the trusted build script takes `RNKIT_HYBRID_WASM`. Each later image
contains ordinary VM instructions and data. Native bindings are local to
the module and disappear on serialization.

The compiler selects straight-line integer functions with a single result
and supported non-trapping operations. A match covers the complete register
program, frame layout, bytecode version and signatures. Direct calls split
the calculation into blocks of up to 32 instructions. The VM handles calls
and returns and reads each target from the current image, so renumbering
or redirecting a call cannot dispatch to a cached address. A changed body,
unsupported operation or missing match keeps the function in the VM. A
short instruction budget falls back to individual VM instructions.

The release benchmark alternates two instances of the same engine with and
without the precompiled table. Arithmetic timings summarize 31 batches of
100,000 calls each. The Reader check compares command bytes for 1,024
inputs per generation and the final snapshots. It reports median and p95
for the last 1,000 individual inputs, plus the cost of matching a loaded
module. Timings exclude Cargo, guest translation and native rendering.
Matched function counts describe eligibility. Block counts record execution.
Short blocks can cost more than interpreting the same operations.

## Sampling Reader input

Run `python3 vm/check-dev.py --profile` on a Mac to sample the VM while it
changes pages, commits alternating Unicode strings and scrolls between both
ends of an 80-row list. Each scenario checks the expected visible text first.
Add `--hybrid` to run the paired timings in a separate build with sampling
disabled. Those timings also cover adding and removing the Reader button.

The observer reads one atomic cursor at jittered intervals for a second per
scenario. It reports the fraction of active samples by interpreter phase
and by Wasm function, using the optional name section for Rust labels.
Linked instructions count towards the start of a group. Calls include frame
setup, inline specializations and synchronous host work. Sampling itself
adds overhead. Use these shares to choose what to investigate and the
separate timing run to measure an improvement.

The default engine caches the entry and frame layout for ordinary direct
calls when both sides fit the compact dispatch representation. It uses
existing instruction slots. Loading a replacement resolves these fields
again against its own functions. Imports, indirect calls, wide frames and
special recursion handlers retain their usual resolution paths. Both
paths charge the same fuel and check the same frame and register limits.

## Optional reader timings

Only explicit `--runs N` or `--require-faster` requests enable timing in the Python runner. Schema 2 reports functional checks. The timing reports use schema 1 and have a separate gate.

The optional timing path alternates page changes using the same IDs. Each process warms up for one batch and measures 31 batches, rotating the order of each pair. A native batch contains 128 events for full interpretation or 2,048 for the sub-microsecond native and hosted paths. The reported p50 and p95 are percentiles **of batch averages**. The summary takes the median of each statistic across processes. Values cover event handling and RNKit command encoding. They exclude transport, OS layout, rasterization and display latency.

| Case | Work performed |
| --- | --- |
| native | Original reader and RNKit runtime in native Rust |
| host-rnkit, host-wasmi | Native controls, RNKit runtime and label formatting call a guest that owns the current page, movement rules, page count and enabled flags |
| wasmi | The original screen and runtime in the reference engine |
| rnkit-plain, rnkit-optimized | The original screen and runtime in the RNKit interpreter with either lowering mode |

The hosted variant is a hand-written comparison for this screen. General code partitioning and migration of app state are open work. The guest exports a packed scalar for the model path and a bounded guest-memory slice for the full screen. A consumer has to copy or consume the bytes before another call. The example uses trusted local fixtures.

## Run the same work in browsers

Run from this directory with Node.js, Playwright and its browsers installed. Set `NODE_PATH` to the directory containing Playwright if necessary. Use the actual Cargo target directory if you override it.

```sh
cargo build --release --locked --target wasm32-unknown-unknown -p rnkit-vm-reader -p rnkit-vm-browser-check
for engine in chromium firefox webkit
do
  node browser/check.cjs "$engine" target/wasm32-unknown-unknown/release "$engine.json"
done
```

The browser runner also accepts installed `chrome` and `msedge` channels. It uses an intercepted, local-only page. Each engine checks the Reader lifecycle and 27 batches of commands without mounting a DOM UI. Appending a positive run count opts into the older timing mode. In that mode `browser-wasm` measures the original reader logic compiled into the browser harness. The other cases execute both interpreters compiled to Wasm and use the same guest bytes as the native runner. Each fresh page verifies 27 complete command batches. It calibrates a common batch size for each group, then times 31 batches with the browser clock. Browser startup and verification are outside the timed section. These numbers exclude DOM updates, graphics and networking.

For timing reports only, `python3 -B gate.py reader-results.json chromium.json firefox.json webkit.json` checks that all reports refer to the same guest and contain at least five runs. It recomputes p50 and p95 medians from the individual runs for both full interpretation and the hosted model. RNKit must have a strictly lower median and win a majority of the paired runs for every comparison. A tie, malformed report or failed comparison exits nonzero. Keep the reports from individual machines. Timing is sensitive to background work, especially immediately after emulator boot.

## Coverage and paired timings

From this workspace, build the Reader guest and choose an empty directory for
each fixture. Pass more local Wasm guests after the reader to include static
function-body counts. The generator does not run those additional guests.

```sh
cargo build --release --locked -p rnkit-vm-reader --target wasm32-unknown-unknown
cargo test --locked --example coverage
guest=target/wasm32-unknown-unknown/release/rnkit_vm_reader.wasm
cargo run --locked --release --example coverage -- results "$guest"
cargo run --locked --release --example operations -- results/suite.wasm > results/native.tsv
cargo run --locked --release --example startup -- "$guest" > results/startup-native.tsv
cargo build --locked --release --target wasm32-unknown-unknown -p rnkit-vm-browser-check --features operations
node browser/operations.cjs chromium results/suite.wasm target/wasm32-unknown-unknown/release/rnkit_vm_browser_check.wasm results/chromium.tsv
python3 -B compare.py results results/native.tsv results/chromium.tsv
```

- `inventory.tsv` enumerates the pinned wasmparser 0.264.0 catalogue, including experimental and legacy proposals. The generator independently validates each module with all parser features enabled, checks its decoded operator, then tries RNKit and default wasmi. One invalid typed-select arity placeholder has no valid module. An engine can reject a prerequisite feature. Acceptance of one example does not establish conformance for all types, limits, flags or combinations.
- `features.tsv` checks module acceptance separately for signatures, data and element modes, imports, initializers and memory shapes. Additional static columns in the inventory count instructions in function bodies once, including unreachable code. These counts do not measure execution frequency.
- `cases.tsv` maps fixture indices to complete functions. Probes include adapters, loop control, invocation overhead and optimized-away instructions. Some structural probes share a body. The 64-trip cases vary operands and accumulate a checksum. Use the identity functions to see the corresponding overhead. Timed growth uses zero pages. Successful growth and exceeding the declared maximum are checked separately. Before timing, the same runner checks the return bits or trap class for each of 256 inputs per case and compares memory at each case boundary against both RNKit lowering modes. The optimized path reloads an RNKB image first.
- For native cross builds, copy the release `operations` executable and identical `suite.wasm` to the target and capture standard output. The browser runner also accepts Firefox, WebKit, Chrome and Edge as described above. Every run uses 21 alternating pairs with a common batch size per case. Only compare runs from one fixture, verified by file hash. Use a unique TSV basename per environment.
- `comparison.csv` includes nearest-rank p50 and p95 of batch means in nanoseconds per function, paired wins, and the RNKit/wasmi p50 ratio. Smaller is faster. A directional verdict requires a median at least 5% shorter, at least 14 wins and no worse p95. Mixed results include timer ties and tail regressions. `matrix.csv` and `categories.csv` provide cross-environment and grouped summaries. This diagnostic rule has no statistical guarantee. The separate reader gate retains its existing criteria.
- `startup` uses a fresh module and instance inside a warm process, with an untimed rehearsal and 21 rotations. The two Wasm cases compile the same in-memory bytes. The RNKB case consumes a prebuilt image. The timer ends at the first event's return. Every encoded command batch is checked against the native reader after timing. Filesystem access, image creation, process launch, UI rendering and teardown are excluded.


A separate sensitivity sweep checks variable loop lengths, including values on both sides of a group boundary, and repeated subproblems at different recursion depths. It compares both engines with a Rust calculation before each timing. The optional `--sweep` run checks only the mixed integer loop at 75 lengths (1–32, 60–81 and 125–145). Both runs are separate from the paired 385-case report. Run in this directory.

```sh
cargo run --locked --release --example scaling > scaling.tsv
cargo run --locked --release --example scaling -- --sweep > sweep.tsv
```

## Dispatch design

The reference is the locked default wasmi 2.0.6 build. Its `build.rs` selects tail calls for optimized builds on supported CPUs and a portable loop on the default Wasm target. Its executor keeps dispatch state in handler arguments. The translator fuses operations and can account for fuel by block. Reference fuel metering is disabled by default. RNKit retains its own execution limits in every timed run.

RNKit links a verified register program once per module. It keeps the local dispatch table out of the versioned image. The table uses one step per opcode, plus temporary one-byte tags during linking. On 64-bit targets the step occupies 16 bytes. The 97,334-instruction reader in the December 2026 measurement adds about 1.49 MiB per loaded module. Instances share that allocation. The step count excludes per-function entry metadata, recognized loop plans and per-instance scratch space. The initial link increases startup cost. Measure it with the compiler-free replay.

- The [compiler](src/compile.rs) validates each module payload as it is read. It decodes each function operator once, passes it through the Wasm validator before lowering and reuses validation buffers across functions. Module and function checks still run before any program can execute.
- The compiler runs a [local optimizer](src/optimize.rs) over the lowered program. It propagates copies and constants, drops dead register writes, and remaps function entries and branch targets. Facts stop at calls, branches and real joins. A faulting expression, load or memory growth must remain observable even if its result is unused. Fuel is measured on the resulting bytecode.
- CPU handlers pass a packed continuation so LLVM can tail-call the next handler, including on Windows x86-64. Bounded chains tolerate a compiler that emits ordinary calls. Wasm runs individual opcodes in a loop and invokes grouped handlers through a table.
- The compact register path covers functions with at most 256 slots. The dispatch mapping exhaustively matches the current scalar arithmetic enum. The single-step path reports arithmetic traps. Wide functions, calls, imports and unsupported fast operations use the general executor. Frame limits use the logical size. Physical padding adds at most 255 slots per instance. A nested call that tests an argument and immediately returns a parameter can skip materializing a frame. This edge checks the same logical limits and charges for entry, test and return.
- [Opcode sequences](src/dispatch/patterns.rs) group common register operations, loads, stores, shifts and comparisons. The reader, the operation suite and the 15 compute examples all informed the fast paths. Treat them as tuning workloads. Templates describe opcode order and relative register dependencies. For example, `load8(a:1)` can consume the previous result directly when the linker verifies that its destination is the current address register. Longer distances also require that no intervening operation overwrote the source. A failed guard falls back to another template or the ordinary handler. Guest addresses and values stay in the verified program and instance. Every original position remains executable. The linker skips redundant template searches inside a group unless a branch or function enters there. Direct handlers also cover signed loads, jump tables and short bulk memory copies and fills below 64 bytes. Partial fuel and traps resume at the first unexecuted instruction. Prefer the most specific patterns before their shorter prefixes.
- [Counted loops](src/batch.rs) can execute independent iterations in groups of 8 or 64. The linker checks an unsigned induction variable, an invariant bound, register dependencies, supported integer reductions and memory effects. A register may represent a fixed store only when the entire eight-byte range is overwritten before any loads. A direct or constant-index table call requires a resolved scalar leaf with a matching signature. An instance shares a grow-on-demand scratch vector between both widths. On entry with 4 to 32 iterations left, the executor packs up to eight 8-lane temporaries in each 512-byte chunk. Longer runs use 64 lanes per temporary. Partially filled groups pad unused lanes with the final valid index. Only active values contribute to reductions and fuel. The original loop handles smaller tails, insufficient budget, aliasing and unsupported bodies. If a group faults, its writes are still private. The scalar interpreter replays it in order from the last committed iteration. This optimization does not require a Wasm SIMD extension.
- [Ordered loops](src/rolling.rs) keep a carried integer in a local variable. A countdown may hoist a proven invariant. A remainder chain preserves operand order. Both leave the last iteration to the original bytecode to materialize all observable register values and traps.
- [Recursion](src/recursion.rs) recognizes linear integer folds and evaluates them in return order after checking fuel, register and frame limits. A separate optimization can reuse repeated subproblems of one small, self-contained i32 function per top-level invocation. The 32-slot cache only records successful returns, is allocated lazily and is discarded on return or trap. A hit requires the same input and at least the original frame and register headroom. The full original fuel cost is charged. No memory operations, global access, external calls or indirect calls are eligible.
- The [data-flow pass](src/flow.rs) versions register definitions in small straight-line regions. Its 32 inputs and 96 total nodes bound the analysis. Unsupported effects, trapping arithmetic and unproven dependencies stop specialization. Plans are rebuilt at link time and never serialized into RNKB.
- [Weighted updates](src/smoothing.rs) trace one to four dependent samples through a counted loop. The linker checks the induction variable, count, scale factors and exact order of the two accumulators. Execution keeps the original f32 or f64 precision and rounding points, including a final scalar trip.
- [Binary reductions](src/recursion/tree.rs) handle a pure recursive call followed by a loop for its sibling. A neutral seed and an associative wrapping integer operation permit an explicit depth-first traversal. Every logical invocation, register window and frame still counts toward the limits. A failed proof or budget check preserves the original call.
- [Byte scans and comparisons](src/bytes.rs) operate on bounded read-only prefixes. A scan leaves the hit or last iteration to the guest, including any effectful code in the hit arm. An incomplete comparison falls back before consuming any fuel or changing registers. These rules preserve the ordering of early returns, faults and budget exhaustion.
- [Byte accumulators](src/bytes.rs) can consume a bounded prefix of digits with wrapping integer arithmetic. A loop may publish its cursor to guest memory if the cursor slot is proven disjoint from the input. The final iteration or first rejected byte remains observable to the original bytecode.
- Run `cargo test --locked --lib dispatch::validation` to check the grouped paths against the same bytecode with all grouped execution disabled. The tests exercise tile boundaries, memory, fuel, traps and logical stack limits.
- `rnkit-plain` measures the original lowering on the same dispatcher. The unit tests separately compare the linked and single-step execution of identical bytecode, including fuel and memory faults. A faster reader does not establish a speedup for arbitrary Wasm. Keep independent compute benchmarks when evaluating new handlers.

## Build and replay an artifact

Run inside this directory with the default Cargo target directory.

```sh
cargo build --release --locked -p rnkit-vm-reader --target wasm32-unknown-unknown
cargo run --release --locked --bin rnkit-vmc -- target/wasm32-unknown-unknown/release/rnkit_vm_reader.wasm reader.rnkb
cargo run --release --locked --no-default-features --example replay -- reader.rnkb
```

The compiler creates a new file and refuses to overwrite an existing one. A runtime-only consumer can depend on `rnkit-vm` with `default-features = false`. The reference interpreter and test suite are development dependencies.

## Screen lifetime

[`screen::Screen`](src/screen.rs) owns a single guest with the Reader ABI. The guest exports `run_event(i64) -> i64`. Zero opens the screen. A positive control ID delivers a press. The result packs a 32-bit memory offset in the low half and a byte length in the high half. The host validates bounds before borrowing the batch. Hosts must validate command contents for their renderer.

- Keep the attachment token with the controls that produced an event. `reconnect()` requests a full snapshot through the optional guest export and rotates the token while preserving the instance.
- `replace()` prepares another local module without imports in a fresh instance. Startup, first render and a caller-supplied validation must all succeed before the new screen takes over. A rejected candidate leaves the old screen and its callbacks usable. A successful replacement starts with fresh state.
- A trap or invalid memory descriptor during an event disables the current instance. Recover by replacing it. See [failure tests](tests/screen.rs) and the [Reader replay](examples/support/lifecycle.rs).

## Execution contract

- The compiler validates the source before lowering. `Module::compile` supports numeric scalars, nullable function references and opaque external handles, typed select, block parameters and multiple results, direct and indirect calls including tail calls, extended constant expressions, sign extension and saturating conversions. `Module::compile_v1` selects the older binary grammar for WebAssembly 1.0 inputs.
- Use `Instance::call_multi` for several return values. The scalar `call` rejects a multi-result export before execution. `Host::new_multi` lends an output buffer to the callback in signature order. Tail calls replace the current frame and consume the normal entry budget.
- Memory zero retains its 32-bit fast path. Additional memories and memory64 use checked indexed accesses. `memory_at` and `memory_at_mut` borrow one memory by index. The page budget covers all linear memories together. Active and passive data, memory.copy, memory.fill, memory.init and data.drop are supported.
- Tables use 32-bit indices and are limited to 65,536 slots across an instance. Table updates and element drops are isolated between instances. Immutable tables can still specialize indirect calls. The compiler rejects table64, shared memory, custom page sizes, SIMD, threads and GC objects.
- `Module::link_resources` accepts ordered host functions and a named resolver for owned memory buffers, tables and globals. The host must match declarations including widths, element types, limits and mutability. Each binding moves into one instance. This API does not share a live store across modules. Function references use local function indices. External references use nonzero handles managed by the host. Dynamic global references in element values are unsupported.
- A call uses overlapping register windows for parameters and results. The optimized lowering keeps local aliases until a write or join, folds integer immediates on either side of commutative operations, specializes common integer and absolute memory operations and merges tests with branches or selects inside a basic block. A typed unary export that immediately returns a parameter or zero local checks the frame and fuel before returning directly.
- A module can create independent instances. Resolve function imports by namespace and name with `link_with`, or pass ordered bindings to `link`. Both check the exact scalar signature of every import. After linking and memory initialization the optional Wasm start function runs once per instance. Inspect `has_start()` before instantiation if the host needs to forbid startup effects. Failed startup returns no instance. External callback effects cannot be undone. A typed unary export can be reused with instances of the same module. Other modules reject the handle. Keep callbacks synchronous, bounded and free of reentrant VM dispatch. Host code controls its own resource use.
- Default instance limits are 64 MiB of guest linear memory, 1,024 frames, 131,072 register slots and ten million fuel units per entry. Fuel bounds interpreter work, with extra charges for zeroing locals and bulk memory. A trap can leave guest state changed. Discard the instance after a failed patch trial.
- The local image uses the RNKB magic, exact little-endian version, payload byte length, CRC-32 and a Postcard payload. The decoder checks function boundaries, register and branch indices, switch slices, memory widths, call signatures and argument windows. Bump the version for any changes to variant order, meaning or layout. **RNKB is now at version 3.** Regenerate earlier images from the original Wasm with `rnkit-vmc`. Choose a new output path.
- Load trusted code only. CRC-32 detects accidental corruption. For distribution use the [signed update host](../docs/ota.md) with the pinned app identity and authority key. Treat signing as permission to run application code.

# Photo list comparison

These probes run the [photo screen](../src/lib.rs) against a small direct implementation in each host. They use the same 300 × 336 logical viewport, 84-unit rows, 84 × 64 thumbnails, two labels and a button. The reference is intentionally specialized to a fixed-height feed. It reuses controls and computes row positions directly. RNKit also builds its stable-key index, maintains component state and supports variable row heights. Toolbar controls provide matching layout in the reference. The probes use scripted scrolling only.

For a conversation that receives older pages during a scroll, use the separate
[moving history trial](HISTORY.md). It runs without the photo server.

## Workload

Start `python3 examples/counter/photos.py` from the workspace root. It binds only to loopback on port 18637. Run the server on the desktop being tested or forward that port to it. Each process uses a new query parameter to bypass old HTTP results. The server returns 16 small 768 × 512 PNGs with a 450 ms delay for image 0 and 60 ms for the others. Each pair of rows shares a URL. The first 36 rows exercise the full set.

1. Start a fresh process, open the 100,000-row screen and wait for the four visible images.
2. Scroll 28 logical units per callback for 96 intervals. Android uses one third of the rounded row size to avoid accumulated pixel drift.
3. Wait for the end position and images, with a pause of at least 250 ms, then reverse for 96 intervals. The second sweep can still fetch images if a previous request was cancelled.
4. Detach the screen and sample resident memory after 500 ms. Alternate implementation order between pairs. Run four pairs per environment. Avoid concurrent builds and keep the app visible.

## Reproduction

Build the [example hosts](../../../docs/counter.md) first. Run the following from the workspace root. The paths below use ARM64 Apple hosts, macOS 14 or newer for the display link, and an ARM64 Android emulator with API 28 or newer. Android uses the debug Activity with release Rust. The Android script restarts only the demo package. Choose a booted simulator UDID for each Apple device.

```sh
mkdir -p target/bench
sh examples/counter/bench/build-apple.sh
sh examples/counter/bench/run-apple.sh mac
sh examples/counter/bench/run-apple.sh "$UDID"
sh examples/counter/bench/run-apple.sh "$UDID" 4 rebuild
sh examples/counter/bench/run-android.sh emulator-5554
export NODE_PATH="$PWD/target/browser-tests/node_modules"
node examples/counter/bench/frames.cjs > target/bench/web.jsonl
node examples/counter/bench/cycles.cjs > target/bench/cycles.jsonl
```

The optional `rebuild` control compares two UIKit implementations. Only the handling of reused cells changes. Browser trials use a Unix host with `ps`, the release WebAssembly package and Playwright Chromium. Both sides load the same modules before the screen opens. The separate cycles diagnostic explicitly collects JS garbage after each screen closes. The timed measurements do not force collection.

To compare two RNKit versions on a simulator, keep a copy of the first
signed `Trial.app` before building the second. Both apps must use the
same trial harness and bundle identifier. Run one device at a time.

```sh
sh examples/counter/bench/compare-ios.sh target/baseline/Trial.app target/bench/Trial.app "$UDID" "target/bench/$UDID-comparison"
```

This runs the before and after builds and the updated app's direct UIKit
reference four times each. The order reverses within each set of two
rounds. Both paired logs contain the same four reference runs. Count them
once when reporting the total number of launches. The results directory
also contains the individual logs, execution order and validated summary.

On Windows, build the release WinUI example in a signed-in desktop session. Set `DOTNET_ROOT` if required by the local installation. Run in PowerShell.

```powershell
New-Item -ItemType Directory -Force target/bench | Out-Null
examples\counter\bench\run-windows.cmd
if ($LASTEXITCODE -ne 0) { throw "Incomplete WinUI trial" }
Get-Content trial-windows.log | Where-Object { $_.StartsWith("TRIAL ") } |
    ForEach-Object { $_.Substring(6) } | Set-Content -Encoding ASCII target/bench/windows.jsonl
```

Copy the raw logs to one machine and pass just the paired frame logs to the summarizer. Supply additional paths for simulators or the optional rebuild control.

```sh
python3 examples/counter/bench/summarize.py target/bench/{mac,android,windows,web}.jsonl > target/bench/summary.csv
```

## Repeated screens and memory

With the photo server running, run these from the workspace root. Use new
output directories. The iOS commands install the dedicated Trial app on the
selected simulator. For Android first install the debug Counter and run
`adb -s "$SERIAL" reverse tcp:18637 tcp:18637`. The warning exercise sends
that test device to its home screen.

```sh
probe=examples/counter/bench
sh "$probe/build-apple.sh"
python3 "$probe/screen_cycles.py" mac target/bench/mac-cycles
python3 "$probe/screen_cycles.py" mac target/bench/mac-long --long --no-cache --pairs 1
python3 "$probe/screen_cycles.py" mac target/bench/mac-eviction --stress --pairs 1
python3 "$probe/screen_cycles.py" "$UDID" target/bench/ios-cycles --pressure
python3 "$probe/screen_cycles.py" --android "$SERIAL" target/bench/android-cycles
python3 "$probe/memory_warning.py" "$SERIAL"
```

The default alternates two pairs of fresh processes. Each process opens the
same 100,000-row photo screen six times for warm-up and 30 times for sampling.
Every third removal precedes the first image. Other removals wait for the
first four images. URLs vary across entries. After each removal the probe
checks weak references to the root, list and feed. An unexpected retained
object fails the probe. The reported change compares the medians of the
first and last six measured entries. The Android debug activity requests a
GC only for this lifetime diagnostic and reports PSS. Apple reports task
physical footprint. Keep these numbers separate from timed frame runs.

On Apple targets `--long` increases the measured count to 180 and
`--no-cache` sets RNKit's decoded cache budget to zero. An ordinary run records
cache bytes before each close sample and footprint after the final purge.
Use `--inspect` on macOS to leave 30 seconds after the `CLOSED` line in each
log for `leaks` or `heap`. Sample during this interval to avoid scanning a
new, live screen. `--pressure` posts the iOS warning notification with
loaded photos. On Android the separate warning probe waits for a background
trim callback. Both checks require a nonempty cache before the event, zero
afterward, and the same four controls still holding images.

## UIKit row recycling

With an arm64 iOS simulator booted, set `DEVICE` to its UDID. Run from the
workspace root. The executable uses UIKit on the main thread and has no
photo server dependency.

```sh
cargo build --release --locked --target aarch64-apple-ios-sim \
  -p counter-native --example uikit_rows
xcrun simctl spawn "$DEVICE" \
  "$PWD/target/aarch64-apple-ios-sim/release/examples/uikit_rows"
```

Each `ROWS` line gives the shape, measured binding count, p50 and p95 in
nanoseconds. Each shape starts from 100,000 items and warms up for 100
scroll steps before timing 1,000 synchronous steps of 72 points each.
The viewport is 288 points high. The final cell must contain the expected
row. Alternate the order of the two executables on successive pairs and
use different Cargo target directories for different source trees. See
[the measurements](../../../docs/benchmarks.md#uikit-row-recycling).

## List updates

Run the following commands from the workspace root on macOS with an active
desktop session. For UIKit set `DEVICE` to a booted arm64 simulator's UDID.
The two probes use the [same workload](../hosts/native/list_trial.rs). No
sample photos or external services are needed.

```sh
RNKIT_LIST_TRIAL=1 cargo run --locked --release -p counter-native --example appkit_history
sh examples/counter/bench/list-updates.sh "$DEVICE"
```

Each line includes the number of timed operations, the total number of
rows built during them, peak live bindings, peak excess bindings over the
native active set and the median and p95 in nanoseconds. AppKit can keep
active rows outside the viewport. The probes check the reading position,
button actions, recycling and cleanup separately from the timings. Run the
same binary several times with other work paused. See the [comparison](../../../docs/benchmarks.md#updating-a-long-conversation-on-apple-platforms).

## Reading the measurements

- Each direction has 384 intervals per implementation. The table uses the nearest-rank 95th percentile of pooled intervals. The count over 25 ms is a common slow-interval indicator. DisplayLink, Choreographer, CompositionTarget.Rendering and requestAnimationFrame measure callback cadence. Actual presentation times and dropped frames require platform tracing.
- The other metrics are medians across runs. CPU is total process CPU time in milliseconds during each sweep and can exceed wall time on multiple cores. The browser uses CDP renderer process counters. Compare the two implementations on the same device, with the same refresh rate.
- The sample peak is the largest observed process resident set during the two sweeps minus the pre-mount value. Apple, Android and WinUI sample every eight callbacks and at phase boundaries. The browser polls its renderers about every 160 ms. GPU allocations and short-lived peaks can be missed. The residual includes caches, allocator capacity, JIT and libraries.
- Mount and close are synchronous host operations. Host startup and layout scheduling vary by platform. The first four metric includes mount, fixture delay and polling for loaded controls. It does not measure the time to download the app. Results from simulators, emulators and headless browsers depend on the host.


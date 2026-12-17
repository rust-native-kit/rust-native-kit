# Scrolling while an older page arrives

This benchmark compares two implementations of a conversation on the same
host. Both use the platform's collection view, the same text, a button that
inserts an older page, and a 300 × 192 viewport. The reference uses a
fixed-height layout on Apple platforms and a RecyclerView with stable IDs on
Android. The other side mounts the Rust [history example](../src/lib.rs)
through the normal RNKit bindings. The reference implements only the controls
that are exercised. This comparison does not measure network calls, real
touch input, image loading or time to photons.

## Run

Use a quiet host. Run one device at a time with a stable refresh rate and
fresh output directories. The fixture needs no server. Each pair starts two
fresh processes. The order is reversed on alternate pairs. The default is
six pairs. Use `--pairs 1` for a quick correctness check.

From the workspace root, on an Apple silicon Mac with Xcode and the
`aarch64-apple-ios-sim` Rust target installed, build the optimized trial
once. Choose a booted simulator's UDID. The runner installs the trial on the
selected simulator. The macOS display link requires macOS 14 or newer.

```sh
probe=examples/counter/bench
sh "$probe/build-apple.sh"
python3 "$probe/test_history.py"
python3 "$probe/history.py" macos target/bench/history-mac
python3 "$probe/history.py" ios target/bench/history-phone --device "$PHONE_UDID"
python3 "$probe/history.py" ios target/bench/history-tablet --device "$TABLET_UDID"
```

For Android, first follow the [mobile preparation](mobile/README.md#prepare)
and its [Android build](mobile/README.md#android) through the APK check.
The dedicated activity shares the non-debuggable test APK. It measures the
Android Views and RNKit implementations only. Select an unlocked ARM64 test
device with API 31 or newer. The runner force-stops only the test package on
that device before each launch.

```sh
probe=examples/counter/bench
apk="$probe/mobile/android/build/outputs/apk/release/InputComparison-release.apk"
adb -s "$SERIAL" install -r "$apk"
python3 "$probe/history.py" android target/bench/history-android --device "$SERIAL"
```

## Run on Windows and in a browser

Run the WinUI trial in a signed-in Windows desktop session. Build the x64
[Windows example](../../../docs/counter.md) in release mode. Set
`DOTNET_ROOT` if the installed runtime needs it. Choose a new log file.
The batch file runs six pairs. For a quick check append `--check` to the
batch command and `--pairs 1` to the Python command. Run these from the workspace
root in PowerShell.

```powershell
New-Item -ItemType Directory -Force target/bench | Out-Null
dotnet build examples/counter/hosts/windows/Counter.csproj -c Release
if ($LASTEXITCODE) { throw "Counter build failed" }
examples\counter\bench\run-history-windows.cmd target\bench\win-trials.jsonl
if ($LASTEXITCODE) { throw "WinUI trial failed" }
python examples/counter/bench/history.py windows target/bench/history-win --input target/bench/win-trials.jsonl
```

Both Windows paths use an ItemsRepeater inside a ScrollViewer. The direct
version computes contiguous IDs and fixed slots. Both issue `ChangeView`,
observe the target at a rendering event and invoke the older button through
the same UI Automation peer. A page also has to reach its second target.
Actual slot, height, label, total extent and offset must agree. The next
dispatcher action rechecks the settled row. Here **readyPage** includes the
wait for both targets, **motion** measures the first and **renderEventsPage**
counts rendering callbacks during the operation. Each sample uses the
desktop's own cadence. It is not a measure of blocking CPU time or presented
frames. Memory is the process working set.

In a browser use the release Wasm build and the same Playwright installation
as [the browser tests](../../../CONTRIBUTING.md). Run from the workspace
root with Node on the search path. The first argument to the Node script
selects `chromium`, `webkit` or `firefox`. Use the same number of pairs
when importing as when recording.

```sh
probe=examples/counter/bench
mkdir -p target/bench
sh examples/counter/hosts/web/build.sh
export NODE_PATH="$PWD/target/browser-tests/node_modules"
node "$probe/history.cjs" chromium 6 > target/bench/dom-trials.jsonl
python3 "$probe/history.py" web target/bench/history-dom --input target/bench/dom-trials.jsonl
```

Both browser paths load the same release module before timing. The direct
version takes a copy of the initial markup with no event listeners and
recycles up to nine DOM rows in JavaScript. The RNKit path uses the live
WebAssembly app. Both check the actual row's text, key, extent, position,
`aria-posinset` and `aria-setsize` at layout and again on the next animation
frame. A geometry read forces layout before **readyPage**. Browsers can
round timers to a full millisecond. The summary includes a count of
observations below the timer resolution.

## What the samples mean

The list starts with 100,000 messages. The first visible row is halfway
through the list and partially clipped by 19 points on Apple or 19 pixels
on Android. Each callback scrolls about one third of a 48-unit row. Every
eighth callback also invokes the native **Older** button to prepend 100
items. There are 32 warm-up callbacks, then 96 in each direction. Each
process ends with 102,800 messages. The 24 measured insertions are separated
from the 168 plain scrolls.

The runner verifies the actual text and position of the first visible row
after layout and again before the next scroll, including warm-up. A wrong
label, a drift of even one unit, unmatched runs or an incomplete series
invalidate the comparison. The separate Apple list regression test also
presses the visible row buttons while applying changes. It runs with
`RNKIT_LIST_TRIAL=1` in the macOS CI job.

Each launch has a JSON file. The runner writes `summary.json` only after
checking both implementations and all pairs. Medians and nearest-rank p95
and p99 times pool observations of the same kind across launches.

- **updatePage / updateScroll** time the synchronous scroll and, when due,
  delivery of the additional page.
- **readyPage / readyScroll** begin at the same instant and end after
  explicit layout on Apple or at pre-draw on Android. The WinUI and browser
  definitions are given above. Compare within one
  host only. A positive `pageReadyP95DifferenceMs` means RNKit took longer.
- **cadence** uses consecutive display callback timestamps. A long
  interval exceeds 1.5 nominal refresh periods. These timestamps do not
  tell us when pixels reached the display.
- **androidFrames** counts actual FrameMetrics durations that exceed
  their per-frame deadline. Only positive durations and deadlines enter
  that rate. Check the number of missing callback timestamps and listener
  drops before interpreting the result. They describe different gaps and
  may overlap. Budget, layout, draw, GPU, command, synchronization, swap
  and unknown delay percentiles help diagnose long frames. Unsupported
  negative samples are excluded per stage. These stages can overlap.
  Apple trials do not report the Android metric.
- CPU time covers the measured interval. Memory is the median of one
  end-of-run process sample per launch, resident memory on Apple and PSS
  on Android. It includes the host and test instrumentation.

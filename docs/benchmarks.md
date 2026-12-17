# Performance and scope

Measurements from 2026-12-16, development preview. These are reproducible
workloads, with separate observations for each platform. Workload size,
hardware, build type and the event being timed all affect the result.

## Release counter input

The [mobile comparison](../examples/counter/bench/mobile/README.md) has
three independent counters. The driver taps the second increment button and
waits for the corresponding number. Each series uses six launch orders, 20
warm-up taps per launch and 120 recorded taps per launch. The first series pools 720
measured inputs per cell. The steady repeat pools 1,440. The Fabric implementation uses React Native
0.88.1 with Hermes and local state. Reported p95 values pool all launches.

### Android API 36

ARM64 emulator, 60 Hz, host graphics on an Apple M1 Pro. The clock starts at
dispatch of the up event. Pre-draw waits for the expected number in the text
control. Commit waits for the corresponding frame submission callback.

| Button feedback | Implementation | Pre-draw p95 in ms | Commit p95 in ms | Per-launch commit p95 range in ms | Missed / known deadlines |
| --- | --- | ---: | ---: | ---: | ---: |
| Flat | Views | 19.38 | 23.52 | 22.86–23.60 | 712 / 720 |
| Flat | RNKit | 19.13 | 23.61 | 22.84–23.96 | 714 / 720 |
| Flat | Fabric | 36.34 | 40.43 | 39.54–41.09 | 709 / 720 |
| Ripple | Views | 18.59 | 36.74 | 21.55–37.88 | 11 / 4,318 |
| Ripple | RNKit | 18.54 | 37.50 | 35.34–40.24 | 14 / 4,313 |
| Ripple | Fabric | 36.19 | 40.58 | 38.63–41.39 | 386 / 2,371 |

The direct and RNKit commit p95s were within 0.76 ms in this run. The flat
workload had a high deadline miss rate across *all* three implementations.
All measured flat frames had a 16.67 ms budget. On late RNKit frames the median
total was 17.77 ms, with 14.76 ms reported by the GPU metric and 0.34 ms
for layout. The corresponding direct values were 17.68, 14.75 and 0.33 ms.
These components can overlap.

Ripple animations generated different frame counts. The most frequent budget
was 33.33 ms. Two RNKit and one Fabric frame lacked a valid deadline. No metric
drops were reported. The most conservative RNKit minus direct difference including
unknown deadlines was 0.12 percentage points for ripple. Different workloads
and deadline distributions make a comparison of the two feedback percentages
misleading.

An earlier flat run had 706/720 misses for Views and 714/720 for RNKit,
a 1.11 percentage point gap. After removing repeated Android control table
lookups the observed gap was 0.28 points. The RNKit count was unchanged.
The run-to-run change cannot be attributed to that edit. Physical device
traces are needed to interpret an emulator's GPU and frame pacing.

A supplemental `--feedback steady` series changes one pixel at every vsync
while using flat controls. Each row includes 720 inputs, with no missing
deadlines or dropped frame metrics. The extra redraw changes workload and
pacing. Compare only within this series.

| Implementation | Pre-draw p95 in ms | Commit p95 in ms | Per-launch commit p95 range in ms | Missed / known deadlines |
| --- | ---: | ---: | ---: | ---: |
| Views | 18.318 | 36.498 | 21.79–36.69 | 6 / 4,320 |
| RNKit | 18.385 | 49.403 | 21.48–50.73 | 10 / 4,320 |
| Fabric | 36.111 | 66.777 | 52.79–69.25 | 19 / 4,317 |

The RNKit commit p95 exceeded Views by 12.905 ms. Its pre-draw p95 differed
by 0.067 ms. One RNKit launch showed a much longer commit delay than the
others. The wide launch ranges and the different deadline distributions
call for repeated measurements with physical hardware.

A second steady run repeated all six launch orders twice, without changing
the APK. Each row pools 1,440 recorded inputs over 12 fresh processes. No
deadlines or metrics were missing. The emulator shared its host with
development builds during these runs.

| Implementation | Pre-draw p95 in ms | Commit p95 in ms | Per-launch commit p95 range in ms | Missed / known deadlines |
| --- | ---: | ---: | ---: | ---: |
| Views | 18.407 | 37.085 | 20.54–51.14 | 18 / 8,639 |
| RNKit | 18.149 | 38.245 | 20.69–52.42 | 16 / 8,639 |
| Fabric | 35.681 | 65.513 | 38.05–68.14 | 14 / 8,638 |

The RNKit minus Views commit difference was 1.160 ms in the repeat. The
earlier 12.905 ms difference did not reproduce consistently. Both series
are reported because the emulator's deadline mix and launch-to-launch
variance affect the pooled percentile. Verify again on physical devices
before drawing conclusions about touch-to-display latency.

### iOS 26.2

iPhone 17 Pro simulator, 60 Hz callbacks. XCTest sends coordinate taps.
The label observer checks the mounted accessibility value at a run-loop
boundary and on each display link callback. Each row includes a different
number of callbacks because touch automation ran at different cadences.

| Implementation | Observed label p95 in ms | First matching callback p95 in ms | Per-launch callback p95 range in ms | Long intervals / total |
| --- | ---: | ---: | ---: | ---: |
| UIKit | 0.660 | 0.661 | 0.57–0.86 | 3 / 26,780 |
| RNKit | 0.647 | 0.647 | 0.56–1.57 | 4 / 26,903 |
| Fabric | 1.432 | 16.638 | 16.61–16.65 | 0 / 14,563 |

A synchronous label change may be visible to the observer in the same run-loop
turn. A later change may wait until another display callback. None of these
events measures actual screen presentation. A long interval is at least 1.5
requested periods. It is a different metric from an Android frame deadline.
The simulator's process memory varied substantially across fresh launches and
includes all three implementations. The tap cadence also differed. Avoid
using this run to rank CPU consumption or memory footprint.

## Web startup

The [Reader load script](../scripts/reader/load.cjs) alternates two builds of
the same small app. It uses fresh contexts in one Chromium 151.0.7922.34
process, an empty cache, a loopback server and gzip level 9. It checks that
the static HTML is identical outside the bootstrap script, that the Wasm
was transferred exactly once and that the next page works. Each row has 20
loads. The network condition uses the browser's emulated download rate and
latency. Browser startup, public DNS, TLS setup and a remote origin are
outside this experiment.

| Network | Build | First contentful paint median / p95 in ms | Controls mounted median / p95 in ms |
| --- | --- | ---: | ---: |
| Loopback | Earlier | 32 / 36 | 16.75 / 19.00 |
| Loopback | Updated | 28 / 32 | 15.55 / 17.00 |
| 10 Mbps, 75 ms | Earlier | 488 / 492 | 478.65 / 482.20 |
| 10 Mbps, 75 ms | Updated | 360 / 364 | 348.60 / 354.20 |

The updated build uses the starter's opt-in release profile, preserves Wasm
names for private debugging, removes the optional name section from the
public file and starts JavaScript import and Wasm fetch together. The two
compressed resources totaled 270,265 bytes before and 213,527 bytes after.
The experiment compares the combined changes. It does not predict loading time
for a large app, a cold browser process or a different frontend stack.

## List indexing

Run `cargo run --release --locked -p rnkit-list --example measure`. On an M1 Pro,
two optimized binaries alternated in eight pairs. Each process did 31 runs
per key pattern. Values below are medians of the eight per-process medians.
Each list starts with 100,000 rows and gains 100 older rows at the start.
The second pattern multiplies every ID by an odd 64-bit constant with wrapping
arithmetic. The IDs remain unique.

| ID sequence | Build, before → after in ms | Prepend, before → after in µs | Change height, before → after in ns |
| --- | ---: | ---: | ---: |
| Consecutive | 2.341 → 0.334 | 10.00 → 1.13 | 65.5 → 27.0 |
| Scattered | 2.334 → 1.374 | 9.10 → 6.04 | 65.5 → 62.5 |

In that experiment uniform rows used division for position queries. The first resize
used the prebuilt Fenwick tree. After 1,000 height changes, the median time
per position query in a batch of 10,000 queries held at 41 ns for both
sequences and both builds. This measures Rust data operations only. It
excludes native row binding, decoding, layout, compositing and disk access.

### Reordering measured records

Run `cargo run --release --locked -p rnkit-list --example edits`. Each run
constructs 100,000 rows, changes every hundredth height for the measured
case, inserts a key in the middle, moves it three places, moves it 40,000
more, removes it and prepends a page. Each sample checks key lookup, final
length and a measured height. Values in microseconds are the median of
eight per-process medians, 51 runs per process, with the two binaries
alternating on an M1 Pro.

| IDs, measured heights | First insert | Move 3 | Move 40,000 | Remove | Prepend 100 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Consecutive, initial implementation | 348.52 | 683.40 | 664.29 | 319.08 | 2.77 |
| Consecutive, with local moves | 345.90 | 0.08 | 661.71 | 318.75 | 2.58 |
| Scattered, initial implementation | 354.08 | 685.02 | 665.02 | 319.29 | 8.90 |
| Scattered, with local moves | 351.27 | 0.29 | 664.38 | 318.04 | 7.88 |

The first interior edit allocates a four-byte position per original key.
A move across at most 256 positions now rotates only its neighbours and
updates their heights. The benchmark pays for the position index in the
first insert. A first operation that is itself a move pays for that index
as well. Interior insertions, deletions and long jumps still take linear
work. At sub-microsecond times, clock granularity and loop overhead matter.
These samples exclude application callbacks and all platform work.

### Compact height index

A second experiment on the same M1 Pro compared the local-move version
above with a block index. Both release builds used ThinLTO. The two
versions alternated first place in 12 pairs of fresh processes. Each cell
gives the median of the process medians, then the median of their p95s.
The query program ran 31 samples per process and the edit program ran 51.
All cases start with 100,000 rows.

| Consecutive keys, measured heights | Before | With block index |
| --- | ---: | ---: |
| Read a height, ns | 25 / 26.5 | 1 / 2 |
| Find row at offset, ns | 40 / 42.5 | 35 / 37.5 |
| First insert, µs | 333.27 / 346.21 | 64.10 / 67.33 |
| Move across 40,000 positions, µs | 646.02 / 661.33 | 95.54 / 101.21 |
| Remove, µs | 310.96 / 321.27 | 38.98 / 42.69 |
| Prepend 100, µs | 2.33 / 2.85 | 2.25 / 2.46 |

Each row stores a two-byte height. A Fenwick tree stores one eight-byte
sum per complete block of 16. With 100,000 rows on one side of the deque,
the height arrays hold 250,000 bytes, down from 800,000 bytes. This is
element storage only. It excludes spare capacity, keys, native controls
and process overhead. Reading a row height now takes a single indexed
lookup. Prefix queries sum a bounded tail after the last complete block.

With scattered keys and measured rows, the median long move took 96.58 µs
(previously 640.92 µs). For equal heights, the median position lookup held
at 1 ns. Some operations got slower. With consecutive keys and equal
heights the median long move rose from 84.92 to 86.15 µs, removal from
34.75 to 36.63 µs, and p95 for the initial prepend in the query program
from 2.10 to 2.92 µs. Use end-to-end tests for visible latency. Sub-microsecond
numbers here are batch or timer estimates.

## Scrolling to a sent message in a browser

The conversation starter keeps the current reading position for incoming
messages. Sending a draft must also reveal the new message. Previously an
append followed by a separate scroll command updated the viewport twice.
The starter now calls `append_with_follow` with `Follow::Always`.

For each browser, four runs of 40 sends used the previous, updated,
updated and previous implementations in that order. In each block, 20
sends began at the start and 20 at the end of a 100,000-message history.
Half used Return and half used the button. A wrapper around the list's
`scrollTop` accessor counted reads and recorded every write.

| Browser | Sends per implementation | Reads before / after | Writes before / after |
| --- | ---: | ---: | ---: |
| Chromium 151.0.7922.34 | 80 | 160 / 80 | 160 / 80 |
| WebKit 26.5 | 80 | 160 / 80 | 160 / 80 |

Every paired send had the same final scroll offset. This measures DOM
operations. It does not measure input latency, frame rate or native list
updates. The [web checks](../examples/counter/hosts/web/check.cjs) cover
both entry points.

## Updating a long conversation on Apple platforms

The [update probe](../examples/counter/bench/README.md#list-updates) starts
with 100,000 interactive rows, a 304-point viewport and a 19-point scroll
offset. Each row contains a native label and button. A measurement includes
updating the Rust model and synchronously laying out the native collection.
It excludes display, networking and image decoding.

Each entry gives the median and p95 in milliseconds. We alternated two
release builds in eight pairs on one M1 Pro. Each process warmed up for
eight operations per case, then timed 60. The table reports medians of
the eight per-process statistics. Each comparison uses the same device.

| Environment | Operation | Reload, median / p95 | Insert, median / p95 |
| --- | --- | ---: | ---: |
| macOS 27.2.1 | Append while reading older messages | 11.760 / 12.741 | 1.338 / 1.771 |
| macOS 27.2.1 | Prepend 100 messages | 20.683 / 21.841 | 1.732 / 2.165 |
| macOS 27.2.1 | Follow one new message at the end | 61.589 / 64.123 | 5.764 / 6.565 |
| iPhone 17 Pro, simulator 26.2 | Append while reading | 0.519 / 0.541 | 0.424 / 0.441 |
| iPhone 17 Pro, simulator 26.2 | Prepend 100 | 2.869 / 2.962 | 0.538 / 0.562 |
| iPhone 17 Pro, simulator 26.2 | Follow the end | 0.610 / 0.681 | 0.623 / 0.648 |
| iPad Pro 11-inch M5, simulator 26.2 | Append while reading | 0.518 / 0.539 | 0.425 / 0.435 |
| iPad Pro 11-inch M5, simulator 26.2 | Prepend 100 | 2.856 / 2.955 | 0.539 / 0.556 |
| iPad Pro 11-inch M5, simulator 26.2 | Follow the end | 0.606 / 0.684 | 0.615 / 0.630 |

The original reload built five rows per update away from the end and ten
per prepend. In the insertion runs both counts were zero. Following the end
built one row per message, including on AppKit where a jump to the end
can prepare many nearby cells. Median tail time on the two simulators
increased slightly. These results do not predict physical-device latency.

The [UIKit batch](https://developer.apple.com/documentation/uikit/uicollectionview/performbatchupdates%28_%3Acompletion%3A%29)
and [AppKit batch](https://developer.apple.com/documentation/appkit/nscollectionview/performbatchupdates%28_%3Acompletionhandler%3A%29)
publish the new count and move the reading position together. Changes above
1,024 rows take the reload path to bound temporary index-path allocation.
The probe also checks a 2,000-row import, empty data, opt-out behavior,
height changes, reuse, button routing and disposal after the window closes.

## Windows control bindings

The generator emits the same public namespaces for the Windows App SDK and
can exclude unused inherent method implementations from the ordinary host.
Both configurations use the same types, vtable definitions and signatures.
The generated API inventory was unchanged at 96,311 methods.

| x64 MSVC release build on the same Windows machine | Elapsed | SDK rlib bytes |
| --- | ---: | ---: |
| Host control subset | 80.38 s | 83,682,222 |
| Public controls namespaces | 274.42 s | 271,869,882 |

These are single Cargo runs. The host run also built dependencies. The second
run reused its dependency cache. The sizes are intermediate Rust libraries.
Final app sizes and interaction latency require separate measurements.

To exercise both projections on Windows, build `rnkit-windows-sdk` in release
mode once with the adapter's private feature selection and again with the
public controls namespaces. The exact feature sets and smoke tests are in
[CI](../.github/workflows/ci.yml). Use `cargo test -p rnkit-codegen --test
windows_sdk -- --ignored` with the matching NuGet and Cargo caches to compare
generated output to the checked-in files.

## macOS photo reuse

On an Apple Silicon development Mac, 426 openings of the 100,000-row
[photo list](../examples/counter/bench/README.md#repeated-screens-and-memory)
included six warm-ups and 142 early removals. The 256-entry decoded cache
held 24 MiB at saturation. Reusing the cached CGImage directly as layer
contents kept about 24.4 MiB under Core Animation in a vmmap snapshot.
The new host uses a separate [CGImage descriptor](https://developer.apple.com/documentation/coregraphics/cgimage/copy%28%29)
sharing the decoded data. It requests an NSCache limit of 48 recently used
descriptors and 4 MiB by raster cost, evicting each when its original leaves
the Rust cache. Core Animation accounted for about 4.3 MiB at the next
saturated snapshot.

| Process physical footprint | Original | Recent display descriptors |
| --- | ---: | ---: |
| Median while full | 81.93 MiB | 61.24 MiB |
| Samples while full | 114 | 235 |
| After final clear | 28.83 MiB | 27.83 MiB |

Memory pressure cleared the original cache twice during concurrent work.
These are two development runs with different pressure histories. Neither
retained a root, list or feed after removal. Use `--stress --pairs 1` to
repeat this workload. Inspect native memory separately from decoded bytes.

Six additional runs per variant alternated the original, a separate
descriptor per display and the recent-descriptor implementation. Each run
measured 96 display callback intervals per direction. The medians below
are process CPU milliseconds for each sweep. Interval p95 pools each
direction's 576 samples.

| Variant | Down CPU | Reverse CPU | Down p95 | Reverse p95 |
| --- | ---: | ---: | ---: | ---: |
| Original | 437.81 | 318.12 | 16.687 | 16.704 |
| Separate descriptor each time | 460.32 | 309.65 | 16.686 | 16.759 |
| Reuse recent descriptors | 458.69 | 272.29 | 16.690 | 16.696 |

Forward CPU rose in this run and reverse CPU fell. The memory reduction
was the reason to change the implementation. The intervals alone cannot
establish a frame rendering speedup.

## UIKit row recycling

The [simulator probe](../examples/counter/bench/README.md#uikit-row-recycling)
uses a 100,000-item collection. A retained label and stack can keep matching
typography and spacing. When the next item omits those properties, the cell
restores the defaults. It clears accessibility overrides and decoration
before transferring ownership. The correctness probe in
[`uikit_input`](../examples/counter/hosts/native/tests/uikit_input.rs)
checks object identity, metadata removal, presentation, callbacks and
replacement by the active button.

These are medians across eight paired runs of each implementation on Apple
Silicon, in microseconds per one-row step. Each entry shows the median and
p95 of a run. Both versions clear stale properties. The first resets the
format on every release. The second checks what the next binding needs.

| Simulator 26.2 | Row | Always reset, p50 / p95 | Reuse unchanged format, p50 / p95 |
| --- | --- | ---: | ---: |
| iPhone 17 Pro | Plain | 154.65 / 167.15 | 154.96 / 169.00 |
| iPhone 17 Pro | Styled | 360.02 / 379.69 | 195.65 / 209.54 |
| iPhone 17 Pro | Alternating | 299.27 / 361.10 | 173.52 / 205.85 |
| iPad Pro 11-inch (M5) | Plain | 153.92 / 170.81 | 153.85 / 167.33 |
| iPad Pro 11-inch (M5) | Styled | 361.21 / 395.00 | 196.83 / 212.67 |
| iPad Pro 11-inch (M5) | Alternating | 285.54 / 363.75 | 171.83 / 207.52 |

A step measures the synchronous call to set the native scroll offset,
perform pending layout and drain the local autorelease pool. Display
presentation, network loading and physical device latency are outside this
interval. Alternating means consecutive data items have different styles.
The collection chooses which native cell is recycled.

## Other workloads

The [photo list probes](../examples/counter/bench/README.md) cover a
100,000-row list, simulated image delays and reverse scrolling on five hosts.
The [inspector measurement](devtools.md#reproduce-the-runtime-measurement)
isolates Rust runtime costs. Each test answers a different performance
question. A result on a three-counter screen cannot establish a general
framework ranking.

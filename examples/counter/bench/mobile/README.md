# Mobile input comparison

This is an optional experiment. The CLI, SDK and generated applications do not
depend on React Native, Node or CocoaPods for their native UI.

Each trial launches a fresh process with one visible screen. There are three
independent counters. Only the middle increment button receives taps. The native
variant uses direct UIKit or Android Views. RNKit runs the existing
[Counter](../../src/lib.rs) through its normal native host. The
[React Native version](index.js) uses local state, memoized Pressables,
Fabric and a production Hermes bundle. All three variants link into the same
executable on each platform. No variant reports its own state update to the
timer. The observer looks at the mounted text and checks the other two counters.

## Prepare

Run from the repository root. Use an ARM64 test device or simulator, a fixed
refresh rate and a quiet host. Keep the app visible, with animations enabled.
Use a fresh output directory per run. The Android fixture uses its own local
test package and a development signing key for a non-debuggable release APK.

```sh
mkdir -p target/bench
mobile=examples/counter/bench/mobile
(cd "$mobile" && npm ci && npm run bundle -- android ios)
python3 "$mobile/test_report.py"
```

The lockfile pins the comparison dependencies. The initial runs used Node 24,
React Native 0.88.1, React 19.3.0 and Hermes compiler 260318099.0.5.
Install the [Counter toolchains](../../../../docs/counter.md) first.

### Android

The same APK also contains the [moving history trial](../HISTORY.md).
For that workload, stop after the APK check below and use the installation
and run commands in its guide.

Use JDK 17, Gradle 9.4.1, SDK 36, NDK 27.1.12297006, CMake 3.22.1 and
an ARM64 Android device with API 31 or later. Set `ANDROID_HOME` and
`ANDROID_NDK_HOME`. Set `SERIAL` to the intended device in `adb devices`.

```sh
gradle -p examples/counter/hosts/android buildRustCounterRelease
gradle -p "$mobile/android" assembleRelease
apk="$mobile/android/build/outputs/apk/release/InputComparison-release.apk"
python3 tools/rnkit-cli/check-android.py --host libcounter_native.so --stripped "$apk" arm64-v8a
python3 "$mobile/run.py" android "$SERIAL" target/bench/android-input
python3 "$mobile/report.py" target/bench/android-input > target/bench/android-input.json
```

The driver installs the APK and resets only the comparison process. It records
two series so that feedback animations do not hide input costs. In `flat` the
target has a plain background. In `ripple` the target uses a ripple on all three
paths. Use `--feedback flat` or `--feedback ripple` to isolate one. Compare
only within one series and one device.

For a separate diagnostic run use `--feedback steady`. This uses flat
buttons and changes one pixel of the Android root overlay at each vsync.
The report requires at least 480 frame measurements during the 120 tracked
inputs. The purpose is to isolate a continuously drawing surface from one
that draws only on interaction. Keep this result separate from normal use.

### iOS

Use an Apple Silicon Mac with Xcode, CocoaPods, Ruby's `xcodeproj` gem
and an ARM64 simulator. Set `UDID` to a booted simulator identifier from
`xcrun simctl list devices booted`. The Rust build below uses the workspace's
default `target` path.

```sh
cargo rustc --locked --release -p counter-native --lib --crate-type staticlib --target aarch64-apple-ios-sim
(
  cd "$mobile/ios"
  ruby project.rb && pod install &&
  xcodebuild -workspace InputComparison.xcworkspace -scheme InputComparison \
    -configuration Release -destination "platform=iOS Simulator,id=$UDID" \
    -derivedDataPath build/derived ONLY_ACTIVE_ARCH=YES ARCHS=arm64 build-for-testing
)
python3 "$mobile/run.py" ios "$UDID" target/bench/ios-input
python3 "$mobile/report.py" target/bench/ios-input > target/bench/ios-input.json
```

The XCTest runner locates the middle button by accessibility and sends
coordinate taps. A short installation check can use the build command above
with `test-without-building -only-testing:Taps/Taps/testSmoke` in place of
`build-for-testing` after the build.

## Reading the results

With the default six rounds each implementation occupies each launch position
twice. Every launch discards 20 taps and records 120, giving 720 per mode per
series. A shorter `--rounds` run is useful for troubleshooting. The report
checks the run plan and includes per-launch p95 ranges and paired differences. It rejects
missing launches, duplicate trials, short samples and mixed devices. The pooled
percentiles use nearest rank. A difference within a display period or one
percentage point is a screening rule for further investigation.
Estimate uncertainty separately before drawing conclusions.

* Android sends a down/up sequence through the view tree from Choreographer
  callbacks. Time starts immediately before UP dispatch. `drawMs` ends at
  pre-draw with the correct label. `commitMs` ends at the corresponding
  [frame commit callback](https://developer.android.com/reference/android/view/ViewTreeObserver#registerFrameCommitCallback(java.lang.Runnable)).
  [FrameMetrics](https://developer.android.com/reference/android/view/FrameMetrics)
  provides the deadline and duration of each rendered frame. The report
  splits by deadline, keeps unknown and dropped measurements visible and
  gives optimistic and pessimistic bounds. Feedback can change both the
  deadline distribution and the number of frames.
* iOS starts timing when the window receives the ended touch. `labelMs`
  ends when the mounted value is first observed at a run-loop boundary
  or display callback. `tickMs` ends at the first
  [display link](https://developer.apple.com/documentation/quartzcore/cadisplaylink)
  callback observing that change. Intervals of at least 1.5 requested periods
  are counted separately. A long display link interval does not establish
  a missed GPU deadline.
* Neither timing reaches the physical screen. These are different observables
  on the two systems. Avoid comparing absolute times across platforms.
  `readyMs` starts during screen setup, after process launch. CPU time depends
  on the actual tap cadence. Android PSS and simulator resident memory are
  process snapshots of the combined fixture, subject to shared pages and
  caching. Use separate host executables and memory traces for footprint claims.

See also the [photo list workload](../README.md) and
[release measurements](../../../../docs/benchmarks.md).

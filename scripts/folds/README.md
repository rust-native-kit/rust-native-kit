# Adaptive folding display sample

Use an app created with `rnkit init` and an Android emulator that exposes a
hinge. This sample keeps the field and button mounted while the window
switches between a single area, two panes and a cover display.

```sh
cargo build --locked -p rnkit-cli
cli="$PWD/target/debug/rnkit"
work="$(mktemp -d)/Fold Notes"
"$cli" init "$work" --name foldnotes --targets android
cp scripts/folds/app.rs "$work/src/lib.rs"
printf '\n[features]\nfolding = ["rust-native-kit/android-folds"]\n' >> "$work/Cargo.toml"
cargo generate-lockfile --manifest-path "$work/Cargo.toml"
"$cli" build --manifest-path "$work/Cargo.toml" --target android --features folding --locked
adb -s "$ANDROID_SERIAL" install -r "$work/target/rnkit/android/debug/App.apk"
python3 scripts/folds/android.py "$ANDROID_SERIAL"
```

The test expects a disposable Pixel 9 Pro Fold emulator with native panel
sizes, density and rotation. It enters a sample draft, presses the actual
control in three positions, switches to the outer screen and checks a
background and foreground transition. It restores rotation and hinge angle.
Use `--captures DIR` to record that emulator's display. If the AVD has a
hinge sensor but no reported fold geometry, `--seed-geometry` temporarily
sets a crease at x = 1038 on the 2076 × 2152 inner display and removes the
setting in cleanup. This tests the AndroidX and RNKit paths with simulated
geometry. Verify vendor behavior separately on hardware.

## Reading the current window

- `environment().folds()` returns the current features in reported order.
  `fold()` chooses the first separating fold or the first feature and returns
  `None` when the host supplies no fold. The single-feature read avoids a
  collection copy. Keep the read inside the reactive property or condition.
- Bounds use logical units relative to the content root. The `axis` follows
  the crease. A vertical fold can have zero width. Use `separating` to
  decide whether the two panes should have different content and
  `occluding` to avoid a physical hinge. `FoldPosture` reports `Flat` or
  `HalfOpen`. Continue to handle ordinary small windows independently.
- The Android adapter uses [AndroidX WindowManager](https://developer.android.com/jetpack/androidx/releases/window)
  and [FoldingFeature](https://developer.android.com/reference/androidx/window/layout/FoldingFeature).
  The optional Cargo feature contributes the Kotlin source and Maven
  dependency through the normal extension plan. Manually assembled hosts
  need those same inputs and must keep the public constructor of
  `dev.rnkit.RnkitFolds` when shrinking classes. The activity must be reachable
  from the root view's context.
- Other standard hosts return no folds. An embedded host can attach its
  provider with `WindowSource::with_folds` and publish a complete current
  list, including an empty list when a feature disappears.

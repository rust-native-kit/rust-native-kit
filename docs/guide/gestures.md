# Gestures

Tap, long press, pan, pinch and how they combine.

`view()`, rows, columns, overlays and the optional canvas support `GestureExt`. Use a button or pressable for a primary action with native focus, keyboard and accessibility. A tap or a raw observer leaves scrolling available. A drag, pinch, swipe or rotation reserves its own surface for manipulation. Place native input controls outside a surface that captures their motion.

```rust
use rust_native::prelude::*;

#[screen]
fn pad() -> impl View {
    let status = state(|| "Ready");
    view().dimensions(240, 180).child(text(move || status.get()))
        .gesture(race! {
            long_press().duration_ms(500).on_start(move |_| status.set("Hold")),
            prefer! {
                double_tap().on_end(move |_| status.set("Reset")),
                tap().on_end(move |_| status.set("Select")),
            },
            together! {
                drag().input(Touch).fingers(2).on_change(move |_| status.set("Pan")),
                pinch().on_change(move |_| status.set("Zoom")),
                rotation().on_change(move |_| status.set("Rotate")),
            },
        })
}
```

- The [star example](../../examples/counter/src/orbit.rs) uses the same gesture tree on all hosts. Use `--orbit` on macOS, `-orbit` on iOS, `screen=orbit` on Android, `--rust --orbit` on Windows and `#orbit` in the browser.
- For simple actions use `.on_tap`, `.on_double_tap`, `.on_long_press` and `.on_drag`. The first three take zero-argument callbacks. A second tap takes precedence over the pending single tap. A short drag does not also fire a tap.
- `together!` permits simultaneous recognition. `race!` commits the first winner. `prefer!` waits on higher-priority alternatives. `sequence! { long_press(), drag() }` starts measuring the drag where the hold was recognized. Custom implementations of `Gesture` can participate. Keep effects in `deliver` so rejected candidates remain silent.
- Events expose the centroid, cumulative translation, scale, clockwise radians and velocity in logical units per second. Changing contact count rebases the calculation. For mixed pen and touch input, use `.input(Touch)` for navigation and `.on_pointer` with `PointerKind::Pen` for ink. A per-point observer sees the transformation at that sample. A batch observer sees the result after processing the native delivery.
- Run `cargo run --release -p rnkit-gesture --example input_cost` for a Rust-only recognition benchmark. It excludes platform event dispatch, layout, painting and display latency.

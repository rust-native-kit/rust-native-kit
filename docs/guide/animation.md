# Animation

Property motion, staged transitions and interruption.

A view can move, fade, rotate or scale without changing its measured box. Bind only the channels you need. Horizontal and vertical offsets are in logical units, positive down and right. Rotation is in degrees. Opacity is clamped to the range 0 to 1.

```rust
use rust_native::prelude::*;

#[screen]
fn toolbar() -> impl View {
    let open = state(|| false);
    let x = animatable(0.);
    let mut bar = view().child(text("Tools")).offset_x(x);
    let mut icons = button("Pencil")
        .pressed(|s| s.scale(0.94))
        .animation(Animation::spring().only(Property::Scale));
    let header = bar.handle().motion();
    let tools = icons.handle().motion();
    let show = Timeline::new()
        .together([
            header.opacity(0., 1.),
            header.offset_y(12., 0.),
        ])
        .then(tools.opacity(0., 1.).duration_ms(160));
    on_appear(move || show.play());
    col! {
        bar, icons,
        button("Move").on_press(move || {
            x.animate_to(40.).spring().velocity(120.);
        }),
        button("Stop").on_press(move || { x.stop(); }),
        button("Reverse").on_press(move || show.reverse()),
        button("Dim").opacity(move || if open.get() { 0.6 } else { 1. })
            .on_press(move || animate(Animation::ease_out(), || open.set(!open.get()))),
    }
}
```

- Declare the initial properties before mounting. The last matching `.animation(rule)` applies to subsequent changes. `animate(rule, || ...)` overrides the matching channels for a synchronous batch. A new or reconnected control receives settled values.
- Pass an `Animatable` directly to a modifier to enable on-demand sampling. `get()` reads the requested destination. `current()` samples the latest attached native view, falling back to the destination when detached. `stop()` also holds the displayed position. Save the returned origin, then use `snap_to(origin + delta)` for a drag. An `animate_to` command commits at the end of the expression, or explicitly with `start()`.
- A timeline owns the fields referenced through its handles. Consecutive clips on one value must meet. A parallel group ends after its longest delay plus duration. Use `play()`, `pause()`, `resume()`, `reverse()`, `progress(fraction)` to seek and pause, and `cancel()` to freeze without triggering `on_finish`. `position()` samples elapsed progress on demand. Manual writes supersede the corresponding timeline channel. Disposing the screen retires its timer.
- The host runs interpolation between boundaries. A replay first commits the starting values in a separate UI turn. Stage timers follow nominal durations. Exact easing, spring physics, compositor scheduling and release velocity support vary by host. Seeking evaluates a deterministic Rust curve. Reduced motion settles the targets immediately. A custom renderer without an animation clock also settles timelines immediately.

Try [motion](../../examples/counter/src/motion.rs), [dock](../../examples/counter/src/dock.rs) and [reveal](../../examples/counter/src/reveal.rs) in the Rust-owned hosts or with the web fragments `#motion`, `#dock` and `#reveal`. The alternative command-only renderers in Kotlin and C# do not implement the native motion hooks.

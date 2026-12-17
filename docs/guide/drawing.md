# Drawing

Vector paths on a canvas, with pointer and pen input.

Enable the `canvas` feature of `rust-native-kit` on the screen crate and the corresponding native host. The [postcard](../../examples/counter/src/ink.rs) runs with `--ink` on macOS, `-ink` on iOS, `screen=ink` in the Rust Android host, `--rust --ink` on Windows and `#ink` on the web.

```rust
use rust_native::prelude::*;

#[screen]
fn signature() -> impl View {
    let dot = state(|| (72., 40.));
    canvas().dimensions(240, 100).alt("Move the dot")
        .background(Color::rgb(26, 40, 79)).radius(16)
        .draw(move |ctx| {
            let (x, y) = dot.get();
            ctx.fill_circle(x, y, 5., Color::WHITE);
        })
        .on_pointer(move |e| {
            if matches!(e.phase, PointerPhase::Down | PointerPhase::Move) {
                dot.set((e.x, e.y));
            }
        })
}
```

- Coordinates start at the top left in logical units. A platform resize scales both paths and input. Use `fill` or `stroke` with a path builder for lines, quadratic and cubic segments, circles and rounded rectangles. Colors accept `.with_alpha(0..=255)` or `.opacity(0.0..=1.0)`.
- `.on_pointers(move |samples| ...)` receives the native delivery, including historical points where the device supplies them. The runtime renders once after processing a batch. Match contacts by `(kind, id)`. Pressure and tilt are optional. A cancelled stroke has no subsequent release. Opening a modal, removing the surface or replacing a host cancels outstanding contacts.
- Each drawing closure tracks the state it reads. Adapters retain the unchanged prefix of complete paths. Core Graphics, Android Canvas, WinUI path geometry and browser Path2D render the shapes. The closure still constructs the complete logical drawing on an observed change. For very large documents use a specialized drawing engine.
- Supply an accessible description and controls for actions people can perform without dragging. In the example, keyboard users can add a star, undo a stroke or clear the picture.

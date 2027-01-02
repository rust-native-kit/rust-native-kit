# Layout

Rows, columns, sizes, spacing, layers and content that comes and goes.

The first two rows use the system button appearance. The third sets a solid fill, title color and corner radius on the same native button type. The platform retains responsibility for input and focus. The example shares the same constraints across platforms. The actual painted area of a standard control can be smaller than its layout rectangle.

Use `.gap()` for sibling spacing, `.padding()` for uniform internal spacing on a stack and `.min_width()` or `.min_height()` for lower bounds. Lengths are whole logical units (pt, dp, DIP or CSS px). Text measurement and final placement stay with each host. Unspecified sizes use the host's intrinsic sizing and mobile buttons keep minimum touch targets. Stacks center children across the secondary axis by default. Use weighted children for extra main-axis space.

## Window and page bounds

The host gives a root row, column, overlay or scroll view the available window or page bounds. Fixed dimensions and an explicit scroll `.viewport(width, height)` take precedence. Use `.intrinsic()` to keep a root container at its fitting size. Nested stacks and individual controls keep their normal sizing.

```rust
#[screen]
fn welcome() -> impl View {
    col! {
        text("Welcome"),
        view().grow(1),
        button("Continue").fill_width(),
    }
    .padding(16)
    .background(Color::WHITE)
}
```

The content of a screen keeps clear of the clock, the home indicator and cutouts, while its background reaches the edges. The content above has at least 16 logical units on each side, and a 34-point bottom inset produces 34 points of bottom padding. Put `.edge_to_edge()` on the outer container to fill the whole screen, as for a map or a photo. In a `stack!` the layers with `.fill()` reach the edges, and the content inside each of them keeps clear.

To place the edges yourself, use `.safe_area()` on a row, column or overlay, or choose edges with `.safe_top()`, `.safe_bottom()` and `.safe_horizontal()`. A screen that starts with one of them, or reads `environment().safe_area()`, gets no padding on its own. Apply each edge once along a path through the view tree. Embedded hosts and native presentations can already reserve space. Android before API 30 retains system window fitting.

The software keyboard has a separate policy from safe areas. Use
[`.keyboard_overlay(|| true)`](text-input.md#the-keyboard-on-a-phone)
on the root stack to keep the page at full height while typing.

During resizing the host measures and positions the same views. For a vertical scroll with a footer, use `scroll_view(col! { body, view().grow(1), footer }.fill())`. The column fills a short viewport and scrolls when the content needs more space. Use a reactive property for spacing, and reserve `switch_view` for a change of structure. Keying a form by the window dimensions discards its native fields on every resize.

### Keeping a page the same width after a reload

The [starter page](../../tools/rnkit-build/templates/app/src/components/page.rs)
puts 20 units of padding on each side. Inside the padding,
`.fill_width().max_width(480)` lets the parent set the width from the first
layout pass. A button with `.fill_width().height(52)` follows the page as the
window changes size. This also works inside a smaller pane.

The first call to `environment().width()` can return zero before the host
reports its size. A fixed `.width(...)` computed at that point keeps the
initial value. The same applies to `.bind_width(...)` and `.bind_dimensions(...)`
when `rust_native::LIVE_SIZING` is false. This includes screen code running
in the development or update VM. Direct macOS, WinUI and browser builds support
live size bindings. Use native fill, padding and maximum sizes for a
resizable page across all hosts.

### Updating older projects

For projects generated before 0.1.7, merge the [Android activity configuration](../../tools/rnkit-build/templates/hosts/android/src/main/AndroidManifest.xml) to keep the activity alive during rotation. Keep the [iOS root background](../../tools/rnkit-build/templates/hosts/ios/App.swift) when it is already set. A custom [web host](../../tools/rnkit-build/templates/hosts/web/index.html) needs a bounded root and `viewport-fit=cover` for full-bleed content.

## Children

Use `.fill()`, `.fill_width()` and `.fill_height()` to stretch within a bounded parent. A layer fills the space inside the parent's padding and its own insets. In a column use `.fill_width()` and in a row use `.fill_height()`. Use `.grow(1)` to share the main axis with siblings. A later explicit width, height or minimum resets filling on that axis. A previously specified minimum is retained when adding fill. See [fill and fixed bounds](../../scripts/layout/README.md#fill-and-fixed-bounds).

The [color selector](../../examples/counter/src/swatches.rs) uses `.align(Align::End)` on a row for bottom alignment. On a column, start and end follow the reading direction. `.padding_x(8)`, `.padding_y(12)` and `.padding_edges(start, top, end, bottom)` work on stacks and overlays. The last assignment to each edge wins. Padding is measured inside the border.

The [reading preview](../../examples/counter/src/spacing.rs) changes spacing, uniform padding and type size while retaining its native text field. A fixed length requires no subscription. When state changes, only the affected layout or style is sent to the host.

All three containers accept fixed or reactive padding. Bind the same value to every edge with `.padding(edge)`, adjust one axis with `.padding_x(edge)`, or mix values with `.padding_edges(edge, 6, move || edge.get() + 4, 10)`. Each later setting replaces the previous one on the affected edges. See the [live insets example](../../scripts/layout/insets.rs).

```rust
let large = state(|| false);
col! {
    text("Preview").bold().font_size(move || if large.get() { 24 } else { 16 }),
    button("Resize").on_press(move || large.set(!large.get())),
}
.gap(move || if large.get() { 18 } else { 8 })
.padding(move || if large.get() { 16 } else { 10 })
.align(Align::Start)
```

`view()` creates a vertical container. The [appearance tests](../../crates/rust-native-kit/tests/appearance.rs) exercise this pattern with a reactive background. Color changes update the existing surface. A batch ending with the original color emits no paint update.

```rust
use rust_native::prelude::*;

#[screen]
fn card() -> impl View {
    let selected = state(|| false);
    view()
        .padding(12)
        .gap(8)
        .radius(14)
        .background(move || if selected.get() {
            Color::rgb(22, 30, 85)
        } else {
            Color::rgb(47, 85, 230)
        })
        .child(text("Profile").foreground(Color::WHITE))
        .child(button("Toggle").on_press(move || selected.set(!selected.get())))
}
```

The browser test checks three viewport sizes and root fonts of 16, 20 and 32 CSS pixels. On macOS it also runs the AppKit measurement command below and compares all 13 alignment rectangles at the default font size. Label centers and widths have a half-unit tolerance. Font-dependent line heights must fit their rows. This comparison uses logical rectangles and does not measure frame timing.

```sh
cargo run --locked -p counter --example appkit_check -- --layout
```

## Weighted rows and columns

```rust
row! {
    text("Library"),
    spacer(),
    button("Done"),
}.width(264)

row! {
    preview().height(48).grow(1),
    details().height(48).grow(2),
}.gap(6).width(264)
```

Give the row a bounded width or the column a bounded height. Unweighted items keep their intrinsic or explicit size. `spacer()` takes one share. Place `.grow(weight)` last on any direct child of a row or column. Zero leaves a child unweighted. In the second example the remaining 258 units are divided into 86 and 172. A minimum and native control constraints can affect the split when space is tight. Leave the main-axis length unspecified for proportional distribution. Size modifiers on a `#[component]` apply to its root control and do not introduce a parent view.

The native mechanisms are proportional Auto Layout constraints, Android LinearLayout weights, WinUI Grid tracks and CSS flex. Plain WinUI stacks continue to use StackPanel. Launch the [example](../../examples/counter/src/shares.rs) with `--shares` or open `#shares` on the web. A matching adapter is required. Layout flag bit 6 puts a weight in the margins word and bit 7 marks the parent stack.

## Conditional content

```rust
use rust_native::prelude::*;

#[screen]
fn compose() -> impl View {
    let editing = state(|| false);
    let draft = state(String::new);
    col! {
        when(move || editing.get(), move || text_field().value(draft))
            .otherwise(move || text(move || draft.get())),
        button("Switch").on_press(move || editing.set(!editing.get())),
    }
}
```

Use `when(condition, build)` to show or hide a view. Without `otherwise`, the empty region keeps the surrounding sibling gap.

Give the region a size on **both axes** when its contents include a
scrolling pane. A fixed length, a bound length, fill or a weighted share
of the parent supplies that axis. A minimum alone still lets the content
grow. RNKit passes the resulting viewport to the active branch of
`when` or `switch_view`, preserving explicit child lengths and `.intrinsic()`.
Only the scroll area takes the remaining height in this example.

```rust
use rust_native::prelude::*;

#[screen]
fn workspace() -> impl View {
    let open = state(|| true);
    row! {
        when(move || open.get(), || col! {
            scroll_view(col!{}.children((0..300).map(|i| text(format!("Item {i}")))))
                .vertical().fill_width().grow(1),
            text("Footer").height(32),
        })
        .bind_width(move || if open.get() { 240 } else { 0 })
        .fill_height(),
        button("Toggle panel").on_press(move || open.set(!open.get())),
    }
}
```

The bound width above collapses the reserved space on live-sizing hosts.
On hosts that only read the initial width, place the changing structure
inside a keyed region. For a large data set, use `list` to reuse visible rows.

Use `switch_view` to show the view for a value, such as the selected page or a record ID.

```rust
use rust_native::prelude::*;

#[derive(Clone, Copy, PartialEq)]
enum Page { Home, Settings }

#[screen]
fn app() -> impl View {
    let page = state(|| Page::Home);
    switch_view(move || page.get(), move |current| match current {
        Page::Home => button("Settings").on_press(move || page.set(Page::Settings)),
        Page::Settings => button("Home").on_press(move || page.set(Page::Home)),
    })
}
```

The region calls the builder once with the current value. If the value stays equal, it keeps the same child, including its input fields and local state. When the value changes, it disposes of that child and builds a new one. Keep shared state such as the draft above outside the builder. Switching back creates fresh local state. Use `tabs()` to keep separate screens alive.

The runtime evaluates parent selectors before child selectors and writes. A batch returning to the same key leaves the controls intact. Read values that should update without replacement inside property closures. See [regions](../../examples/counter/src/regions.rs) and run `cargo run --release -p counter --example region_cost` to time the Rust portion in isolation.

## Overlapping children

```rust
use rust_native::prelude::*;

#[screen]
fn cover() -> impl View {
    stack! {
        view().min_width(240).min_height(144),
        text("Front cover"),
        button("Edit").at(Alignment::BottomEnd),
    }
    .align(Alignment::Center)
    .padding(12)
    .background(Color::WHITE)
    .radius(16)
}
```

`stack!` places the first child at the back. Its native container fits the largest child along each dimension, plus padding, subject to the declared minimum size and available space. The default position is center. Set a shared position with `.align()`, and use `.at()` on an individual child to override it. Component scopes forward placement to the first native control without adding a wrapper. Use `row!` or `col!` for flow and gaps.

| Start | Center | End |
|---|---|---|
| TopStart | Top | TopEnd |
| Start | Center | End |
| BottomStart | Bottom | BottomEnd |

Start and end follow the reading direction. These are nine discrete positions. The platform handles measurement and hit testing. A child can still have platform-specific behavior, including disabled controls, a custom z position or a native view that intercepts input.

## Precise positions in a stack

```rust
use rust_native::prelude::*;

#[screen]
fn positions() -> impl View {
    let point = state(|| Point::new(8.5, 80));
    stack! {
        text("Cover").position(16, 12.5),
        button("Reset")
            .on_press(move || point.set(Point::new(8.5, 80)))
            .at(Alignment::TopEnd)
            .inset().top(8).end(12)
            .offset(0, -2),
        button("Move")
            .on_press(move || point.set(Point::new(140, 80)))
            .position_by(move || point.get()),
    }
    .min_width(264)
    .min_height(144)
}
```

- Apply sizing, paint and event handlers before layer modifiers. The result goes directly into `stack!` or `.child()` on an overlay.
- `.inset().start(8).top(6).end(8).bottom(4)` reserves space around one child. Any omitted edge is zero. These whole logical lengths contribute to the parent's measured size. The last assignment to an edge wins.
- `.offset(dx, dy)` adds a physical translation after alignment. Positive x goes right and positive y goes down. Multiple offsets add. `.offset_by(move || (dx.get(), dy.get()))` binds the translation to state.
- `.position(x, y)` aligns the child's top-left corner to the physical top-left of the content area and adds the supplied translation. The origin includes parent padding and any child insets. It stays on the left in right-to-left layouts. The native control's unshifted size still participates in measurement. The movement itself leaves the measured size unchanged. Allocate enough space for the whole travel range. Clipping and hit testing outside the parent depend on the host.
- `.position_by(move || point.get())` accepts a closure returning a `Point` or a coordinate pair. Both axes update together. Coordinates are finite signed `f32` logical units and the host may round them to its pixel grid. Non-finite values and overflow panic during construction. Equal points produce no host write.
- The [example](../../examples/counter/src/overlay.rs) moves one button by activation on every platform. Its browser button also demonstrates native pointer capture on a control with keyboard activation. For a custom surface on all platforms, see [Gestures](gestures.md). AppKit updates existing position constraints, UIKit uses a view transform, Android and WinUI set translation, and the browser uses CSS `translate`.

The [overlap example](../../examples/counter/src/overlay.rs) exercises two small controls above a large reset button. Run the AppKit example with `cargo run --locked -p counter --example macos -- --layers`, add `#layers` to the web counter URL, or launch the iOS counter with `-layers`. On Android, `python3 examples/counter/hosts/android/check.py emulator-5554 --layers` checks all three paths with the debug APK installed. On Windows, run the counter with `--layers --check` and again with `--rust --layers --check`.

For adapter authors, `Kind::Overlay` uses create opcode 10. Use `Command::wire_tag()` for transport. The high nibble is 0 outside an overlay, 1–9 for logical alignment, 10 for the physical top left or 15 for a child with insets. Code 15 adds the alignment byte and four little-endian u16 lengths (start, top, end, bottom) after the existing layout word and before the field placeholder. Opcode 11 writes x and y as little-endian f32s. Custom renderers must implement `set_translation`. Use `..Default::default()` in `Layout` literals to default `placement` and `insets`. Rebuild Android and Windows command hosts together with the Rust library. The unbatched JNI create method also takes an insets word.

## Long titles and artwork

The [profile](../../examples/counter/src/profile.rs) keeps a 40-unit avatar and a
64-unit action in a 268-unit row. Two 10-unit gaps leave a 144-unit slot
for the title. The host can draw less than 144 units of text in the slot.
The full string stays on the original label.

```rust
let title = text("A shared notebook with a very long name")
    .font_size(16)
    .font_weight(FontWeight::Semibold)
    .text_align(TextAlign::Start)
    .lines(2)
    .ellipsis()
    .grow(1);
```

Text wraps as often as it takes. Use `.lines(1)` for a single line, `.ellipsis()` to end it with three dots, and an explicit width or
a share of a finite row for predictable breaks. A new `TextStyle` starts at
17 logical units, centered, with regular weight. Use
`.text_style(move || ...)` to change several properties with a single
native write. Font metrics, scale and available weights depend on the host.

Text takes `.background`, `.padding`, `.radius` and `.border` itself, as in `text("New").padding(6).radius(8).background(ACCENT)`. A color with alpha works too: `.background(Color::WHITE.opacity(0.6))`.

Use `.vertical_align(Align::Start)`, `Align::Center` or `Align::End`
to place the line block inside a tall label. For example,
`text("Title").dimensions(192, 64).vertical_align(Align::End)` places
the text at the bottom. `.text_align(TextAlign::Start)` independently
controls the leading edge of each line. Changing the line limit keeps
the explicit box height. A live `TextStyle` can change both axes without
remounting the label. The host still measures and draws the glyphs.

The [cover](../../examples/counter/src/covers.rs) wraps two styled labels in one
accessible action. Containers support a two-stop linear gradient, an inset
border and elevation. A border of 2 with padding of 16 puts the start
of the content area 18 units inside the outer edge. A shadow does not
expand the layout or the action target. Its rendering and clipping are
platform-specific.

```rust
let panel = view()
    .dimensions(252, 112)
    .padding(16)
    .radius(20)
    .gradient(LinearGradient::new(
        Color::rgb(40, 85, 207), Color::rgb(131, 53, 168),
    ).horizontal())
    .border(2, Color::rgb(154, 176, 250))
    .elevation(8)
    .child(text("Winter walks").bold().foreground(Color::WHITE));
let cover = button(panel).label("Change cover");
```

A gradient closure can return `None` to reveal the background. While a
gradient covers the fill, the background closure is not evaluated. The
example switches back and forth on the same controls. Open `#profile`
or `#covers` in the web example to try both.

## Constrain a group inside its parent

Use `.fill_width().max_width(380)` for a form that uses a narrow parent and stops
growing on a wide desktop. Maximum dimensions cap the proposed size. An explicit
minimum wins when the two conflict. `.aspect_ratio(3, 2)` expresses a width to
height ratio. Use one fixed axis when the other should follow it. Two fixed
axes take precedence.

```rust
use rust_native::prelude::*;

#[screen]
fn cover_art() -> impl View {
    let ink = Color::rgb(31, 37, 44);
    let art = stack! {
        view().dimensions(350, 286).background(Color::WHITE),
        text("2026").offset(98, 96),
    };
    stack! {
        fit_box(350, 286, art).max_width(380).max_height(400),
        view().fill().hit_test(false)
            .radius_edges(24, 0, 0, 24).continuous_corners()
            .gradient(LinearGradient::rgba(ink.with_alpha(50), ink.with_alpha(0)))
            .shadow(ink.with_alpha(48), 8, 0, 3),
    }.fill()
}
```

`fit_box` uses the parent's allocated rectangle. It scales the whole design
uniformly about its center, including offsets and text. Give it a bounded
area such as an overlay or a growing slot. Use `.scale()` for visual motion
that should leave the original layout box intact.

`.hit_test(false)` passes pointer input through the entire decorative subtree.
Keep a modal backdrop interactive when it must block the screen below it.
The four radii run clockwise from top left. The shadow arguments are color,
blur, horizontal offset and vertical offset. Positive offsets move right and
down. Continuous corners use the host curve where available, with ordinary
rounded corners elsewhere. The shape and clipping of shadows depend on
the host compositor. Avoid clipping the same layer that draws an outer shadow.

Use the built-in native renderers or the version 7 VM bridge for these options.
The legacy compact `encode` stream does not carry the extra layout fields,
per-corner radii or custom shadows.

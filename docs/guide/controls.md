# Controls

Built-in controls, buttons with icons and their appearance.

## What a control looks like before you style it

A control draws nothing that you did not ask for. `button("Save")` and `text_field()` are plain 17-unit text on every platform, without the box, underline, padding or color that each system would add. The system's own control still handles input.

```rust
text_field()
    .value(name)
    .padding_x(12)
    .height(44)
    .border(1, Color::rgb(210, 214, 222))
    .radius(10)
    .background(Color::WHITE);
```

A button with a background, border, gradient or shadow gets 16 units of space at the sides of its title and 10 above and below. Set `.padding(...)` to change it, or `.padding(0)` to remove it. A side with an exact size gets none.

A switch, slider or progress bar needs a shape to be visible. All platforms use the same one, in neutral gray. Change its color with `.tint(...)`.

iOS fixes the proportions of its switch, so it can be slightly narrower or lower than 44 × 24 there.

## Native choices and pickers

```rust
checkbox("I agree").value(agree);                // State<bool>
radio("Small", 0, size);                         // on while size holds 0
select("City", ["Kyoto", "Paris"], city);        // State<usize>
date_picker("Day", day);                         // State<device::Date>
time_picker("At", time);                         // State<(u8, u8)>
```

| | iOS | macOS | Android | Windows | Web |
| --- | --- | --- | --- | --- | --- |
| `checkbox` | `UIButton` with the system symbol | `NSButton` | `CheckBox` | `CheckBox` | `input` |
| `radio` | `UIButton` with the system symbol | `NSButton` | `RadioButton` | `RadioButton` | `input` |
| `select` | `UIButton` with a `UIMenu` | `NSPopUpButton` | `Spinner` | `ComboBox` | `select` |
| `date_picker`, `time_picker` | `UIDatePicker` | `NSDatePicker` | `Button` with the system dialog | `DatePicker`, `TimePicker` | `input` |

These are the controls of each system, so their shape differs. Add `.border`, `.radius`, `.background` and `.padding` to a select or picker for a box of your own. `.tint(...)` colors the part that is on where the system allows it. macOS keeps its accent color for a checkbox.

## Grids

Use a grid without a key for a small section of a page. A keyed grid has its own viewport and builds only requested rows. [Both examples](../../examples/counter/src/grid.rs) use the same cell renderer.

```rust
use rust_native::prelude::*;

#[screen]
fn examples() -> impl View {
    let page = grid(1..=7).columns(4).cell_size(62, 48)
        .column_gap(8).row_gap(6).render(|n| text(n.to_string()));
    let archive = grid(1..=100_000_u64).key(|n| *n).columns(3)
        .cell_size(84, 60).gap(8).render(|n| text(n.to_string())).height(272);
    let end = archive.handle();
    col! {
        page, archive,
        button("Latest").on_press(move || end.scroll_to_end()),
    }.gap(12)
}
```

- The grid sets cell dimensions. Use a cell large enough for the native control's minimum touch target. Each host measures the rows and aligns the last partial row at the logical start.
- Keyed grids store data and a key index for the entire collection. Use the handle to append, replace or scroll to a key. Use `try_render` to handle invalid geometry or duplicate keys without panicking.
- `width`, `height`, `size` and `dimensions` request fixed dimensions. A later `min_width` or `min_height` returns that axis to native measurement with a lower bound. Units are logical pt, dp, DIP or CSS px.

```rust
use rust_native::prelude::*;

#[screen]
fn editor() -> impl View {
    let sound = state(|| true);
    let volume = state(|| 35_u16);
    let draft = state(String::new);
    col! {
        text_area().placeholder("Notes").value(draft),
        switch("Play sound").value(sound),
        slider("Volume").range(5..=100).value(volume)
            .enabled(move || sound.get()).width(220),
        progress("Current volume").max(100)
            .value(move || if sound.get() { volume.get() } else { 0 }),
    }.gap(12)
}
```

- `spinner()` is the activity indicator of the platform: `UIActivityIndicatorView`, a spinning `NSProgressIndicator`, an indeterminate `ProgressBar` on Android, a WinUI `ProgressRing` and a ring of CSS in the browser. It turns for as long as it is on the screen, so show it with `when` while something loads. `.large()` is the larger of the two sizes, `.tint(color)` its color and `.label("Loading messages")` what a screen reader says. AppKit draws its ring in the color of the system only.
- The strings passed to `switch`, `slider` and `progress` supply accessible labels. Supply visible captions separately. Numeric values are integer ticks. A bound change handler takes over writing the state. Leaving it unchanged rejects the edit and restores the control. Use `initial` on unbound interactive controls.
- `text_area` uses the same editing model as `text_field`. Its default scrollable viewport is 240 × 112. AppKit uses an NSTextView inside NSScrollView, UIKit uses UITextView, Android uses EditText, WinUI uses TextBox and the web uses textarea. Text sent from WinUI to Rust uses LF.
- Launch the counter with `--grid`, `--gallery`, `--levels` or `--notes` on desktop. Use a single dash on iOS, the screen name on Android and a URL fragment in the browser. Virtual grids require the Rust control path on Android and Windows.
- Rebuild the hosts together with the library. The [command format](../../crates/rnkit-renderer/src/commands.rs) uses tag 15 before the id and an extended opcode. Codes 16–18 create the three value controls, 19 sets the value and 20 creates the multiline editor.

## Buttons with icons and other content

`button` takes a title, an icon, or any view that has no control of its own inside.

```rust
use rust_native::prelude::*;

#[screen]
fn toolbar() -> impl View {
    let saved = state(|| false);
    col! {
        button("Save").on_press(move || saved.set(true)),
        button(icon("assets/save.png")).label("Save"),
        button(row! { icon("assets/save.png").size(20), text("Save") }.gap(8))
            .background(Color::rgb(40, 84, 220))
            .foreground(Color::WHITE)
            .radius(14)
            .pressed(|s| s.background(Color::rgb(24, 56, 160)).scale(0.97)),
        button(col! { icon("assets/home.png"), text("Home").font_size(12) }.gap(4)),
    }
    .gap(12)
}
```

- `icon` is an image of which only the shape counts. It is 24 units on each side unless you set `.size(...)`.
- The `foreground` of the button colors every text and icon inside. One with its own `foreground` keeps it. The same goes for the colors of `pressed`, `hovered`, `focused` and `disabled`.
- The text inside names the button for screen readers. Give a button without text a name with `.label("Save")`.
- A button with a title is the titled button of the platform. With a view inside it is the same native button, with your content in place of the title.

A complete card can be one button:

```rust
use rust_native::prelude::*;

#[component]
fn entry(count: State<u32>) -> impl View {
    button(row! {
        text("01"),
        col! { text("Today"), text("Daily journal") }.gap(4),
    }.gap(12))
    .padding(12)
    .min_width(220)
    .min_height(72)
    .radius(16)
    .background(Color::rgb(240, 244, 255))
    .hovered(|s| s.background(Color::rgb(224, 232, 255)))
    .pressed(|s| s.background(Color::rgb(175, 196, 255)))
    .on_press(move || count.inc())
}
```

- `.on_press` handles the native activation, including keyboard and accessibility actions. Moving a finger to scroll can clear the pressed state without activating. Use `.enabled(false)` or `.enabled(move || can_open.get())` to disable the button.
- `.on_interaction` is optional. It reports a `PressState` when pressed, hovered or focused changes. Use it to move something else along with the press, and keep the action in `.on_press`.
- A button cannot hold another button, a text field or a scroll view. Mounting one panics, including through component boundaries. For a card with a separate favorite button, place both as siblings in `stack!`.
- AppKit and UIKit use button subclasses. Android uses a clickable, focusable FrameLayout with the button accessibility class. WinUI uses a Button with custom Content. The browser mounts a `<button>` with an inert child. The [example](../../examples/counter/src/press.rs) and [runtime tests](../../crates/rust-native-kit/tests/button_content.rs) cover content, colors and names.

Adapter authors: `Kind::Pressable` is a button with content. It uses create opcode 14, and gap bit 0 selects interaction reports. The text command updates the accessible name and keeps the child intact.

## Custom appearance and web styles

Pass a value or a state-reading closure to `.background`, `.foreground` or `.radius` on controls supporting that property. The radius decorates an explicit background. One combined paint binding updates the existing surface and skips unchanged results. Constant styles need no state subscriptions. See the [paint tests](../../crates/rust-native-kit/tests/appearance.rs). Use platform options for platform behavior. Direct hosts can also expose the native object through [with_native and bind_native](../native/index.md).

On views implementing `SizeExt`, `.web(...)` targets the actual element. Other targets type-check the closure and skip its body. Static `.class`, `.attr` and `.css` calls append classes, set a trusted string attribute or set an inline CSS property. Use `.class_if` for one conditional class, `.attr_by` for a string attribute and `.css_by` for a state-driven inline style. Bound values update independently. Keep one owner for each inline property. A later native paint can write that property again.

```rust
use rust_native::prelude::*;

#[component]
fn chip(selected: State<bool>) -> impl View {
    button("Pen")
        .background(Color::rgb(235,239,255))
        .foreground(Color::rgb(47,85,230))
        .radius(12)
        .web(|w| w.class("tool")
            .class_if("selected", move || selected.get())
            .attr_by("aria-pressed", move || selected.get().to_string())
            .css_by("--scale", move || if selected.get() { "1.04" } else { "1" }))
        .on_press(move || selected.set(!selected.get()))
}
```

Painted backgrounds, foregrounds, radii and painted button borders accept CSS variables. The Rust values are the fallbacks. These variables inherit through descendants. Scope them to the target selector or reset a variable with `initial` to use the Rust fallback.

```css
.tool { scale: var(--scale); }
.tool.selected {
  --rnkit-background: #14223b;
  --rnkit-foreground: #99f2dd;
  --rnkit-radius: 24px;
  --rnkit-border: 1px solid #426078;
}
```

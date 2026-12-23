# Scrolling

The platform's scroll view, its position and its gestures.

Use `scroll_view(content)` for an already built form, card or toolbar. It hosts one child and the platform owns measurement, gestures and momentum. The default viewport is 300 × 192 logical units, vertical, with indicators enabled. Choose a positive bounded size with `.viewport(width, height)`. For a large collection use [list](lists.md), which already scrolls and recycles rows.

```rust
use rust_native::prelude::*;

#[screen]
fn notes() -> impl View {
    let finished = state(|| false);
    let tools = scroll_view(row! {
        button("Photo"), button("Sticker"), button("Pen"), button("Color"),
    }.gap(8)).horizontal().viewport(208, 48).indicators(false);

    let pages = scroll_view(col! {
        tools, text("Monday").min_height(112), text("Tuesday").min_height(112),
    }.gap(8).padding(8))
    .viewport(264, 188)
    .background(Color::rgb(248, 249, 253))
    .radius(16)
    .ios(|s| s.bounces(false).directional_lock(true).delays_content_touches(true))
    .android(|s| s.over_scroll_mode(OverScrollMode::Never).nested_scrolling(true))
    .macos(|s| s.elasticity(false))
    .windows(|s| s.chaining(false))
    .web(|w| w.class("notes").attr("aria-label", "Week").css("overscroll-behavior", "contain"))
    .on_scroll(move |m| finished.set(m.max_offset > 0 && m.offset == m.max_offset));

    let scroll = pages.handle();
    col! {
        pages,
        button("Top").on_press(move || scroll.scroll_to_start()),
        button("End")
            .background(move || if finished.get() { Color::rgb(153,242,221) } else { Color::rgb(47,85,230) })
            .foreground(move || if finished.get() { Color::rgb(17,35,55) } else { Color::WHITE })
            .radius(move || if finished.get() { 24 } else { 12 })
            .on_press(move || scroll.scroll_to_end()),
    }
}
```

- `.on_scroll` reports changed, clamped whole-unit `offset` and `max_offset` values. `progress()` returns a fraction from 0 to 1, or 0 without travel. `.on_reach_start` and `.on_reach_end` fire once per edge entry. Starting at zero and having zero travel do not trigger pagination. Native scroll reporting is opt-in. Edge callbacks also enable reporting.
- Request `.handle()` inside a screen or component before moving the view. Repeated calls return the same scoped handle. Use `scroll_to(offset)`, `scroll_to_start()` or `scroll_to_end()` for immediate jumps. The last destination in a batch runs after content writes. A handle stops acting when its owner is disposed.
- On iOS and Android, a vertical `scroll_to_end()` keeps the last item in
  view when the keyboard changes the viewport height. Scrolling away or
  requesting another offset releases it. For new messages, request the
  end again after updating the content. A regular scroll view starts at
  the top. See the [mobile layout check](../../scripts/layout/README.md#keep-the-end-of-a-conversation-visible-on-a-phone).
- The [working example](../../examples/counter/src/scroll.rs) uses a horizontal toolbar inside vertical content. Jump to the last day and press the overlaid save button to change its palette and shape. Android also snapshots both offsets when replacing the Activity. Same-axis nested gesture behavior is platform-specific.
- Run `cargo run --locked -p counter --example macos -- --scroll`, open `#scroll` on the counter site or launch the iOS counter with `-scroll`. For the installed Android debug APK use `python3 examples/counter/hosts/android/check.py emulator-5554 --scroll`. Run both `--scroll --check` and `--rust --scroll --check` on Windows.

A button inside a scroll view shows its press at once on iOS and Android, and lets go when the finger starts to scroll. On iOS, `delays_content_touches(true)` brings back the short wait of UIKit, and `can_cancel_content_touches(false)` prevents the scroll view from cancelling a control already tracking a touch. A fast flick can start and end within one control. The native pan recognizer resolves before delivering the touch-up to prevent an unintended button action.

## Ask from a view inside

A row does not always know the handle of the scroll view around it. These modifiers ask the nearest one, which can also be the scroll view that a sheet with a height brings along.

```rust
row! { text(name) }
    .reveal(move || chosen.get() == id)
    .hold_scroll(move || carried.get() == Some(id))
```

| Modifier | Effect |
| --- | --- |
| `.reveal(when)` | Scrolls by the least that brings the view into sight, each time `when` turns true. It waits until the view has its place, so it works for a row that was just added. |
| `.hold_scroll(when)` | Keeps the content still while `when` is true, also under a finger that is already down. Use it for a row that the finger carries. |
| `.scroll_to_start_on(value)` | Goes back to the start each time `value` changes. Use it when another page takes the place of the content. |

Without a scroll view around the view they do nothing. A Mac and Windows have no finger to hold, so `.hold_scroll` does nothing there.

## Pull to load again

`.refresh(refreshing, load)` lets the person pull the content down. `load` runs when they do, and the platform shows its own sign of work for as long as `refreshing` is true.

```rust
#[screen]
fn news() -> impl View {
    let loading = state(|| false);
    let items = state(Vec::<String>::new);
    scroll_view(col! { text(move || items.get().join("\n")) })
        .refresh(
            move || loading.get(),
            move || {
                loading.set(true);
                task(async move {
                    items.set(fetch().await);
                    loading.set(false);
                });
            },
        )
}
```

| Platform | What the person gets |
| --- | --- |
| iOS | the refresh control of the system |
| Android | the swipe-to-refresh layout of AndroidX around the scroll view |
| macOS, Windows, Web | nothing: these have no such gesture, and `load` never runs. Offer a button there. |

A vertical `scroll_view` and a [`list`](lists.md#pull-to-load-again) have it.

## Scroll adapter changes

Rebuild native hosts with the matching Rust library. Custom renderers implement `Renderer::scroll_to` and handle `Kind::Scroll`. The Android and Windows command transports use create opcode 12. Its unused gap field holds horizontal, indicators, observe, Android nested scrolling and Windows chaining in bits 0–4. Bits 5–6 encode Android overscroll as default, always, if content scrolls or never. Opcode 13 carries a little-endian i64 offset with -1 selecting the end. Send observed movement through `Connections::scrolled` and call `save_scroll` before reconnecting a replaceable host, including unobserved panes. Restore offsets after attaching all children. Low-level control authors using `Attributes::foreground` directly now supply `Some(Prop::Fixed(color))` or a dynamic property.

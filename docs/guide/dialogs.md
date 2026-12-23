# Dialogs and sheets

Modal screens that return a typed result.

The [palette example](../../examples/counter/src/dialogs.rs) opens one Rust screen in two ways. `navigation()` belongs to the screen that called it. A child can return an owned value with `finish` or cancel with `back`. Closing the picker leaves the originating controls and their state mounted.

```rust
#[screen(result = &'static str)]
fn picker() -> impl View {
    let nav = navigation();
    button("Mint").on_press(move || nav.finish("Mint"))
}

#[screen]
fn editor() -> impl View {
    let selected = state(|| "Default");
    let nav = navigation();
    col! {
        text(move || selected.get()),
        button("Choose").on_press(move || {
            nav.present(sheet(picker()).title("Cover"))
                .on_result(move |color| {
                    if let Some(value) = color {
                        selected.set(value);
                    }
                })
        }),
    }
}
```

- Use `modal(picker())` for a dialog and `sheet(picker())` for a sheet. Passing the screen directly requests the platform default. `.dismissible(false)` blocks outside taps, system cancellation and equivalent user gestures. A button inside can still call `back()` or `finish(value)`.
- Return a request from an action, explicitly call `.send()` or use `nav.present(picker()).await` in a local future. Awaiting returns `Result<Option<T>, NavigationError>`. Cancellation returns `Ok(None)`. An invalid origin or an already pending request returns `Err(NavigationError::Unavailable)`. Attach a single result consumer. Calling `.on_result(...).await` is a compile error.
- UIKit uses a page or form sheet. AppKit attaches a panel to the parent window. WinUI uses the window's ContentDialog and retains the previous content during nested presentations. On the web, the browser handles the focus boundary with a native dialog.
- Android uses a platform Dialog by default, bottom aligned for sheets. Enable the Kit feature `android-material` for a native, draggable Material sheet. RNKit adds `com.google.android.material:material:1.13.0` through the Android extension. Standalone hosts must include that dependency. Retain the Material theme and JNI-referenced classes when shrinking the APK. The comparison Kotlin host can supply `bottomSheet` and `dragHandle`. See the [debug example](../../examples/counter/hosts/android/src/debug/java/dev/rnkit/CounterSheets.kt). The release sample uses the platform version.

## Choose the mobile sheet size and surface

Set the values on the placement before presenting it. This example opens a
320-point sheet on iOS or a 320-dp sheet on Android. On small screens the
height is capped at 80% of the available space. Taller content can scroll.

```rust
let presentation = sheet(picker())
    .height(320)
    .max_height(SheetHeight::Percent(80))
    .background(Color::rgb(246, 245, 242))
    .grabber(true)
    .dismissible(true);
nav.present(presentation).send();
```

| Option | Effect |
| --- | --- |
| `.height(320)` or `.height(SheetHeight::Points(320))` | Requests a fixed logical height, including the title and handle. |
| `.height(SheetHeight::Percent(60))` | Requests 60% of the available height. Percentages are clamped to 1–100. |
| `.height(SheetHeight::Content)` | Measures the children as they change. |
| `.max_height(420)` | Caps any requested size. Setting only a cap measures content first. |
| `.max_width(420)` | Keeps the sheet that narrow in a wide window, such as a phone on its side or a tablet. It stands at the bottom in the middle. Without it Android stops at 560 dp and iOS decides. |
| `.background(color)` | Colors the native surface, including the area behind the handle. |
| `.radius(26)` | Requests a corner radius in logical units. Omit this on iOS to keep UIKit’s device-matched bottom corners. |
| `.grabber(false)` | Hides the handle. Use `.dismissible(false)` separately to block interactive dismissal. |
| `.floating_grabber(tint)` | Pins a tinted handle above scrolling content on a sized mobile sheet. |

Use `.floating_grabber(Color::rgb(28, 27, 26))` in place of `.grabber(true)` to let a
list scroll below a fixed handle. Set `.background(...)` to the list surface
and choose a tint with enough contrast. A sized sheet supplies the vertical
scroll view and the space for the handle. Pass the rows
directly to the sheet. Adding another scroll view can give both containers
control of the same gesture.

The rows go on behind the bar of the system at the bottom, and the last one
stops above it. When the content changes its height, a sheet that measures
its content follows it.

On iOS the top edge fades into the sheet background with a masked blur. A
title reserves a separate header. Android follows Material: the tinted
handle has its own opaque row and the content scrolls below it.
An unsized sheet uses the regular visible handle. The last call to
`.grabber(...)` or `.floating_grabber(...)` wins.

With `android-material` the sheet is edge to edge. It rises with the
keyboard at its full height and gets shorter only when it would reach the
status bar. Percentages ignore the keyboard. The sheet slides in and out
without fading, and the scrim follows its position.

Plain `sheet(picker())` preserves each platform’s native presentation defaults.
Custom iOS heights require iOS 16 or newer. On iOS 15 the sheet retains the
system medium and large sizes. The Android platform dialog can show a handle,
and Material supplies drag gestures. Desktop hosts retain their native modal
behavior. Applications can also use an in-window overlay on desktop.

Rebuild the native host before using configured sheets or editor fonts.
For an OTA deployment, raise the app's host API requirement and target the
new store build. Earlier hosts cannot interpret the new sheet settings.

## Drawer

Bind the menu and the page to one boolean. Both stay mounted when the menu
closes, so the page keeps its scroll position and local state.

```rust
#[screen]
fn home() -> impl View {
    let open = state(|| false);
    let menu = button("Home").on_press(move || open.set(false));
    let page = button("Menu").on_press(move || open.set(true));
    drawer(open, menu, page).dismiss_label("Close menu")
}
```

The default desktop containers are AppKit’s `NSSplitViewController` and
WinUI’s `SplitView`. They choose the pane width unless you set `.width(300)`.
On iOS the page slides aside to reveal the menu. A full-screen drawer extends
solid backgrounds under the system bars while keeping controls inside the
safe area. On Android the menu slides over the page and Back closes it.

Use `.mode(DrawerMode::Reveal)` or `.mode(DrawerMode::Overlay)` to choose a
layout across platforms. Reveal supports a persistent strip with
`.rail_width(64)`. Overlay accepts a dimming color with `.scrim(color)`.
Use `.edge_width(24)` to limit opening swipes or `.swipe_enabled(false)` to
disable dragging. `.on_open_change(...)` reports user changes from the drawer.
Writing to the bound state does not invoke it.

Rebuild the native host and raise the app’s host API requirement before
distributing a drawer through OTA.

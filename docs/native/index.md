# Platform APIs

Place any view class of a platform in a screen, or borrow the object behind a control of the kit.

The [switch screen](../../examples/counter/src/lib.rs) of the example puts a switch of the platform itself next to a label of the kit: `NSSwitch`, `UISwitch`, `android.widget.Switch`, a WinUI `ToggleSwitch` or an `<input>` element. [The platform part](../../examples/counter/src/platform.rs) has one module per target. Here is the Android implementation.

```rust
use rnkit_android_sdk::android::widget::{
    CompoundButton_OnCheckedChangeListener as Listener, Switch, TextView,
};
use rust_native::{android::native, prelude::*};

pub fn toggle(on: NativeProp<bool>, changed: NativeEvent<bool>) -> Native {
    let displayed = std::rc::Rc::new(std::cell::Cell::new(false));
    let observed = displayed.clone();
    native(move |env, context| {
        let switch = Switch::new_context(env, context);
        let changed = changed.clone();
        let observed = observed.clone();
        switch.set_on_checked_change_listener(Listener::from_fn_local(
            env,
            move |_, _, checked| {
                if observed.replace(checked) != checked {
                    changed.send(checked);
                }
            },
        ));
        switch
    })
    .bind_native(move || on.get(), move |switch: &Switch, on| {
        displayed.set(*on);
        switch.set_checked(*on);
    })
}

pub fn mark(label: Text) -> Text {
    label.with_native(|label: &TextView| label.set_content_description("state"))
}
```

- `native(create)` places any view class of the platform like a built-in control. The platform sizes it. `min_width` and `min_height` apply on top. It lives in `rust_native::macos`, `ios`, `web`, `android` and `windows`.
- `.with_native(|object: &T| ...)` lends the object that the kit created for a view, after its declared properties are set and before its children exist. Mounting panics if the object is not a `T`.
- `.bind_native(value, apply)` does the same again whenever `value` changes. This is how a platform view follows state.
- `updater()` returns the way back for a change that did not start in the kit, such as a listener on a platform view. `update.run(change)` runs the change and shows it. It belongs to the screen or component that asked for it. After that is gone, `run` returns `None` without running the change.
- `macos::on_action` and `ios::on_event` connect a Rust closure to the target and action of a control. `web::listen` does the same for a DOM event, and `windows::on_event` for an event of a WinUI object. The platform object owns the closure. Use the argument of the closure instead of capturing the object, or the two keep each other alive.
- On Android a rotation replaces the Activity. `create` and `with_native` run again for the new view, and `bind_native` applies the current value once.
- On Windows a call into WinUI returns a `Result`, so the closures of `native`, `with_native` and `bind_native` return one too. An error ends `windows::open` with what Windows answered.

The Windows module of the same screen, with the event of the switch named by its method:

```rust
use rnkit_windows_sdk::{
    Microsoft::UI::Xaml::{
        Automation::AutomationProperties,
        Controls::{TextBlock, ToggleSwitch},
    },
    windows_core::HSTRING,
};
use rust_native::{prelude::*, windows::{native, on_event}};

pub fn toggle(on: NativeProp<bool>, changed: NativeEvent<bool>) -> Native {
    let displayed = std::rc::Rc::new(std::cell::Cell::new(false));
    let observed = displayed.clone();
    native(move || {
        let switch = ToggleSwitch::new()?;
        let changed = changed.clone();
        let observed = observed.clone();
        on_event(&switch, ToggleSwitch::Toggled, move |switch, _| {
            if let Ok(value) = switch.IsOn() && observed.replace(value) != value {
                changed.send(value);
            }
        })?;
        Ok(switch)
    })
    .bind_native(move || on.get(), move |switch: &ToggleSwitch, on| {
        displayed.set(*on);
        switch.SetIsOn(*on)
    })
}

pub fn mark(label: Text) -> Text {
    label.with_native(|label: &TextBlock| AutomationProperties::SetName(label, &HSTRING::from("state")))
}
```

Use `#[cfg]` around the imports and calls of one platform. The types come from `objc2-app-kit`, `objc2-ui-kit`, `web-sys`, `rnkit-android-sdk` and `rnkit-windows-sdk`. In the browser `rnkit-web-sdk`, which an app [takes from git](./web.md), has what `web-sys` leaves out: the checkbox of the example gets its `role` from there. On macOS and iOS `rust_native::macos::sdk` and `rust_native::ios::sdk` have what the crates of objc2 leave out. None of this example needs `unsafe` or a file in another language. Implementing an Apple delegate protocol still needs the `define_class!` macro of objc2.


## Hot reload for a platform view

Screens built from the kit's controls already participate in hot reload.
Use a factory when adding a new kind of platform view, such as a map from
a native SDK. The component author declares the factory once outside the
target-specific modules and supplies the implementation for each supported
platform. Any screen can then use the component. Give each instance a
stable key.

The host keeps the platform objects and their callbacks. A supported
property edit updates the existing view. A structural edit replaces the
screen. On macOS, iOS and Android, the host can move an unchanged native
view into the new tree, even when inserting a sibling changes the view's
position. Editing the platform implementation itself requires a native build.

```rust
use rust_native::prelude::*;

#[native_view(version = 1)]
fn toggle(on: NativeProp<bool>, changed: NativeEvent<bool>) -> Native {
    target::toggle(on, changed)
}

#[screen]
fn settings() -> impl View {
    let on = state(|| false);
    toggle(
        NativeProp::new("power", move || on.get()),
        NativeEvent::new(move |next| on.set(next)),
    ).min_width(48)
}
```

- Put the platform imports inside the target module. Use
  `#[cfg(all(target_arch = "wasm32", not(rnkit_vm_guest)))]` for browser
  APIs. Both the web host and the interpreter's screens compile to WebAssembly.
- The first argument is a `NativeProp<T>`. The key must be unique for this
  factory in the window and take 1 to 160 bytes. Use a struct for several
  reactive fields. The value must be cloneable and support serde. Other
  arguments travel once when the control is created. If a replacement
  contains a duplicate key, the current screen keeps running. Correct
  the key and save again.
- Call `changed.send(value)` on the UI thread. It returns false when the
  screen has gone away. An ordinary native build updates synchronously.
  Some switches also notify their listeners when a binding sets the value.
  The Android and Windows examples remember the displayed value so a state
  update cannot trigger a second event.
- Use `native`, `.with_native` and `.bind_native` inside the factory. Apply
  layout, gestures and styling to the result in the screen. Keep platform
  object creation inside the closure passed to `native`. The kit can evaluate
  your factory while validating a screen that never appears.
- Updating a value reconfigures the existing control. The switch above takes
  a `NativeEvent`, so replacing this screen creates a new switch and handler.
  Changing the factory rebuilds the app. Raise the version when the meaning
  of the inputs changes.
  An OTA update needs the matching factory in the installed app, even for a
  screen reached later. Save the [store build record](/ota#check-a-store-build)
  to check factory versions and implementation keys before signing.

A closure attached directly to an arbitrary kit control cannot be sent to the
interpreter. The example applies its optional platform label marker only in
native builds.

## When the same view can stay alive

For example, adding a toolbar button above a map can keep the original map
and its camera. The host compares the window, factory (including version),
key, serialized arguments, current property value and layout. Give each
document a distinct key or pass its identifier as an argument. The host
cannot detect a change of document hidden in a global variable.

The creation and initial configuration closures stay attached to a reused
view. New property changes still reach its bindings. The view can briefly
leave its parent, so a platform surface may still need to handle a resize
or a new drawable.

The host creates a fresh view if a callback such as `NativeEvent` belongs to
the previous screen, if the screen adds effects such as paint or gestures
directly to the view, or if the renderer cannot move it. A new Android
Activity always creates its own view. Use `NativeProp::session` for editing
state that should also survive a fresh mount.

## Keep editing state across a screen replacement

Clone the `NativeProp` before moving it into the platform's `native` closure.
Inside that closure, call `input.session(&document_id, || std::cell::Cell::new(1.0_f32))`
to get a shared zoom value. Use a nonempty owner ID that distinguishes each
document or screen instance. Put related values in a single struct.

The host reuses one `Rc<T>` when the window, factory, version, instance key,
owner and Rust type all match. A rejected screen leaves the current session
alone. Keep platform objects and event handlers out of the session so the new
control can attach its own. Removing the control or restarting the app ends
the session. This mechanism does not persist data across an OTA restart.

## Detach a surface on macOS, iOS and Android

Use `native_with_cleanup` from `macos`, `ios` or `android` when the view owns
a drawing surface or an observation. Return a pair containing the view
and a closure that releases the attachment. The renderer calls it once on
the UI thread while it still holds the view. Moving the same view keeps the
attachment alive. When the host needs a new view, it runs cleanup before
mounting the replacement, even if the OS keeps the old object alive.

For example, an editor can own the document, zoom, history and GPU device.
Each call to `attach` returns a surface that belongs to just one view.

```rust,ignore
macos::native_with_cleanup(move |mtm| {
    let editor = input.session(&document_id, Editor::new);
    let view = make_view(mtm);
    let surface = editor.attach(&view);
    (view, move || editor.detach(surface))
})
```

Draw the current document as soon as the surface is ready and redraw it
when the drawable size changes. Stop frame callbacks in the cleanup action.
Keep the platform view, its surface and its callbacks out of the session.

On Android the creation closure takes `env` and `context`. A JNI local
reference expires when that call returns. Capture a global reference in
the cleanup closure and use `android::sdk::attach` to access it. A
`TextureView` can lose its surface while the view remains mounted. Release
the surface in both the destruction callback and cleanup, taking it from
an `Option` so the second call is harmless. Disconnect listeners before
the Activity goes away. See the [Android example](../../vm/fixtures/native/android.rs).

For a map, read the camera and annotation coordinates from the outgoing
view in cleanup. Store those values in the document session and apply
them when the next view mounts. The [MapKit example](../../vm/fixtures/native/map.rs)
uses a fixed initial frame so the region has a known aspect ratio.

## Finish a stroke before hot reload

On a registered view, call `input.hold_reload()` in the native pointer-down
handler. Keep the returned `rust_native::ReloadGuard` with that contact.
Drop it on up, cancellation or detach. Each contact can hold its own guard.
For a single pen, the contact can own both its points and the guard.

```rust,ignore
struct Stroke {
    id: u64,
    points: Vec<PointerEvent>,
    _hold: rust_native::ReloadGuard,
}

fn start(input: &NativeProp<u32>, down: PointerEvent) -> Stroke {
    Stroke { id: down.id, points: vec![down], _hold: input.hold_reload() }
}
```

The native development host keeps the current view and input recognizer
attached until all guards on mounted views in the window are gone.
`rnkit dev` retries the latest pending screen, taking the state snapshot
after the gesture ends. A newer save supersedes the pending edit. Keep the
guard only while input is active. A forgotten guard delays replacement until
the view goes away. In-place property edits can still apply. This covers a
running native VM preview. Native rebuilds, app restarts, browser previews
and OTA launches are outside the guard's scope.

On macOS and iOS, `watch_pointer(&view, true, receive)` sends batches of
local samples to the host, including the coalesced positions UIKit provides.
`watch_size(&view, changed)` reports the view's bounds in points and display
scale. Use the two functions from `macos` or `ios`. Save both return values
in the cleanup closure and drop them before detaching the surface. Skip
zero bounds during layout. When the size or scale changes, update the layer,
configure the drawable in pixels and repaint the current document. See the
[Metal integration test](../../vm/fixtures/gpu/metal.rs) for a complete
example using one texel per point for reproducible pixel counts.

On Android, `android::watch_pointer(view, true, receive)` delivers Android
motion events in density-independent units, including historical positions.
Passing `true` asks the parent to leave the gesture with this view. The
binding owns the touch and hover listener slots. Keep it until cleanup and
drop it before releasing the surface. Listen for drawable size changes
through the platform surface callbacks.

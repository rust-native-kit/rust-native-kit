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
- Android uses a platform Dialog by default, bottom aligned for sheets. Enable the Kit feature `android-material` and include `com.google.android.material:material:1.13.0` in the APK for a native, draggable Material sheet. Retain the Material theme and JNI-referenced classes when shrinking the APK. The comparison Kotlin host can supply `bottomSheet` and `dragHandle`. See the [debug example](../../examples/counter/hosts/android/src/debug/java/dev/rnkit/CounterSheets.kt). The release sample uses the platform version.

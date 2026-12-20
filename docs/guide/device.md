# Device features

Reach the clipboard, sharing, storage and other system features from shared code.

Call these from a button or another event. The answer arrives in the screen that asked and is dropped when that screen has closed.

```rust
use rust_native::prelude::*;

#[screen]
fn note() -> impl View {
    let saved = state(String::new);
    col! {
        button("Copy").on_press(|| device::clipboard::copy("Hello")),
        button("Save").on_press(|| device::storage::save("note", "Hello")),
        button("Load").on_press(move || {
            device::storage::load("note", move |text| saved.set(text.unwrap_or_default()))
        }),
        button("Share").on_press(|| device::share("https://example.com")),
        text(move || saved.get()),
    }
}
```

| Function | iOS | Android | macOS | Windows | Web |
| --- | --- | --- | --- | --- | --- |
| `clipboard`, `storage`, `open_link`, `toast`, `choose`, `pick_date`, `pick_time` | yes | yes | yes | yes | yes |
| `share` | yes | yes | yes | no | if the browser has it |
| `secrets` | yes | no | yes | yes | no |
| `pick_file` | yes | yes | yes | no | yes |
| `take_photo` | yes | yes | no | no | if the browser has it |
| `notify` | yes | yes | yes | no | if the browser has it |
| `locate` | yes | yes | yes | yes | yes |
| `authenticate` | yes | yes | yes | yes | no |
| `Haptic` | yes | yes | no | no | no |
| `StatusBar` | yes | yes | no | no | no |

`Answer::Unsupported` means that the device or platform does not have the feature. `Answer::Denied` means that the person refused.

## Touch feedback

Call `Haptic::Light.play()` in the handler for a tap. This requests a light
impact on iOS and `KEYBOARD_TAP` on Android. Use `Haptic::Selection.play()`
when the selected value changes. Request feedback once per interaction.
A drawer or a tab bar configured with `.haptics(true)` already requests its
own feedback.

```rust
#[component]
fn tab(title: &'static str, active: State<bool>) -> impl View {
    button(title).on_press(move || {
        Haptic::Light.play();
        active.set(true);
    })
}
```

Hardware support and the device's touch feedback settings determine whether
a person feels the tap. Check the strength on a physical phone.

## Status bar

The bar of the system at the top of a phone shows the clock, the signal and the battery. Its letters follow the light or dark appearance. Choose them when the screen behind the bar has another color, or hide the bar for a picture or a video on the whole screen.

```rust
#[screen]
fn photo() -> impl View {
    on_appear(|| StatusBar::new().light().apply());
    on_dispose(|| StatusBar::new().apply());
    image("assets/night.jpg")
}
```

| Call | The bar |
| --- | --- |
| `StatusBar::new().apply()` | follows the appearance |
| `StatusBar::new().light().apply()` | light letters, for a dark screen |
| `StatusBar::new().dark().apply()` | dark letters, for a light screen |
| `StatusBar::new().hidden().apply()` | hidden |

The bar keeps what was applied last on every screen. On Android a swipe from the top edge shows a hidden bar for a moment. A desktop and a browser have no such bar and ignore the call.

## Toasts of your own

`device::toast` shows one line in the look of the system. A `toaster()` shows any view and lets you choose where it comes from.

```rust
use rust_native::prelude::*;

#[screen]
fn page() -> impl View {
    let toasts = toaster()
        .duration_ms(3000)
        .motion(|m| m.offset(0., 90.).scale(0.9).enter(Animation::spring()));
    stack! {
        button("Save").on_press(move || toasts.show(|| {
            row! { text("Saved").foreground(Color::WHITE) }
                .padding(14).radius(20).background(Color::rgb(22, 26, 38))
        })),
        toasts.layer(Alignment::Bottom).fill(),
    }
}
```

## Permissions

Name what the app uses in `Cargo.toml`. The [permissions guide](permissions.md) lists every name and shows how to add any other entry.

```toml
[package.metadata.rnkit.permissions]
camera = "Take pictures for your diary."
location = "Remember where you were."
biometrics = "Open your diary."
notifications = true
```

Without its line, `take_photo`, `locate` and `authenticate` answer `Answer::Unsupported` on Apple platforms, and the app does not contain their code.

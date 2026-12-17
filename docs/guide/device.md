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

`Answer::Unsupported` means that the device or platform does not have the feature. `Answer::Denied` means that the person refused.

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

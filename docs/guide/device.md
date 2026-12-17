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

## Permissions

The system refuses a feature that the app does not declare.

- iOS: add `INFOPLIST_KEY_NSCameraUsageDescription`, `INFOPLIST_KEY_NSLocationWhenInUseUsageDescription` and `INFOPLIST_KEY_NSFaceIDUsageDescription` to the build settings in `hosts/ios`.
- macOS: add `NSLocationUsageDescription` to `hosts/macos/Info.plist`.
- Android: add `POST_NOTIFICATIONS`, `ACCESS_COARSE_LOCATION` and `ACCESS_FINE_LOCATION` to the manifest in `hosts/android`. `take_photo` opens the camera app and needs no permission.

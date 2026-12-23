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
| `platform`, `development`, `today` | yes | yes | yes | yes | yes |
| `secrets` | yes | yes | yes | yes | no |
| `data_dir`, `SecretStore` (native code) | yes | yes | yes | yes | no |
| `pick_file`, `files().read` | yes | yes | yes | no | yes |
| `files().copy` | yes | yes | yes | no | no |
| `take_photo` | yes | yes | no | no | if the browser has it |
| `notify` | yes | yes | yes | no | if the browser has it |
| `Notice` now | yes | yes | yes | no | if the browser has it |
| `Notice` later | yes | yes | yes | no | no |
| `permission` | yes | yes | yes | no | if the browser has it |
| `open_settings` | yes | yes | yes | yes | no |
| `connection` | yes | yes | yes | yes | online or not |
| `keep_awake` | yes | yes | yes | yes | if the browser has it |
| `locate` | yes | yes | yes | yes | yes |
| `authenticate` | yes | yes | yes | yes | no |
| `Haptic` | yes | yes | no | no | no |
| `StatusBar` | yes | yes | no | no | no |

`Answer::Unsupported` means that the device or platform does not have the feature. `Answer::Denied` means that the person refused.

## Pick a file of any size

`pick_file` and `files().read` give the name and the bytes. There is no limit
on the size, and the screen goes on while the file is read. The bytes need
that much memory, so take a path for a video or a large document:

```rust
device::files().types(["pdf", "docx", "image/*"]).copy(move |answer| {
    if let Answer::Ok(file) = answer {
        opened.set(Some((file.name, file.path)));
    }
})
```

A type is an extension or a MIME type. The person can pick nothing else where
the platform supports that, so check what you got.

The copy is in the folder for temporary files and belongs to your app. Move it
to keep it. The kit removes copies that are older than a day.

## The current host

Use `device::platform()` when the presentation depends on the host. For
example, `device::platform().mobile()` covers iOS and Android. A screen in
the hot reload VM sees its actual host. A normal browser build returns
`device::Platform::Web`. The enum is non-exhaustive.

`device::today()` returns the local calendar date. `date.weekday()` is
zero on Sunday and six on Saturday. Read the date again after resume
if a screen can remain open overnight. `device::development()` reports
the host's debug assertions. Enforce access control in native and server code.

## Native storage

For UI preferences, `device::storage` provides asynchronous save, load
and remove operations. `device::secrets` supplies small secrets to a screen
on supported devices. Keep database keys and other host-only credentials
inside a [native service](api-functions.md#open-a-native-service-once).
The synchronous APIs below can wait on disk access or OS approval.

```rust
use rust_native::device::{self, SecretStore, StorageError};

fn open_database() -> Result<(), StorageError> {
    let app_id = "org.example.reader";
    let dir = device::data_dir(app_id)?;
    let path = dir.join("notes.db");
    let exists = path.try_exists().map_err(|_| StorageError::Unavailable)?;
    let key = SecretStore::new(app_id).database_key("notes", exists)?;
    // Open the database here. Keep the key inside native code.
    Ok(())
}
```

Use a stable app identifier and a separate credential name for each database.
`data_dir` creates a subdirectory of Application Support on Apple platforms,
the app's no-backup directory on Android, or Local AppData on Windows.
`SecretStore` uses Keychain on Apple platforms, Android Keystore with
app-private encrypted records on Android and Windows Credential Manager
on Windows. Browser apps supply a browser storage strategy.

- `get` returns `Ok(None)` for a missing item. An inaccessible store returns an error. `StorageError::NoAccess` means the OS denied access in the current session. On Windows, check that the process runs in the signed-in user’s desktop session.
- `set` replaces a value and `remove` also succeeds for an absent item.
- `database_key` provisions a 32-byte random key encoded as lowercase hex only for a new database. A missing key for existing data returns `StorageError::Missing`. Surface the error and recover the original key before reopening the database.
- Existing Android applications can opt into a [legacy key migration](../native/android.md#native-dependencies-and-storage) for compatible encrypted preferences.
- `get_or_create_key` is for initial provisioning. The initializer serializes competing calls in a single process. Coordinate multiple independent processes separately.

The simulator needs Xcode signing for Keychain. On macOS, a development
identity can avoid repeat access prompts after native rebuilds.
See [development signing](../native/apple.md#development-signing).

## Notifications of the device

```rust
use rust_native::prelude::*;
use std::time::Duration;

device::Notice::new("water", "Water the plants")
    .body("The basil looks thirsty.")
    .link("notes://plants/basil")
    .after(Duration::from_secs(3600))
    .send(|answer| {
        // Answer::Denied after a refusal
    });
device::cancel_notice("water");
```

A second notice with the same name replaces the first. A tap opens the app, and the link reaches [`on_open_url`](navigation.md#opening-a-linked-screen). For a tap that starts the app, an iOS host made before this release needs the call of `rnkit_device_ready` from the [current App.swift](../../tools/rnkit-build/templates/hosts/ios/App.swift) and its line in `App.h`. Name `notifications` under [permissions](permissions.md), or `scheduled_notifications` when you use `after`. Android delivers a later notice within some minutes of its time to save the battery, and keeps it over a restart of the phone.

## Ask before asking

```rust
device::permission(device::Permission::Microphone, move |status| match status {
    device::PermissionStatus::Denied => device::open_settings(),
    _ => {}
});
```

A system shows its question only once. After a refusal only the settings of the system can change the answer.

## Network and screen

`device::connection()` returns a state that follows how the device reaches the network: `Offline`, `Wifi`, `Cellular`, `Wired` or `Other`. It is `None` until the system has answered. Android needs `connection = true` under permissions. A connection does not promise that your server answers.

`device::keep_awake(true)` keeps the screen on, as for a recipe. Call it with `false` in `on_dispose`.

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

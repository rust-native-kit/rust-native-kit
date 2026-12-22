# Push notifications

Your server sends a message through the service of each platform, and a tap on it opens a screen of the app. The `rnkit-push` package gets the token that your server needs, reports messages while the app runs, and hands the link of a tapped message to the app like any other link.

| Platform | Service | What the token holds |
| --- | --- | --- |
| iOS, macOS | Apple Push Notification service | A device token, and whether it belongs to the sandbox |
| Android | Firebase Cloud Messaging | The Firebase installation ID |
| Windows | Windows Push Notification Services | A channel address. Only for an MSIX with an identity from Partner Center |
| Web | Web Push | A subscription of the browser |

For a notification that the device plans by itself, no package is needed. See [`device::Notice`](./device.md).

## Set it up

```toml
[dependencies]
rnkit-push = "0.4"

[package.metadata.rnkit.app]
id = "com.example.notes"
schemes = ["notes"]

[package.metadata.rnkit.permissions]
push = true

[package.metadata.rnkit.android]
google_services = "google-services.json"

[package.metadata.rnkit.vars]
PUSH_WEB_KEY = "BExamplePublicKey"
```

- **iOS**: `push = true` adds the push capability. Turn on Push Notifications for the identifier in Apple's developer portal, and create a key for APNs that your server signs with. `rnkit build ios --signed` for the App Store, ad hoc or enterprise uses the production service. Every other build uses the sandbox. To choose yourself, set `"aps-environment"` under `[package.metadata.rnkit.ios.entitlements]`.
- **macOS**: macOS does not start an app that claims push without a profile. Development builds therefore answer with an error from Apple. For `rnkit build macos --signed`, create a Developer ID profile with push notifications and set `profile = "Notes.provisionprofile"` under `[package.metadata.rnkit.macos]`.
- **Android**: Add an app with your identifier in the Firebase console and download `google-services.json`. The build reads the entry with the identifier of the app, so one file serves every [environment](../start/settings.md) that you added there. Devices need Google Play services.
- **Windows**: Reserve the app in Partner Center and set `identity`, `publisher` and `publisher_name` under `[package.metadata.rnkit.windows]`. A build that did not come from an MSIX with that identity answers `PushError::Unsupported`. Microsoft describes this channel for UWP apps and recommends the notification manager of the Windows App SDK for desktop apps. That one does not work in every self-contained app, which is what the kit builds.
- **Web**: Create a VAPID key pair with your Web Push library and put the public key in `PUSH_WEB_KEY`. The private key stays on your server. Push needs `https`, or `localhost`. On an iPhone the person first has to add the app to the home screen.

## Get the token

```rust
use rust_native::prelude::*;
use rnkit_push::{Event, PushError, Token};

#[screen]
fn alerts() -> impl View {
    let note = state(String::new);
    let events = callback(move |event: Event| match event {
        Event::Token(token) => save_token(token),
        Event::Message(message) => note.set(message.title),
        _ => {}
    });
    on_appear(move || rnkit_push::listen(events));
    col! {
        text(note),
        button("Turn on notifications").on_press(move || {
            task(async move {
                match rnkit_push::register().await {
                    Ok(token) => save_token(token),
                    Err(PushError::Denied) => note.set("Allow notifications in the settings.".into()),
                    Err(error) => note.set(error.to_string()),
                }
            });
        }),
    }
}
```

`register` asks for the permission, so call it from a button the first time. After that call it at every start and send the token to your server again, because a service can replace it. `Token` serializes to JSON with the name of its service:

```json
{ "service": "apns", "token": "8f3c…", "sandbox": true }
{ "service": "fcm", "fid": "cX2…" }
{ "service": "wns", "channel": "https://…notify.windows.com/?token=…" }
{ "service": "web", "endpoint": "https://…", "p256dh": "…", "auth": "…" }
```

`unregister` stops messages to this device, as after a sign-out. `show_while_open(false)` hides messages while the app is open and only reports them, as for the conversation on the screen. A browser shows them in any case.

## Send a message

Put the address of a screen in `link`. A tap opens the app there, through [`on_open_url` and the routes](./navigation.md) that other links use. Use one of the `schemes` or `domains` of the app.

**APNs**: post to `api.push.apple.com`, or to `api.sandbox.push.apple.com` when `sandbox` is true. The topic is the identifier of the app. `link` stands next to `aps`.

```json
{
  "aps": { "alert": { "title": "Mina", "body": "Are you there?" }, "sound": "default" },
  "link": "notes://chat/7"
}
```

**FCM**: use the HTTP v1 API, with the installation ID as `fid`. Send only `data`. The app then shows the message itself, with its own icon, in the same way whether it is open or closed.

```json
{
  "message": {
    "fid": "cX2…",
    "android": { "priority": "HIGH" },
    "data": { "title": "Mina", "body": "Are you there?", "link": "notes://chat/7" }
  }
}
```

With a `notification` part, Firebase shows the message of a closed app. The link still works from `data`. Set `android.notification.icon` to `rnkit_notification` for the monochrome icon of the app.

**WNS**: post the toast to the channel with the header `X-WNS-Type: wns/toast`. Windows opens the link itself, so it needs one of the `schemes` of the app.

```xml
<toast launch="notes://chat/7" activationType="protocol">
  <visual><binding template="ToastGeneric">
    <text>Mina</text><text>Are you there?</text>
  </binding></visual>
</toast>
```

**Web Push**: encrypt this JSON with your library. `link` is an address of the same site. `tag` replaces an earlier message with the same tag.

```json
{ "title": "Mina", "body": "Are you there?", "link": "/chat/7", "tag": "chat-7" }
```

Any other text next to `link` on Apple and Android, or under `data` on the web, arrives in `message.data`. A title and body can be read by the service that carries them, so leave out what should stay private.

## Not included

- Messages that wake a closed app without showing anything. Android runs none of your Rust code for a message while the app is closed.
- Pictures, buttons and replies inside a notification.
- `Event::Message` for a message that the system showed while the app was in the background.

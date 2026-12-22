# rnkit-push

Push notifications for [Rust Native Kit](https://rnkit.dev/) apps through APNs,
Firebase Cloud Messaging, Windows Push Notification Services and Web Push.
[Setup and what your server sends](https://rnkit.dev/guide/push).

```rust,no_run
use rust_native::prelude::*;
use rnkit_push::{Event, Token};

#[screen]
fn alerts() -> impl View {
    let last = state(String::new);
    let events = callback(move |event: Event| match event {
        // Store it on your server again, because the service can replace it.
        Event::Token(token) => send_to_server(token),
        Event::Message(message) => last.set(message.title),
        _ => {}
    });
    on_appear(move || rnkit_push::listen(events));
    col! {
        text(last),
        button("Turn on notifications").on_press(|| {
            task(async {
                if let Ok(token) = rnkit_push::register().await {
                    send_to_server(token);
                }
            });
        }),
    }
}
# fn send_to_server(_: Token) {}
```

A tap opens the app at the link of the message, which reaches `on_open_url` and
the routes of the app like a link from anywhere else.

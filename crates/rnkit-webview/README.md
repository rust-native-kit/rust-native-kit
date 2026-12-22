# rnkit-webview

Web pages inside [Rust Native Kit](https://github.com/rust-native-kit/rust-native-kit) apps, in the web view of each system:
`WKWebView` on iOS and macOS, `WebView` on Android, `WebView2` on Windows and an `iframe` in the browser.

```rust
use rnkit_webview::{Links, WebEvent, WebSource, web_page, web_view};
use rust_native::prelude::*;

#[screen]
fn help() -> impl View {
    let page = web_page();
    let title = state(String::new);
    col! {
        text(title),
        button("Back").on_press(move || drop(page.back())),
        web_view(page, || WebSource::url("https://rnkit.dev"))
            .links(Links::only(["rnkit.dev"]))
            .on_event(move |event| {
                if let WebEvent::Title(now) = event {
                    title.set(now);
                }
            })
            .view()
            .fill(),
    }
}
```

The [guide](https://rnkit.dev/guide/webview) covers messages from the page, scripts and what a browser does not allow.

## License

Licensed under either of [Apache License 2.0](https://github.com/rust-native-kit/rust-native-kit/blob/main/LICENSE-APACHE) or [MIT](https://github.com/rust-native-kit/rust-native-kit/blob/main/LICENSE-MIT), at your option.

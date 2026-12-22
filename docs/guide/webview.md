# Web pages in the app

The `rnkit-webview` package shows a web page or your own HTML as a part of a screen, with the web view of each platform.

| Platform | View |
| --- | --- |
| iOS, macOS | `WKWebView` |
| Android | `android.webkit.WebView` |
| Windows | `WebView2` |
| Web | An `<iframe>`, which can do less. See [In a browser](#in-a-browser) |

To send a person to a website, `device::open_link` is enough and needs no package. Google does not allow its sign-in inside a web view.

```toml
[dependencies]
rnkit-webview = "0.4"
```

## Show a page

```rust
use rnkit_webview::{Links, WebEvent, WebSource, web_page, web_view};
use rust_native::prelude::*;

#[screen]
fn help() -> impl View {
    let page = web_page();
    let title = state(|| "Help".to_string());
    col! {
        text(move || title.get()),
        web_view(page, || WebSource::url("https://rnkit.dev"))
            .links(Links::only(["rnkit.dev"]))
            .on_event(move |event| if let WebEvent::Title(now) = event { title.set(now) })
            .view()
            .fill_width()
            .height(480),
        button("Back").on_press(move || drop(page.back())),
    }
}
```

A page has no size of its own, so give the view one. The source is a function: when a state in it changes, the view loads the new page. `WebSource::html(html)` shows HTML from the app, and `.base(url)` sets where its relative links start.

`page` is a small value that you copy into handlers. It has `back`, `forward`, `reload` and `stop`. They return `WebError::NotShown` while the view is not on the screen.

## Follow the page

| `WebEvent` | When |
| --- | --- |
| `Started { url }` | A page starts to load |
| `Finished { url, back, forward }` | It is loaded. The two flags say whether there is somewhere to go |
| `Failed { url, message }` | The page itself did not load. A missing picture is not reported |
| `Title(text)` | The title changed |
| `Message { text, origin }` | The page sent a message |
| `Outside(url)` | A link that the rule does not keep inside |

## Choose which links stay

- `Links::all()` keeps every web address inside. This is the default.
- `Links::only(["example.com", "*.example.com"])` keeps these hosts inside. `*.` covers the subdomains but not the host itself.
- `.report_only()` hands the other links to you as `WebEvent::Outside` without opening them.

A link outside the rule opens in the browser when it starts with `http`, `https`, `mailto`, `tel` or `sms`. Other addresses are only reported, because a page could start any app with them. A link that asks for a new window opens in the same view.

## Talk to the page

`evaluate` runs JavaScript and returns the last value as JSON:

```rust
button("Count links").on_press(move || {
    task(async move {
        if let Ok(count) = page.evaluate("document.links.length").await {
            links.set(count);
        }
    });
})
```

The page sends a text with `rnkit.postMessage("saved")`, and you receive `WebEvent::Message`. Any page that the view opens can call it, so check `origin` before you act on a message.

When a script throws, you get `WebError::Script` on iOS, macOS, Windows and for your own HTML in a browser. Android answers `null`. Messages on Android need an Android System WebView that supports web message listeners. On an older one the page has no `rnkit` object.

## In a browser

A browser does not let one site reach into another. For an address on another site, `back`, `forward`, `stop` and `evaluate` return `WebError::Unsupported`. `Title`, `Failed` and the link rule do not work, and `reload` returns to the first address. Such a page sends messages with `parent.postMessage("saved", "https://your-app.example")`. A site can also refuse to be shown in a frame.

Your own HTML runs in a sandbox without access to your site. `evaluate`, the title, messages and the link rule work there.

## When the screen closes

The view stops the page and gives its memory back. On Android the page also pauses while the app is behind others. The other systems pause it themselves.

Cookies stay in the store of the app, apart from those of the browser. On Windows they lie under `%LOCALAPPDATA%\rnkit`. Windows 11 includes the WebView2 runtime. An older Windows may need [Microsoft's installer](https://developer.microsoft.com/microsoft-edge/webview2/).

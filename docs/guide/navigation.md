# Navigation

Stacks, tabs, links and separate windows.

## Cover the tab bar or keep it

A detail covers the tab bar and the header on every platform. Turn on shell routing to keep the tab bar on screen, for the whole app or for one detail.

```rust
tab_scaffold(pages, item).shell(true);   // every detail
nav.push(detail(id)).shell(true);        // only this one
nav.push(photo(id)).shell(false);        // cover, inside a shell
```

A detail above a covering one always covers. An iPad keeps its tab bar, which sits at the top.

## Toolbar actions

Use `toolbar_button(asset, label)` for a labeled icon with a default
44-point action area. The iOS adapter creates a system button and uses
glass when UIKit supports it. The other hosts use the supplied template
image. `back_button` uses the back chevron on iOS and handles the Android
system Back action while mounted. Attach it to your existing navigator.

```rust
let nav = navigation();
let back = back_button("assets/arrow-left.png", "Back")
    .on_press(move || { nav.back().send(); });
```

`toolbar_action("Save")` is the main action of the bar, in words. On iOS it is
a prominent system button, of glass where the system has it. The other hosts
draw a filled button. `.tint(color)` sets the color of its surface.

```rust
let save = toolbar_action("Save")
    .tint(Color::rgb(24, 90, 189))
    .on_press(move || keep());
```

Use `.ios_symbol("gearshape")` to prefer a system symbol on iOS and
`.foreground(color)` to tint an icon. `bar_material(active, background)`
provides a non-interactive layer for a scrolling header. It uses thin
material on iOS and the provided color on other hosts. Choose the page
structure, drawer and presentation in the app.

## Transitions

Without a choice every platform plays its own transition.

| Platform | Opening a detail |
| --- | --- |
| iOS | Slides in from the side, with the edge swipe back |
| Android | The animation that the device plays between two activities |
| Windows | Slides up a little while it fades in |
| macOS, web | Shows the next page at once |

Choose one to get the same motion everywhere. Going back plays it in reverse.

```rust
nav.push(detail(id)).transition(Transition::slide_up());
nav.push(detail(id)).transition(
    Transition::custom()
        .enter(|page| page.offset(0.0, 0.2).opacity(0.0))
        .exit(|page| page.scale(0.96))
        .animation(Animation::spring().duration_ms(420)),
);
tab_scaffold(pages, item).transition(Transition::fade()); // the default of an app
```

`slide`, `slide_up`, `fade`, `zoom`, `none` and `platform` are ready to use. In `enter` describe where the new page starts, and in `exit` where the page below ends up. Offsets are fractions of the page, so `offset(0.0, 1.0)` is one full height below. On iOS the edge swipe plays a chosen transition backwards under the finger.

## A custom Back button

Use `rust_native::system_back` to route Android's system Back action to
the same handler as a visible button on the active page. The button keeps
its own styling and accessibility label.

```rust
rust_native::system_back(button("Back").on_press(go_back))
```

If an editor has the keyboard open, test the first Back action with the
keyboard visible and the next action after it closes. A single Back
action should never pop two pages. See [screen transition checks](../transition-testing).

## Stacks, tabs and links

The [chapters example](../../examples/counter/src/chapters.rs) shares one menu handle between ordinary buttons. A tab can also be selected by a custom sidebar or a keyboard command.

```rust
#[screen]
fn home() -> impl View {
    let pages = tabs().tab(0, diary()).tab(1, chat());
    let menu = pages.handle();
    col! {
        row! {
            button("Diary").on_press(move || menu.select(0)),
            button("Chat").on_press(move || menu.select(1)),
        },
        pages,
    }
}

#[screen]
fn diary() -> impl View {
    let nav = navigation();
    button("Open entry").on_press(move || nav.push(entry()).title("Entry"))
}
```

- Use `pages.fill()` in an overlay or `pages.fill_width().grow(1)` in a column with a bounded height. Root stacks, overlays and scroll views fill the page by default. Use `.intrinsic()` to center a container at its fitting size. A single label or button keeps its natural size. See the [resizable pages example](../../scripts/layout/README.md#fill-the-active-page-after-a-resize).
- Use `navigation_stack(home())` for a single stack, or `tabs().tab(key, screen).initial(key)` for independent stacks. Declare the tabs before calling `.handle()`. The handle is copyable. `.selected()` and `.is_selected(key)` are reactive.
- Page changes animate by default. Use `.animated(false)` on `navigation_stack`, `tabs` or `tab_scaffold` to turn every transition off. A change also skips its motion when the system asks for reduced motion.
- The iOS tab scaffold uses UIKit navigation controllers. Embedded iOS stacks use a Core Animation transition scoped to their own bounds. Android uses native slide and fade transitions inside the current Activity. First mount, restoring history and reconnecting a host do not replay transitions. The host's reduced-motion setting takes precedence.
- A tab builds on first selection. A hidden screen retains its state, native controls, scroll position and history. It cannot activate buttons, complete gestures or navigate. Its lifecycle ends when removed, so switching tabs alone does not cancel background tasks.
- `nav.push(screen)`, `nav.replace(screen)` and `nav.reset(screen)` apply to the current tab. Back at a tab root never selects the previous tab. In a nested stack it can return to the enclosing detail. Return requests from an action, call `.send()` or await a typed result. `nav.finish(value)` returns a value and `nav.back()` cancels. A callback cannot write into a disposed owner.
- `.dismissible(false)` blocks system dismissal of a detail. An explicit action can still call `.back()`. A system callback is scoped to its original detail and cannot pop a different one. `Runtime::system_back()` returns false when the OS should handle Back.
- UIKit supports an interactive leading-edge gesture on a detail. AppKit, WinUI and the DOM handle Escape within the window or mount. WinUI also accepts Go Back and gamepad B. Android registers with the system dispatcher on API 33 and above.
- On Android 14 and later, a system back gesture can reveal the retained page from either edge. The preview uses a native overlay when the previous page already has a size. A deep link can create an unmeasured page, in which case only the outgoing content slides. Cancel keeps the draft, focus and route. A key press or disabled animation commits directly. Use the debug APK on a gesture-navigation emulator with animations enabled and run `python3 examples/counter/hosts/android/check.py emulator-5554 --predictive`.
- A custom Activity using the earlier platform callback can forward it to `android::system_back(env, key)`, then call the superclass if it returned false.
- Run the Rust-owned host with `--chapters` on macOS, `-chapters` on iOS, `--rust --chapters` on Windows, `--es screen chapters` on Android or `#chapters` on the Web. Presentation hooks require Rust-owned native views.
- Web tabs leave the URL and browser history untouched unless the owner calls `.browser_history(...)` or the lower-level `web::bind_history`. The [linked pages demo](../../examples/counter/src/links.rs) uses the same retained stacks and screen types.

### Opening a linked screen

Give public tab roots unique application paths. Keep other roots private with `.tab(...)`. Resolve each detail explicitly, including the user's permission to see it.

```rust
#[screen]
fn home() -> impl View {
    let pages = tabs()
        .tab_at(0, "/diary", diary())
        .tab_at(1, "/chat", chat())
        .on_link(|path| match path {
            "/diary/42" => Some(route(0).page(path, entry()).title("Entry")),
            _ => None,
        })
        .browser_history(BrowserHistory::SingleEntry, BrowserAddress::Fragment);
    let menu = pages.handle();
    menu.bind_url("notes", "open");

    col! {
        button("Open shared entry").on_press(move || { menu.open_path("/diary/42"); }),
        pages,
    }
}
```

- Call `menu.open_path(path)` from an action or after the group mounts. A true result means the request was accepted. Use `menu.visit()` in an effect to observe the committed path. With an external history or initial link use `menu.restore_path(path)`. A closed owner, blocked transition or unknown path returns false.
- Pass a decoded absolute application path, up to 4,096 bytes. Encoded separators are rejected. Empty segments, dot segments, whitespace, controls, backslashes, percent signs, queries and fragments are invalid in the decoded path. The native and web helpers use the same path decoder.
- In a new native app, add `schemes = ["notes"]` under `[package.metadata.rnkit.app]`. Call `menu.bind_url("notes", "open")` when building the owning screen to accept `notes://open/diary/42`. Each link is scoped to the receiving window. Register the scheme and check the user's access in the resolver. A scheme alone does not grant permission.
- Use `on_open_url` for custom handling. `link_path(url, "notes", "open")` checks the full scheme and ASCII host, rejects ports and credentials, and decodes one absolute path. The [host example and tests](../../scripts/links/README.md) cover cold launch, running apps, duplicated links, rejected paths, retained tabs and Back.
- The [iOS scene](https://developer.apple.com/documentation/uikit/uiscene/connectionoptions/urlcontexts), [AppKit delegate](https://developer.apple.com/documentation/appkit/nsapplicationdelegate/application(_:open:)) and [Android activity](https://developer.android.com/guide/components/activities/tasks-and-back-stack) in newly generated projects forward incoming addresses. Android uses `singleTop` so the top activity can receive another intent. Windows supports [protocol activation](https://learn.microsoft.com/en-us/windows/apps/develop/launch/handle-uri-activation) and a URL passed as one executable argument. A running instance receives [redirected activation](https://learn.microsoft.com/en-us/windows/apps/windows-app-sdk/applifecycle/applifecycle-single-instance). Unpackaged apps still need an installer to register the protocol. Existing host code is user-owned. Merge the relevant handlers from a fresh project when upgrading.
- Chain `.page(parent_path, parent()).page(path, detail())` to give a cold entry a Back destination at each level. Existing prefixes retain their views and inputs. Reopening the visible path adds no duplicate. For ordinary navigation use `nav.push(entry()).path("/diary/42")` with the same resolver. Pages without a registered path leave the URL alone.
- Place `.browser_history(...)` after the tab and link declarations on one public group per document. It connects both the web development VM and the release site. Native platforms keep their usual back behavior. For an existing web app using `web::bind_history`, use just one of these APIs.
- `BrowserHistory::SingleEntry` keeps the whole group in the current browser entry. Browser Back may leave the app even on a detail. In-app Back follows its own stack. `BrowserHistory::Details` records new details with [pushState](https://developer.mozilla.org/en-US/docs/Web/API/History/pushState). Tab changes use [replaceState](https://developer.mozilla.org/en-US/docs/Web/API/History/replaceState), so an earlier browser entry can still reopen a different tab. Restoring through [popstate](https://developer.mozilla.org/en-US/docs/Web/API/Window/popstate_event) does not create entries.
- `BrowserAddress::Fragment` works with static hosting, including a subdirectory. Try `/?history=single#/diary/42` in the counter demo. With `BrowserAddress::Path`, configure the server to serve `index.html` for public routes, while serving assets at their original paths. The routing starter sets `base_path = "/"` under `[package.metadata.rnkit.web]` in Cargo.toml. This writes a single `<base>` in the generated HTML so nested links load the same Wasm and images. For a static deployment at `/notes/`, use fragment addresses with `base_path = "/notes/"`. The setting locates assets and does not prefix route names. The local CLI preview handles extensionless document paths. Try `/diary/42?history=details&address=path` there. Reload reconstructs the screen. Persist unsaved data separately.

### Independent windows

Use `open_window(screen)` in an input callback. A window has independent
model storage, navigation, input and teardown. To share a specific object,
pass it explicitly to the destination. Keep the weak handle only when the
caller needs to focus or close the new window later.

```rust
use rust_native::prelude::*;

#[screen]
fn notes() -> impl View {
    text("Notes")
}

#[screen]
fn library() -> impl View {
    let latest = state(|| None::<WindowHandle>);
    let nav = navigation();
    col! {
        button("New window").on_press(move || {
            match open_window(notes()).title("Notes").size(560, 420).send() {
                Ok(window) => latest.set(Some(window)),
                Err(WindowError::Unsupported | WindowError::Denied) => {
                    nav.present(sheet(notes())).send();
                }
                Err(error) => eprintln!("{error}"),
            }
        }),
        button("Show notes").on_press(move || {
            if let Some(window) = latest.get() {
                window.focus();
            }
        }),
    }
}
```

- The shorter `.on_press(|| open_window(notes()))` executes the action and
  discards its result. Use `.send()` to decide what to do if a request fails.
  For an external callback, capture `navigation()` while building and call
  `nav.open_window(notes()).send()` on the UI thread. Disposed, hidden and
  transitioning sources receive `WindowError::Inactive`. A recycled cell
  also checks the lifetime of its owning screen.
- `WindowHandle::is_open()` follows the host's native close notification.
  `focus()` and `close()` return whether the host accepted the request. A
  closed handle cannot be reused for a different window. Size is a preference
  in logical units. Window managers can adjust it.
- For a [desktop window](../start/settings.md#desktop-launch-size), chain `.min_size(w, h)`,
  `.max_size(w, h)` or `.resizable(false)`. Each window starts with its own
  policy. Zero or inconsistent dimensions return `InvalidOptions`. The
  browser can request an initial size. Passing interactive resize limits to
  a browser popup or a size-only Windows host returns `Unsupported`.
- The standalone AppKit application and new WinUI projects support independent
  windows. The initial window may close first. When upgrading a Windows host,
  update both `Program.cs` and `entry.rs` together. A custom host can install a
  factory with `Runtime::set_window_opener` before mounting. It holds a
  `WindowLease` until the native close notification.
- The browser host uses [window.open](https://developer.mozilla.org/en-US/docs/Web/API/Window/open)
  in the input event. A blocked popup returns `Denied`. Child windows share
  the original module and end with its lifetime. Only the main document can
  bind browser history. For another independent application session, navigate
  to a public link in a separate document.
- The generated single-scene UIKit and single-activity Android hosts return
  `Unsupported`. The application decides how to present a fallback. See the
  [multi-window fixture and platform tests](../../scripts/multiwindow/README.md).

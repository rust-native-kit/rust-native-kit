# __NAME__

A Rust app made with Rust Native Kit (`rust-native-kit`, imported as `rust_native`). The app's `Cargo.toml` lists its enabled platforms. Shared screen code uses the controls of each platform.

Start at `__ENTRY__`. __INTRO__

## How to work here

1. Look up a name before you use it. Do not guess from other frameworks.
   `rnkit api button --common` prints the real signature, its file and an example.
2. Edit the code in `src/`. `hosts/` holds a small native project for each platform, and rarely needs a change.
3. Run `rnkit check --target __FIRST__ --json`, then `cargo test`. On another build machine, choose a supported target from `package.metadata.rnkit.targets` in `Cargo.toml`.
4. See it. While `rnkit dev` runs, use the `rnkit` MCP server or the same commands in a shell:

| MCP tool | Shell | What you get |
| --- | --- | --- |
| `rnkit_look` | `rnkit look` | A picture of the running app and every view with its text, place, colors and line of code |
| `rnkit_press` | `rnkit press "Save"` | Presses a button like a person, then tells what changed |
| `rnkit_type` | `rnkit type "Email" "a@b.c"` | Puts text in a field |
| `rnkit_set` | `rnkit set "Volume" 40` | Moves a slider, switch or picker |
| `rnkit_network` | `rnkit inspect --target web network --json` | Shows recent HTTP, WebSocket and gRPC metadata from the debug host. Select the running target |
| `rnkit_logs` | `rnkit logs` | Prints of the app, panics and the result of the last reload |
| `rnkit_notes` | `rnkit notes` | What a person marked on the screen in DevTools. Do these first |

Check the log after saving. `Patched` and `Hot reloaded` keep the process running. Native changes can rebuild and restart the app. Look again after each change to the screen, and say which platforms you really saw. To start a session, run `rnkit dev __FIRST__`.

## A screen

Follow the app's existing module structure. In the default starter,
`src/screens/<name>/mod.rs` contains the `#[screen]` entry. Put local
`#[component]` views beside it and shared controls in `src/components/`.
Add `src/models/` for `#[model]` types and their methods and `src/api.rs`
for `#[api]` functions when needed.

```rust
use rust_native::prelude::*;

#[screen]
pub fn counter() -> impl View {
    let count = state(|| 0);
    col! {
        text(move || format!("{} taps", count.get())).font_size(28).bold(),
        button("Add")
            .background(Color::rgb(40, 84, 220))
            .foreground(Color::WHITE)
            .radius(14)
            .on_press(move || count.inc()),
    }
    .gap(16)
    .padding(24)
}
```

- `#[screen]` is a page. `#[component]` is a reusable part with state of its own. Both return `impl View`. A plain `fn` can return a view too.
- The function runs **once**, when the view appears. It does not run again when state changes.
- So a value that changes goes in a closure: `text(move || count.get().to_string())`. `text(count.get().to_string())` shows the first value forever. This is the most common mistake.
- `State` is `Copy`. Use it in many closures with `move` and no `clone()`.

## State

| Need | Write |
| --- | --- |
| Local value | `let n = state(\|\| 0);` then `n.get()`, `n.set(1)`, `n.update(\|v\| *v += 1)` |
| Read a large value | `items.with(\|list\| list.len())` |
| Project one value | `let length = draft.map(\|s\| s.chars().count());` |
| Combine values | `let total = memo(move \|\| a.get() + b.get());` |
| Run code on a change | `effect(move \|\| { let id = selected.get(); ... });` |
| Shared by several screens | `#[model] struct Cart { items: Vec<Item> }`, then `let cart = model::<Cart>();` and `cart.items.get()` |
| Keep it after a restart | `device::storage::save(key, text)` and `device::storage::load(key, move \|text\| ...)` |

Finish a `with` before you write the same state.

Keep each domain in a small `#[model]` with methods. A handler can call `model::<Cart>().add(item)` directly. Read only the fields the view displays. Use `transient_state(String::new)` or `#[model(transient)]` on a field to keep private input and pending flags out of VM snapshots. Use `#[model(handle)]` on a `TaskQueue` field to serialize writes across screens with `queue.push(async move { ... })`.

`rnkit dev --locked` can reload a model's plain inherent methods when the watcher can prove the host does not use them. Host code, including `#[api]` bodies, may require a native rebuild. Read the reason in the dev log.

## Layout

- `col! { a, b }` from top to bottom, `row! { a, b }` along the line, `stack! { back, front }` on top of each other. Children end with a comma.
- `.gap(12)` between children. `.padding(16)`, `.padding_x(16)`, `.padding_y(8)` inside.
- Children sit in the middle. Use `.align(Align::Start)` to move them to the start.
- `.width(200)`, `.height(48)`, `.size(40)`. `.fill()`, `.fill_width()` and `.fill_height()` take the space of the parent. `.grow(1)` shares the rest of a row or column. `spacer()` pushes apart.
- Text wraps. `.lines(1)` keeps it on one line, and `.ellipsis()` ends that line with three dots.
- The content of a screen keeps clear of the clock and the home indicator on its own, and its background reaches the edges. `.edge_to_edge()` on the outer container fills the whole screen. Use `.safe_top()` or `.safe_area()` only to place the edges yourself.
- A long page goes in `scroll_view(col! { ... })`. A long list goes in `list(...)`.
- Sizes are whole logical units, the same on every platform. Numbers are integers: `.padding(16)`, not `16.0`.

## Look

- Nothing is drawn unless you set it. `.background(color)`, `.foreground(color)`, `.border(1, color)`, `.radius(12)`, `.elevation(4)`, `.gradient(...)`, `.clip()`.
- `Color::rgb(40, 84, 220)`, `Color::WHITE`. A color that follows light and dark: `Token::new(light, dark)`.
- `environment()` in a screen gives `width()`, `compact()`, `dark()`, `safe_area()`, `active()` (the app is in front) and `locale()` (`.language()` is `ko`, `.tag()` is `ko-KR`). Read them inside a property closure or an `effect`.
- `StatusBar::new().light().apply()` gives the bar at the top of a phone light letters, `.dark()` dark ones, `.hidden()` hides it and `StatusBar::new().apply()` follows the appearance again.
- Text: `.font_size(17)`, `.bold()`, `.lines(1)`, `.line_height(24)`, `.letter_spacing(0.5)`. `.font("Pretendard")` names a family: list its `.ttf` or `.otf` files under `fonts` in `[package.metadata.rnkit.app]` in Cargo.toml, or name a font of the system. A text takes a background too: `text("New").padding(8).background(color).radius(8)`.
- Keep colors and sizes of the app in one file, such as `src/theme.rs`.

## Buttons, icons and images

```rust
use rust_native::prelude::*;

#[component]
pub fn save(done: State<bool>) -> impl View {
    button(row! { icon("assets/logo.png").size(20), text("Save") }.gap(8))
        .background(Color::rgb(40, 84, 220))
        .foreground(Color::WHITE)
        .radius(12)
        .pressed(|style| style.scale(0.97))
        .enabled(move || !done.get())
        .on_press(move || done.set(true))
}
```

- `button` takes text, `icon(...)` or any view. There is no separate icon button. The content follows the `foreground` of the button.
- A button without text needs `.label("Save")` for screen readers and for tests.
- A button cannot hold another button, a field or a scroll view.
- `scroll_view(content).refresh(move || loading.get(), move || { loading.set(true); /* load, then loading.set(false) */ })` lets the person pull to load again, on iOS and Android. A `list` takes the same `.refresh(...)`.
- A `list` takes rows of several kinds: make the item an enum with heads and rows, give every one a unique key, and return `.into_node()` from each arm of `render`.
- `image(url).on_load(move |ok| loaded.set(Some(ok)))` tells once whether the picture arrived (`true`) or failed (`false`). Keep a `State<Option<bool>>` and show a `spinner()` or a text beside the image meanwhile.
- `image("assets/photo.jpg")` and `icon("assets/name.png")`. List each file under `images` in `[package.metadata.rnkit.app]` in Cargo.toml, or it stays empty. An icon uses only the shape of the file, so give it a transparent background.
- In a library package use `image(asset!("assets/photo.jpg"))` and list the file under `images` in `[package.metadata.rnkit]` of that package. Apps that depend on it bundle the file by themselves.

## Input

`text_field().placeholder("Email").value(email)` binds a `State<String>`. `text_area()` has several lines. `switch("Sound").value(on)`, `slider("Volume").range(0..=100).value(volume)` and `checkbox("Agree").value(agreed)` take the state in `.value`. `select("City", ["Seoul", "Busan"], index)`, `date_picker("Day", day)` and `time_picker("Time", time)` take it as the last argument. `spinner()` turns while something loads: show it with `when(move || loading.get(), || spinner())`. They are the controls of the platform. Do not build your own.

A tap outside an editor releases focus. Give the next editor focus directly when changing fields. Use `.keyboard_overlay(|| true)` on an outer stack to keep the page at full height behind the keyboard. Check focus with `expect_focused()` and `expect_unfocused()` on mounted fields.

## Moving between screens

```rust
use rust_native::prelude::*;

#[screen]
pub fn home() -> impl View {
    let nav = navigation();
    button("Open").on_press(move || nav.push(detail(7)).title("Detail"))
}

#[screen]
fn detail(id: u32) -> impl View {
    let nav = navigation();
    col! {
        text(format!("Item {id}")),
        button("Back").on_press(move || nav.back()),
    }
}
```

- The app root holds `tabs()` or `navigation_stack(home())`. A screen gets its own `navigation()`.
- `nav.present(sheet(screen()))` and `modal(screen())` open above the page.
- The system back gesture, the Back key and browser history work by themselves.

Use `rust_native::system_back(button("Back").on_press(go_back))` for a custom Android Back action. For a sized mobile sheet with scrolling content, `.floating_grabber(tint)` keeps the handle above the content.

## Content that comes and goes

`when(move || open.get(), || panel())` shows a view while the condition holds. `switch_view(move || kind.get(), |kind| ...)` keeps the current child until the value changes, then builds a new one. Keep shared state outside the builder. For a new color, size or text use a closure on the property.

```rust
use rust_native::prelude::*;

#[screen]
pub fn names() -> impl View {
    list(vec![(1_u64, "Ada"), (2, "Grace"), (3, "Linus")])
        .key(|(id, _)| *id)
        .render(|(_, name)| row! { text(*name) }.padding(16))
}
```

The key of a row is a `u64` that stays with the item.

## Motion

`.animation(Animation::spring())` on a view animates the `opacity`, `scale`, `rotation`, `offset_x` and `offset_y` you bind with closures. `Animation::ease_out()` with `.duration_ms(200)` has no bounce.

## Device

Use `device::platform()`, `device::today()` and `device::development()` in shared screens. They refer to the running host even during a VM reload. Use `toolbar_button` and `back_button` with a bundled icon and an accessible label.

Use `device::clipboard::copy`, `device::share`, `device::open_link`, `device::toast`, `device::notify`, `device::locate` and `device::take_photo` for OS actions. Declare permissions in Cargo.toml under `[package.metadata.rnkit.app]`.

## Async work

Call `task(async move { ... })` in an event. It ends with its screen. `latest()` keeps only the newest request. Never block the UI thread. Move heavy work to a `#[worker]` function and `compute`.

## Networks, files and databases

Read the current project's Cargo.toml and the existing API and model
modules first. Preserve the app's backend contract, authentication,
localization and storage. Use an existing domain client if the app has
one. Verify exact names with `rnkit api ApiRequest::json --common --json`
or `rnkit_api`. Read [Networking](https://rnkit.dev/guide/networking.md).

Add only the required features to the existing `rust-native-kit` dependency
in `[workspace.dependencies]`. Preserve the version and other features.
After a manifest edit, refresh the lockfile with `cargo check`, then run
`rnkit check --target macos --locked --json` for an enabled target.

| Feature | Use | Example |
| --- | --- | --- |
| `http` | JSON, uploads and downloads | `API.get("books").label("books.list").json::<Vec<String>>().await` |
| `query` | Shared reads, TTL, invalidation, pagination and rollback | `let titles = cache.query(move \|\| id.get(), api::load_titles);` |
| `websocket` | A server speaking WebSocket | `Socket::new("wss://example.org/live").reconnect(true).start()?` |
| `grpc` | Existing generated tonic 0.14 clients | `let mut books = channel.client(BooksClient::new);` |
| `network` | Read the debug ring from host code | `let page = rust_native::network_events(0, 32);` |

Use `rust_native::prelude::*`. Keep transport imports, pools, tokens and
native dependencies on the host. Screen code owns state and calls
free `#[api]` functions in `src/api.rs`. Their arguments and results
need serde's `Serialize` and `Deserialize`. Use owned DTOs and typed errors.

```rust
use rust_native::prelude::*;

#[cfg(not(rnkit_vm_guest))]
static API: ApiClient = ApiClient::new("https://api.example.org/").timeout(15);

#[api]
pub async fn load_titles(id: u64) -> Result<Vec<String>, ApiError> {
    API.get(format!("shelves/{id}/titles")).label("titles.list").json().await
}
```

- For a one-screen read, start with `resource(key, loader)`. For sharing,
  add `#[model(handle)] titles: QueryCache<u64, Vec<String>, ApiError>` to
  a `#[model]`. Include account, resource ID and filters in private keys.
  Invalidate on writes. Clear on logout and unmount or change the selected
  account. Bind changing rows inside a stable list or scroll container.
- Keep a shared native core in `static Service<T, E>`. Use `Service::new(open)`
  or `Service::with_error(open, map_error)` and
  `service.run(move |client| async move { ... }).await`. Use
  `device::data_dir` and `device::SecretStore` there. For simulators use
  `rust_native::dev::local_server(port)` or `rust_native::dev::local_socket(port)`.
- Create a subscription once per owner. A native `#[api]` function can
  forward `socket.messages::<Event>()` to a
  `Callback<Result<Event, SocketError>>` with `callback.forward(stream)`.
  Native `forward` and `listen` stop on owner disposal or guest replacement.
  Handle lag, invalid data, reconnect and server-side resubscription.
  Web clients consume streams in an app task. Web gRPC needs a gRPC-Web endpoint.
- Use `[target.'cfg(not(rnkit_vm_guest))'.dependencies]` for host-only
  packages that also work on the web. Native-only dependencies belong
  under `[target.'cfg(not(target_family = "wasm"))'.dependencies]`.
  Keep the DTOs shared. A native API or dependency change needs a host
  rebuild. Ship the required native code before OTA screen updates.
- Retry reads only when appropriate. Never replay a write on reconnect.
  Preserve drafts on failure. Keep credentials, user IDs, URLs and bodies
  out of logs and labels. Verify failures, cancellation, a second reader,
  reconnection and logout. Check `rnkit_network` and `rnkit_logs` in the
  running app. The debug clients record automatically without adding
  the `network` feature to the app.

## Tests

```rust
use rnkit_test::TestRenderer;
use rust_native::{Runtime, prelude::*};

#[test]
fn a_press_adds_one() {
    #[screen]
    fn page() -> impl View {
        let count = state(|| 0);
        button(move || format!("{}", count.get())).on_press(move || count.inc())
    }
    let mut ui = Runtime::new(TestRenderer::default());
    ui.mount(page());
    let button = ui.renderer().buttons("0").next().unwrap();
    ui.press(button);
    assert!(ui.renderer().buttons("1").next().is_some());
}
```

## Rules

- Use what the kit has before you write a control yourself.
- Change only what was asked. Keep the native files of the person.
- Never edit files under `target/`, and never commit keys.

More: https://rust-native-kit.github.io/rust-native-kit/llms.txt

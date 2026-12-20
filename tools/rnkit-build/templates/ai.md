# __NAME__

A native app in Rust, made with Rust Native Kit (`rust-native-kit`, imported as `rust_native`). One codebase runs on iOS, Android, macOS, Windows and the web. It is not React, Flutter or a web view. Each view is a control of the platform.

Start at `__ENTRY__`. __INTRO__

## How to work here

1. Look up a name before you use it. Do not guess from other frameworks.
   `rnkit api button --common` prints the real signature, its file and an example.
2. Edit the code in `src/`. `hosts/` holds a small native project for each platform, and rarely needs a change.
3. Check it: `rnkit check --target web --json`, then `cargo test`.
4. See it. While `rnkit dev` runs, use the `rnkit` MCP server or the same commands in a shell:

| MCP tool | Shell | What you get |
| --- | --- | --- |
| `rnkit_look` | `rnkit look` | A picture of the running app and every view with its text, place, colors and line of code |
| `rnkit_press` | `rnkit press "Save"` | Presses a button like a person, then tells what changed |
| `rnkit_type` | `rnkit type "Email" "a@b.c"` | Puts text in a field |
| `rnkit_set` | `rnkit set "Volume" 40` | Moves a slider, switch or picker |
| `rnkit_logs` | `rnkit logs` | Prints of the app, panics and the result of the last reload |
| `rnkit_notes` | `rnkit notes` | What a person marked on the screen in DevTools. Do these first |

Check the log after saving. `Patched` and `Hot reloaded` keep the process running. Native changes can rebuild and restart the app. Look again after each change to the screen, and say which platforms you really saw. If no session runs, ask the person to start `rnkit dev web`.

## A screen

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

## Layout

- `col! { a, b }` from top to bottom, `row! { a, b }` along the line, `stack! { back, front }` on top of each other. Children end with a comma.
- `.gap(12)` between children. `.padding(16)`, `.padding_x(16)`, `.padding_y(8)` inside.
- Children sit in the middle. Use `.align(Align::Start)` to move them to the start.
- `.width(200)`, `.height(48)`, `.size(40)`. `.fill()`, `.fill_width()` and `.fill_height()` take the space of the parent. `.grow(1)` shares the rest of a row or column. `spacer()` pushes apart.
- Long text needs `.lines(0)` and a width, or it stays on one line.
- A long page goes in `scroll_view(col! { ... })`. A long list goes in `list(...)`.
- Sizes are whole logical units, the same on every platform. Numbers are integers: `.padding(16)`, not `16.0`.

## Look

- Nothing is drawn unless you set it. `.background(color)`, `.foreground(color)`, `.border(1, color)`, `.radius(12)`, `.elevation(4)`, `.gradient(...)`, `.clip()`.
- `Color::rgb(40, 84, 220)`, `Color::WHITE`. A color that follows light and dark: `Token::new(light, dark)`.
- `environment()` in a screen gives `width()`, `compact()`, `dark()`, `safe_area()`, `active()` (the app is in front) and `locale()` (`.language()` is `ko`, `.tag()` is `ko-KR`). Read them inside a property closure or an `effect`.
- `StatusBar::new().light().apply()` gives the bar at the top of a phone light letters, `.dark()` dark ones, `.hidden()` hides it and `StatusBar::new().apply()` follows the appearance again.
- Text: `.font_size(17)`, `.bold()`, `.lines(0)`, `.line_height(24)`, `.letter_spacing(0.5)`. `.font("Pretendard")` names a family: list its `.ttf` or `.otf` files under `fonts` in `[package.metadata.rnkit.app]` in Cargo.toml, or name a font of the system. A text has no padding, background or corners of its own. Put it in a stack: `col! { text("New") }.padding(8).background(color).radius(8)`.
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

`device::clipboard::copy`, `device::share`, `device::open_link`, `device::toast`, `device::notify`, `device::locate`, `device::take_photo` and more. Name each permission in Cargo.toml under `[package.metadata.rnkit.app]`, not in the native project.

## Async work

Call `task(async move { ... })` in an event. It ends with its screen. `latest()` keeps only the newest request. Never block the UI thread. Move heavy work to a `#[worker]` function and `compute`.

## Sockets, files, databases

Screens reload inside an interpreter, which has none of these. Put such code into a function marked `#[api]`, in a file of its own such as `src/api.rs`. It may be `async`. Its arguments and result need serde's `Serialize` and `Deserialize`.

```rust
#[api]
pub async fn load_profile(id: u64) -> Result<Profile, String> {
    let reply = reqwest::get(format!("https://api.example.org/profiles/{id}")).await.map_err(|e| e.to_string())?;
    reply.json().await.map_err(|e| e.to_string())
}
```

A function that keeps telling a screen something takes a `Callback<T>` and calls `.call(value)` from any thread until it returns `false`. The screen passes `callback(move |value: T| ...)`.

A package that `rnkit dev` names as not compiling for hot reload goes below `[target.'cfg(not(target_arch = "wasm32"))'.dependencies]` in Cargo.toml, and is named only inside `#[api]` functions.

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

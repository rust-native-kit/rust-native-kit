# Network, files and databases

Mark a function with `#[api]` when it uses the network, a file, a database, a thread, or a Rust library that uses them. Your screens call it like any other function, and they still hot reload.

```rust
use rust_native::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone)]
pub struct Profile {
    pub name: String,
    pub posts: u32,
}

#[api]
pub async fn load_profile(id: u64) -> Result<Profile, String> {
    let url = format!("https://api.example.org/profiles/{id}");
    let reply = reqwest::get(url).await.map_err(|e| e.to_string())?;
    reply.json().await.map_err(|e| e.to_string())
}
```

A screen calls it as written:

```rust
#[screen]
pub fn profile() -> impl View {
    let name = state(String::new);
    col! {
        text(move || name.get()),
        button("Load").on_press(move || {
            task(async move {
                if let Ok(profile) = load_profile(7).await {
                    name.set(profile.name);
                }
            });
        }),
    }
}
```

## Why a mark is needed

While `rnkit dev` runs, and after an [update over the air](/ota), your screens run in an interpreter inside the app. That is what lets a save show up in a second. The interpreter has no sockets, no files and no C libraries.

A function marked `#[api]` stays machine code in the app. The screens send it their arguments, it runs in the app, and its result comes back.

In an app from `rnkit build` the mark does nothing. The function is called directly, at no cost.

## What an `#[api]` function can take and give

| | |
| --- | --- |
| The function | A plain `fn` or an `async fn`, outside any `impl` |
| Arguments | Values, or `&` references to them. Not `&mut` |
| Result | Any value, also a `Result` |
| Types | Whatever serde can write and read: derive `Serialize` and `Deserialize` |

Add serde to your app once:

```toml
[dependencies]
serde = { version = "1", features = ["derive"] }
```

State, views and closures stay on the side of the screens. Pass the values they hold.

## Tell a screen when something happens

A function that watches something, such as a stream from a server, takes a `Callback`. It can call it from any thread, as often as it likes:

```rust
#[api]
pub fn watch_chat(room: String, changed: Callback<Message>) {
    std::thread::spawn(move || {
        for message in connect(&room) {
            // False when the screen is gone: stop.
            if !changed.call(message) {
                break;
            }
        }
    });
}
```

A screen makes the callback and decides what a value does:

```rust
#[screen]
pub fn chat() -> impl View {
    let messages = state(Vec::<Message>::new);
    watch_chat(
        "home".to_string(),
        callback(move |message: Message| messages.update(|all| all.push(message))),
    );
    // ...
}
```

The closure runs on the UI thread, in the order of the calls. The callback ends with the screen that made it. After that `call` returns `false`, and `is_closed()` says the same.

You can pass clones of one callback to several functions. They share one queue.
If a replacement screen fails to start, the current screen keeps receiving
events. A successful reload closes the old callbacks and drops unfinished
`#[api]` futures for the old screens. A thread you started yourself must still
check `call` or `is_closed()`. Reloading cannot undo writes or requests that
have already left the app.

## Keep a package out of the screens

A package that cannot be compiled for the interpreter stops hot reload for the whole app. `rnkit dev` names it:

```text
Hot reload is off: `mio`, which `tokio` brings in, cannot be compiled for hot reload.
Keep `tokio` out of them. In Cargo.toml, move it below
    [target.'cfg(not(target_arch = "wasm32"))'.dependencies]
```

Do what it says, and use the package only inside `#[api]` functions:

```toml
[target.'cfg(not(target_arch = "wasm32"))'.dependencies]
tokio = { version = "1", features = ["net"] }
rusqlite = { version = "0.32", features = ["bundled"] }
```

```rust
#[api]
pub fn count_notes() -> Result<u32, String> {
    let db = rusqlite::Connection::open(path()).map_err(|e| e.to_string())?;
    db.query_row("select count(*) from notes", [], |row| row.get(0))
        .map_err(|e| e.to_string())
}
```

Write the package's name inside the function, as above, or put `use` lines there. A `use` at the top of the file is compiled for the screens too.

A whole module can stay out as well. Only `#[api]` functions may call it:

```rust
#[cfg(not(target_arch = "wasm32"))]
mod database;
```

## Show the device's local time

Use `SystemTime::now()` for a timestamp and `Instant::now()` for elapsed
time. To display the device's local time, let the app look up the offset for
the date you are showing. This also accounts for daylight saving time.

```toml
[target.'cfg(not(rnkit_vm_guest))'.dependencies]
chrono = "0.4"
```

```rust
#[api]
pub fn local_label(seconds: i64) -> Option<String> {
    use chrono::{Local, TimeZone};
    Local.timestamp_opt(seconds, 0).single()
        .map(|date| date.format("%Y-%m-%d %H:%M %:z").to_string())
}
```

Pass Unix seconds to `local_label` from the screen. A direct call to
`chrono::Local` in the interpreter can require browser functions such as
`getTimezoneOffset`. Disabling those features can silently give you UTC.

## What a save does

| You change | `rnkit dev` |
| --- | --- |
| A screen or a component | Shows it in about a second and keeps the state |
| Tests in a file declared only by `#[cfg(test)] mod tests;` | Leaves the running app alone for the standard Rust module layout |
| An `#[api]` function | Builds the app again and starts it |
| A helper shared with an `#[api]` function, even in another file | Builds the app again and starts it |
| A module that is kept out of the screens | Builds the app again and starts it |

`rnkit dev` prints `API code changed (src/api.rs). Building the app again.`
when the changed file may affect the native app.

Use [`dev::state`](/start/hot-reload#keep-a-value-for-sure) to keep a
small, non-sensitive value across these automatic restarts.

In a package with `#[api]`, the kit treats Rust code under `src/` outside
`#[screen]` and `#[component]` functions as potentially shared. Changing a
type, import or helper can trigger a rebuild even if only a screen uses it.
For a reusable section of a screen, use `#[component]` and return `impl View`.
This lets you edit its layout and handlers without restarting the app.

For tests the kit checks the parent module declaration. A file named
`tests.rs` can still contain production code. The kit keeps the conservative
check when a package uses `#[path]` or Rust's `include!`, `include_str!` or
`include_bytes!` macros, since another module may use the same file.
Changes to the declaration itself can still require a build.

The check does not follow dependencies into other packages or track generated
files outside `src/`. Press `R` after changing those.

## Updates over the air

An update changes screens. It cannot change an `#[api]` function, because that is machine code of the app in the store.

`rnkit ota pack` lists the `#[api]` functions that the update calls. With
a [store build record](/ota#check-a-store-build), it also compares their
full keys before signing. The app checks again before showing the update.
If a function is missing or changed, the app keeps the previous screen
and logs `api functions changed` with the name of the function.

Each function's key includes the same shared code checked by `rnkit dev`.
If an older store build included test code in its keys, compare the new
update with the store build record before publishing it.
Ship a new store build when that code changes. Apps built with the older
function-only keys also need a new build to accept updates that call these
functions.

## Rules to remember

- An `#[api]` function runs on the UI thread, like a handler. Long work belongs in an `async fn` that awaits, or in [`compute`](/guide/background).
- An `async fn` runs with the kit's Tokio runtime, so Tokio types work inside it.
- A panic inside an `#[api]` function ends that call. The screen that called it stops, as it does for a panic of its own.

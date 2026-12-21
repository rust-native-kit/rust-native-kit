# API functions, files and databases

Mark a function with `#[api]` when it uses the network, a file, a database, a thread, or a Rust library that uses them. Your screens call it like any other function, and they still hot reload.

For HTTP, add `"http"` to the features of `rust-native-kit`. See
[Networking](./networking.md) for feature selection, request retries,
session refresh, transfers, caching, sockets, gRPC and diagnostics.

```rust
use rust_native::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone)]
pub struct Profile {
    pub name: String,
    pub posts: u32,
}

#[cfg(not(rnkit_vm_guest))]
static API: ApiClient = ApiClient::new("https://api.example.org/").timeout(15);

#[api]
pub async fn load_profile(id: u64) -> Result<Profile, ApiError> {
    API.get(format!("profiles/{id}")).label("profile.read").json().await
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

## Open a native service once

A native app can keep a database, SDK client or connection pool in
`Service<T, E>`. Define it next to the `#[api]` functions in `src/api.rs`.
The first call opens it on a blocking worker. All windows and replacement
screens share the successful result for the life of that process. An
initialization failure leaves the next caller free to retry.

```rust
use rust_native::prelude::*;

#[cfg(not(target_family = "wasm"))]
static DATA: Service<std::path::PathBuf, String> = Service::with_error(
    || device::data_dir("org.example.reader").map_err(|e| e.to_string()),
    |error| error.to_string(),
);

#[api]
pub async fn has_draft() -> Result<bool, String> {
    DATA.run(|dir| async move {
        dir.join("draft.txt").try_exists().map_err(|e| e.to_string())
    }).await
}
```

This example targets the four native hosts. For a browser build, supply a
browser implementation of the function. The screen VM uses the original
host body. It needs only the serializable argument and return types.

Use `Service::new(open)` when your error type implements `From<ComputeError>`.
`with_error` accepts a conversion function for a library error type.
`get().await` returns a shared reference for short, nonblocking calls.
`run` moves the operation to the async runtime. Its inputs, future, result
and error must be `Send`. Dropping the waiter requests cancellation at a
yield point. Reset account-specific data on logout. Opening a service once
does not tie its lifetime to a signed-in user.

Keep platform credentials on the host. [Native storage](device.md#native-storage)
handles system paths and key stores. In a simulator, `rust_native::dev::local_server(8080)`
builds the development URL. Use an explicit endpoint on physical devices.

## Tell a screen when something happens

For a native client that supplies an async stream, give the host a
`Callback<T>`. RNKit forwards values on the UI thread in delivery order
and cancels the subscription when the owner closes. The following example
uses an existing `CLIENT` service whose `unread_counts()` method returns
a `Send + 'static` stream of `u64` values.

```rust
// src/api.rs
#[api]
pub async fn observe_unread(changed: Callback<u64>) -> Result<(), String> {
    let client = CLIENT.get().await?;
    changed.forward(client.unread_counts()).map_err(|e| e.to_string())
}
```

Create the callback in the screen that should receive updates.

```rust
#[screen]
pub fn inbox() -> impl View {
    let unread = state(|| 0_u64);
    let failed = transient_state(|| false);
    let changed = callback(move |count| unread.set(count));
    on_appear(move || {
        task(crate::api::observe_unread(changed))
            .on_error(move |_| failed.set(true));
    });
    text(move || {
        if failed.get() {
            "Unavailable".to_owned()
        } else {
            unread.get().to_string()
        }
    })
}
```

For a custom async receive loop, use
`changed.listen(move |sender| async move { ... })`. Both helpers run on
the native runtime. Closing the owner stops an idle subscription even
while it awaits the next event. A receive loop must yield to support
cancellation.

When an SDK already delivers events on its own thread, pass it a clone
of the callback. Call `changed.call(value)` from that thread. Stop the
sender if the call returns `false` or `changed.is_closed()` is true.
Clones of a callback share one queue.

If a replacement screen fails to start, the current screen keeps receiving
events. A successful reload closes the old callbacks and drops unfinished
`#[api]` futures for the old screens. Reloading cannot undo writes or
requests that have already left the app.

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

Pass Unix seconds to `local_label` from the screen. For today's calendar
date, use `device::today()`. Keep `chrono::Local` in a host function.
In the interpreter it can require browser functions such as
`getTimezoneOffset`. Disabling those features can silently give you UTC.

## What a save does

| You change | `rnkit dev` |
| --- | --- |
| A screen or a component | Updates the running screen when the change is reloadable |
| The body of an ordinary model method used only by the UI | Can reload in the same native process |
| Tests in a file declared only by `#[cfg(test)] mod tests;` | Leaves the running app alone for the standard Rust module layout |
| An `#[api]` function | Builds the app again and starts it |
| A helper shared with an `#[api]` function, even in another file | Builds the app again and starts it |
| A module that is kept out of the screens | Builds the app again and starts it |

Look for `Native rebuild required by` in the development log. When the
watcher can identify the declaration, the message includes its name and
location, such as `#[api] fn load_profile at src/api.rs:83`.

Use [`dev::state`](/start/hot-reload#keep-a-value-for-sure) to keep a
small, non-sensitive value across these automatic restarts.

For a `#[model]` with a unique name, the kit checks plain inherent methods
against native code across the package, including indirect method calls.
Editing only a body that the UI uses can keep the native process.
Changes to the model fields, signatures, trait impls, imports, ordinary
helpers or a method used in native code can trigger a rebuild. Ambiguous
names and indirect source files keep the conservative check.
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

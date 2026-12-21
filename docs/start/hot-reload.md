# Hot reload

Keep the app open while you edit a screen. The terminal tells you whether a save patched a property, replaced the screen code or restarted the native app.

```sh
rnkit dev ios      # or android, macos, windows, web
```

Leave the command running and edit any screen in `src`. This works on simulators, emulators and real phones.

## Try it

Run the app and open a screen. Then change a color, a text or a size and save:

```rust
use rust_native::prelude::*;

#[screen]
pub fn counter() -> impl View {
    let count = state(|| 0);
    button(move || format!("Pressed {} times", count.get()))
        .background(Color::rgb(40, 84, 220)) // change this while the app runs
        .foreground(Color::WHITE)
        .radius(14)
        .on_press(move || count.inc())
}
```

Press the button a few times before you save. The count is still there afterwards.

## What happens after a save

| You changed | What happens | State |
| --- | --- | --- |
| A supported literal color, text, size or padding in a screen or component | The property changes in place, without compiling | Kept |
| A handler or the body of a screen or component | The new Rust code replaces the old code in the open app | Compatible state can be restored. Use a named key for a custom selection |
| A [test-only module](/guide/api-functions#what-a-save-does) in the standard Rust layout | The watcher skips the test edit | Kept |
| An `#[api]` function or [potentially shared code](/guide/api-functions#what-a-save-does) | The native app is built again and started | Compatible `dev::state` values can be restored |
| A dependency, an image, `Cargo.toml` or the native project | The native app is built again and started | Compatible `dev::state` values can be restored |

A compile error leaves the running app as it is. If the new code panics while it starts, the app keeps the last working screen. Fix the code and save again.

Look for `Patched` when a property changes and `Hot reloaded` when the screen
code is replaced. Both keep the process running. Screen construction and
`on_appear` can run again after a `Hot reloaded` message. To play a splash
animation only once, keep a flag in the root screen and check it before
starting the animation.

If the terminal reports `Using native dev`, read the reason in the same
message. A version mismatch can leave screen edits on the native build path.
Compare `rnkit --version` in a new terminal with `rust-native-kit` in the
app's `Cargo.lock`. For example, 0.2 and 0.3 use different inspection protocols.
When a prepared guest connects at launch, the host defers its own first screen so native startup tasks and subscriptions only run once. If the development connection fails, the host can still mount the built-in screen. See [networking](../guide/networking.md) for ownership and cancellation.
For a path dependency, build the CLI from the same kit checkout. Restart
`rnkit dev` after changing CLI versions. An open session still runs the
binary that launched it.

Plain inherent method bodies on an unambiguous `#[model]` can reload
when they are used only by the UI. The watcher and the API key generator
both trace identifiers across the application's source files. A method
called by native code, including through another method, remains part of
the host. Signatures, field declarations, attributed methods and trait
implementations can still require a native rebuild.

If the log says `Native rebuild required by impl` or names a helper,
check the indicated file and line. A package with `#[api]` or
`#[native_view]` can share ordinary Rust code with the native host.
Keep UI-only builders in `#[component]` functions returning `impl View`.
For example, a list can take a model argument and build the rows while
the model keeps the data and its methods. Moving the builder can require
one native rebuild. Subsequent edits inside that component can reload in
the same process.

`rnkit dev macos --locked` keeps hot reload available. The VM uses a
private lockfile for its generated wrapper. The CLI validates package
versions, sources and checksums against the application's lockfile
before compiling. The CLI resolves the VM offline. If that fails, it runs
`cargo fetch --locked --target wasm32-unknown-unknown` on the application
and retries offline. The project lockfile stays unchanged. A missing toolchain or unsupported dependency can
still require a native build.

`Compiling` alone does not tell you whether the app restarted. Look for
`process retained` or a fresh `native launch`. See the
[watcher diagnostics](../devtools.md#understand-a-native-rebuild).

## Keep a value for sure

During an in-place reload, `state` can keep a number, `bool`, `char`, `String`,
or an `Option` of one of those types. For example, a reply selected with
`state(|| None::<String>)` stays selected when you edit the send button.
Clearing the reply keeps it cleared, even if the initializer returns `Some`.
The call must be unique among mounted views and keep the same source
location, initializer path and type.

Use `transient_state(|| false)` for a request in progress and
`transient_state(String::new)` for private input. These values stay out of
VM snapshots. Model fields support the same rule with `#[model(transient)]`.
RNKit resets the pending work, errors and revision of a `TaskQueue` together
when the VM changes. A property patch keeps the existing VM and its tasks.

Use a named value for state that moves between lines.

```rust
use rust_native::{dev, prelude::*};

#[screen]
fn reader() -> impl View {
    let page = dev::state("reader.page", 1, || 1_u32);
    text(move || format!("Page {}", page.get()))
}
```

On an automatic restart, the running screen passes small `dev::state` values
to the next build. Use a unique key and keep the type and version the same.
Raise the `1` when the meaning changes. Only use this for non-sensitive data.
Named values need `Display` and `FromStr`. Automatic `Option` recovery
only applies to in-place reloads.
The [restart limits](run.md) are 8 KiB per value and 64 KiB in total.
Ordinary `state` starts fresh after a restart. Press `R` to reset both.

## What the reloaded code can use

The code of your screens runs inside the open app after a save. It can use the views of the kit, state, navigation, `device`, and `task`, `sleep`, `resource` and `async_action`. During a dev session `compute` and a `#[worker]` run at once on the UI thread; the finished app gives that work to another thread.

`SystemTime::now()` asks the app for the current time. `Instant::now()` uses a monotonic clock so changing the device time leaves timers alone. See [local time](/guide/api-functions#show-the-device-s-local-time) for a `chrono::Local` example.

A library that opens sockets or files, or a database, does not run there. Put the code that uses it into a function marked [`#[api]`](/guide/api-functions). The function stays in the app as it was built, and your screens call it and still reload. A change to such a function builds the app again, and `rnkit dev` says so.

A platform control such as an AppKit switch can participate in hot reload
through [`#[native_view]`](../native/index.md#hot-reload-for-a-platform-view).
The screen and its handlers reload in place. Changes to the registered
factory rebuild the app. Unregistered platform closures can still require a
native build.

## Keys

| Key | What it does |
| --- | --- |
| `r` | Builds the source again and reloads the app, keeping its state |
| `R` | Builds the native app again and starts it fresh |
| `d` | Opens [DevTools](../devtools.md) |
| `q` | Stops the session |

## How it works

`rnkit dev` compiles your screens to WebAssembly and runs them in the app that is already open. The controls on the screen stay native. `rnkit run` and `rnkit build` compile everything to machine code and leave the reload code out.

That makes a dev session slower than the finished app. Measure speed with `rnkit run ios --release`.

[Run and edit an app](run.md) has the details on devices, logs and limits. The same interpreter can also bring [updates to a released app](../ota.md).

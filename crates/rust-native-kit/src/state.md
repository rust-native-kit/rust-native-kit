## Choosing state and work

`state(|| initial)` belongs to the current screen or component. A handle is
copyable, thread-local and non-owning. `.get()` clones the value. Use
`.with(|v| ...)` for a short borrow, `.set(v)` to replace a value,
`.set_if_changed(v)` to suppress equal writes and `.update(|v| ...)` to edit in
place. End all borrows before writing. A late reply can use `.try_set(v)`.

Pass a state or memo handle directly when it already contains the
value a property needs. Examples include `text(title)`, `.enabled(can_save)`,
`.gap(spacing)`, `.foreground(accent)`, `.gradient(fill)`, `.text_style(font)`,
`.opacity(alpha)` and `progress("Pages").value(count)`. The renderer tracks
the same reads as a closure. Keep a closure for formatting or local decisions.
A two-way input such as `text_field().value(draft)` needs a writable state.

Use a model to share data across screens in the same window. `#[model]` turns
fields into state handles. `model::<T>()` shares a default instance and
`model_by::<T>(key)` keeps a keyed one until the root is replaced. A temporary
`scoped_model_by::<T>(key)` is released with its last consumer unless pinned
by `model_by`. Each consumer must acquire its own lease. Another window has
its own store.

```rust
use rust_native::prelude::*;

#[model]
struct Draft {
    message: String,
}

#[screen]
fn compose(room: u64) -> impl View {
    let draft = scoped_model_by::<Draft>(room);
    let length = draft.message.map(|s| s.trim().chars().count());
    let label = length.map(|n| format!("{n} characters"));
    let locked = state(|| false);
    let can_clear = memo(move || !locked.get() && length.get() > 0);
    col! {
        text_field().value(draft.message),
        text(label),
        switch("Lock").value(locked),
        button("Clear").enabled(can_clear)
            .on_press(move || draft.message.set(String::new())),
    }
}
let _ = compose(7);
```

## Model methods and ordered saves

Use one model for each independent piece of state. Read it in a builder,
a button handler, a property binding or a UI task. RNKit resolves the
model in the window that created the callback. A worker or a native
service receives owned data. Keep `scoped_model_by` in the builder so
RNKit knows when its last consumer goes away.

```rust
use rust_native::prelude::*;

#[model]
struct Profile {
    name: String,
    #[model(transient)]
    invitation: String,
    #[model(handle)]
    saves: TaskQueue,
}

impl Profile {
    fn rename(self, name: String) {
        self.saves.push(async move {
            save_name(name.clone()).await?;
            self.name.set(name);
            Ok::<(), String>(())
        });
    }
}

#[api]
async fn save_name(name: String) -> Result<(), String> {
    // Supply the native persistence operation here.
    Ok(())
}

#[screen]
fn editor() -> impl View {
    let profile = model::<Profile>();
    col! {
        text(profile.name),
        button("Rename").on_press(|| model::<Profile>().rename("Lee".into())),
        text(move || profile.saves.error().unwrap_or_default()),
    }
}
let _ = editor();
```

An ordinary field becomes a `State<T>`. Use `#[model(transient)]` to keep
a field out of hot-reload snapshots. The equivalent for a local value
is `transient_state(String::new)`. Both keep their value while their owner
is mounted and use the initializer again after a VM replacement.

The optional `#[model(handle)]`
keeps a copyable handle with its own state, initialized with `Default`.
A queue in a shared model can finish saving after a child sheet closes.
Use `task_queue()` in the sheet itself when closing it should cancel the work.

`push` runs futures in submission order. `is_pending` tracks all outstanding
work. `clear` drops only queued jobs. A failed job records an error and
the next one can run. Compare `revision()` before and after a read if a
later write would make that result stale. Replacing the root drops the
queue. A committed external write may still take effect.

## Computed values

A single cheap expression can live in the property closure. To cache a
read-only calculation, use `state.map(|value| ...)` for one input and
`memo(move || ...)` to combine inputs. Both return a `Memo<T>` and track
the values read during each calculation. You can chain `.map()` on a memo.
The closure receives a reference, so even large inputs need no clone.
The result must be owned and implement `PartialEq`.

Create each memo once in a screen, component or model builder. It runs on
first use and shares the result until an input changes. A read before
the end of an input handler sees the latest values. An unchanged result
can change its own subscriptions without waking its consumers.

Declare `effect` once in a builder when a change needs to reach another
system. It runs after mounting and after the batch's properties and commands
have been handed to the renderer. A returned closure runs once before
repeating or on removal. A hidden tab can remain mounted. An effect
tracks only synchronous reads during its body. `untracked` reads a snapshot
and does not bypass the prohibition on writing from a property calculation.

```rust
use rust_native::prelude::*;

fn subscribe(_room: u64) -> impl FnOnce() { || {} }

#[screen]
fn room_view() -> impl View {
    let room = state(|| 1_u64);
    effect(move || subscribe(room.get()));
    button("Next room").on_press(move || room.inc())
}
let _ = room_view();
```

A cycle that runs an effect more than 64 times in one update fails with its
declaration site. Avoid writing back to a dependency in an effect. Use
`memo` for computed values. Asynchronous boundaries start another update.

### Keyed reads and explicit actions

```rust
use rust_native::prelude::*;

#[screen]
fn search() -> impl View {
    let term = state(String::new);
    let result = resource(
        move || term.with(|s| s.trim().to_owned()),
        |query| async move { Ok::<_, String>(query.to_uppercase()) },
    );
    let save = async_action(|value: String| async move { Ok::<_, String>(value) });
    col! {
        text_field().value(term),
        text(move || result.with(|s| match s {
            AsyncState::Ready(value) => value.clone(),
            AsyncState::Failed(e) | AsyncState::Interrupted(e) => e.clone(),
            AsyncState::Pending => "Searching".to_owned(),
            AsyncState::Idle => String::new(),
        })),
        button("Retry").on_press(move || result.reload()),
        button("Save").enabled(move || !save.is_pending()).on_press(move || {
            if let AsyncState::Ready(value) = result.get() {
                save.run(value);
            }
        }),
    }
}
let _ = search();
```

- `resource(key, load)` fetches on mount and after a key change. Keys
  implement `PartialEq + Clone`. A new request supersedes the old one.
  `.reload()` requests the same key again, once per batch.
- `async_action(load)` is initially idle. `.run(input)` returns false when a
  request is pending or the owner is gone. `.restart(input)` replaces it.
  For independent requests use `task` and an application-specific ordering policy.
- Both accept futures returning `Result<T, E>`. `.with(...)` works without
  cloning either type. A loader failure preserves `E`. Task infrastructure
  failures use `Interrupted`. A request in progress has no previous value.
- `.cancel()` returns a pending operation to idle. Removal drops pending work.
  Cancellation can discard a stale reply even if its wake was already queued.
  A remote server may already have processed the request. Protect externally
  visible writes with the service's own deduplication or transaction rules.
- The UI executor constructs and polls the loader. Keep synchronous work short
  and offload heavy computation with `compute`.

A memo handle, like a state handle, stays on its UI thread.

```compile_fail,E0277
use rust_native::Memo;
fn sendable<T: Send>() {}
sendable::<Memo<String>>();
```

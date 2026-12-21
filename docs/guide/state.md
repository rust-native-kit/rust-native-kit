# State

State, memos, effects and shared models. A change updates only the properties that read it.

<!--@include: ../../crates/rust-native-kit/src/state.md-->

## Examples

Bind the value a property needs with `text(title)` or
`button("Save").enabled(can_save)` when it already lives in state or a
memo. The [note example](../../scripts/fields/README.md) also exercises
native text editing through a shared Rust test.

Read the [state and async guide](../../crates/rust-native-kit/src/state.md) for
component state, models scoped to a room, cached selectors and cleanup.
The [seasonal bookshelf](../../examples/counter/src/lookup.rs) uses
`resource(key, load)` to keep only the latest search result and
`async_action(save)` to ignore a second save while the first is pending.
Open `#lookup` on the Web or use `--lookup` in the macOS example.
The catalog and its deliberate response delays run locally.

Use `cargo run --release -p rust-native-kit --example memo_cost` to compare
subscriptions and unrelated changes with 1, 256 and 4,096 items. This measures
Rust with a test renderer. The timing excludes system layout and display.

## Runtime rules

- Each `Runtime` owns one window. `mount` replaces the root. Builders run when their instance is attached. Ordinary helper functions share their caller's lifetime.
- `state` belongs to the building screen or component. `State<T>` is a copyable, UI-thread-only handle. Use `get` to clone, `with` to read by reference, `set` to replace and `update` to edit in place. Finish borrowing before writing. After removal, `try_with` returns `None` and `try_set` returns the unused value.
- A property closure subscribes to the states it reads. Writes schedule affected properties once per batch. Recalculation reconciles dependencies before comparing the result with the last host value. An unchanged value skips the host write.
- `press` flushes automatically. Use `batch` for multiple inputs and `flush` after writes or requests made outside an event. A batch defers rendering, without rolling back state mutations. App code outside an event uses `updater()`.
- The [shared model example](../../crates/rust-native-kit/tests/models.rs) uses `#[model]` on a named struct. Each ordinary field becomes an independent `State` initialized from `Default`. Use `#[model(transient)]` on a field to start it fresh at every screen VM replacement. Use `#[model(handle)]` for a copyable composite handle such as `TaskQueue`. `model::<T>()` shares one instance within the mounted root. `model_by::<T>(key)` distinguishes keys by type and value. Replacing the root drops its models. For rooms that should expire earlier, each consumer calls `scoped_model_by::<T>(key)` in its builder. Closing the last consumer releases its model. A call to `model_by` pins that key until the root is replaced. Copying a state handle does not extend its lifetime. The example uses individual handles for existing messages. The [list handle](lists.md) can insert, remove and reorder records by key.
- A [result screen](../../crates/rust-native-kit/tests/screen.rs) uses `#[screen(result = T)]` and a local `navigation()` handle. Return `nav.finish(value)` from a button or call `.send()`. The first accepted request completes the screen at the batch boundary. `.on_result(...)` receives `Some(value)` on completion or `None` on cancellation. See [navigation](navigation.md) for native stacks and presentations.

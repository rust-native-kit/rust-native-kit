# Background work

Async tasks owned by a screen, and calculations off the UI thread.

The [palette preview](../../examples/counter/src/work.rs) uses one declaration for all five hosts. Try `--work` on macOS, `--rust --work` on Windows or `/#work` on the web. Choose several previews quickly. The final selection wins.

```rust
use rust_native::prelude::*;
use std::time::Duration;

#[worker]
fn average(bytes: Vec<u8>) -> u64 {
    let n = bytes.len().max(1) as u64;
    bytes.into_iter().map(u64::from).sum::<u64>() / n
}

#[screen]
fn preview() -> impl View {
    let value = state(|| 0_u64);
    let request = latest();
    col! {
        text(move || value.get().to_string()),
        button("Average").on_press(move || {
            request.run(async move {
                sleep(Duration::from_millis(80)).await;
                value.set(compute(average, vec![5, 7, 9]).await?);
                Ok::<(), ComputeError>(())
            }).on_error(|error| eprintln!("{error}"));
        }),
    }
}
```

- Call `task(async move { ... })` inside a builder, appearance hook, event or updater. The first poll follows the current event. The future resumes on its original UI thread and can hold UI state. Each synchronous section must be short. Return `()` or `Result<(), E>` with a displayable error. A task spawned by a task inherits the same scope.
- Dropping a handle lets the operation continue. Use `cancel()`, `status()`, `is_finished()` and `error()` to manage one operation. `latest()` replaces the previous request of that group. Removing a component cancels its outstanding futures before disposal hooks. A mounted hidden tab keeps its owner. Cancellation cannot undo writes to another service.
- Native builds lazily share a Tokio multithreaded runtime. A host can call `rust_native::install_runtime(handle)` before the first task to supply a running multithreaded runtime with time and I/O enabled. Independent CPU work goes through `spawn_blocking`. A process-wide limit of one to four jobs and 64 queued requests leaves normal asynchronous file operations independent. A running job holds its permit until it exits. Long loops can check `worker_cancelled()`. These limits are provisional.
- For portable work use `#[worker]` on a safe, synchronous, single-argument function of owned values. Use a tuple or a struct for multiple inputs. Inputs and outputs must be `Send` on native hosts and support Serde on the web. The generated constant also exposes `.call(input)` for unit tests. Native-only code may supply a plain function or a `Send` closure to `compute`.
- The web build emits `rnkit-worker.js`. Serve it alongside the generated HTML and `pkg/` directory. A worker receives a compiled Wasm module, an export name and a transferable buffer. Raw byte vectors bypass serialization. Other types use Postcard. Up to two workers serve one page. Cancelling running work terminates that worker. A blocked worker or a full queue reports an error. The UI thread never takes over a worker calculation.
- Platform dispatchers coalesce wakes, poll at most 32 initially ready signals per turn, check a 2 ms budget between polls and group renders per window. The budget cannot interrupt a single slow poll. Custom test renderers can drive one turn with `rust_native::dispatch::drain()` and then call `Runtime::flush()`. A custom event loop installs a thread-safe notification with `dispatch::install` that queues `drain` on the original UI thread.

## Children at the edge

A radius rounds the box, not what lies inside it. Add `.clip()` to cut the children at the rounded edge.

```rust
stack! { image("assets/cover.jpg").dimensions(240, 160) }
    .radius(20)
    .clip();
```

Apple platforms cut the shadow of the same box as well. Put `.elevation(...)` on a box around it.

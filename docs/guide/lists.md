# Lists

Long lists that keep their reading position while rows are added, removed and resized.

[The history example](../../examples/counter/src/lib.rs) places a list of 100,000 messages next to a bound text field. The list owns the records and an index of unique `u64` keys. Each platform requests rows as it realizes them. Return a String or a static string slice to write directly to a recycled native label. Return a View for a tree of interactive controls. The renderer may run more than once and must leave the list data unchanged during construction.

```rust
use rust_native::prelude::*;

#[screen]
fn chat() -> impl View {
    let messages = list(100..100_100u64)
        .key(|id| *id)
        .render(|id| format!("Message {id}"))
        .preserve_scroll_position(true)
        .follow_end(Follow::WhenAtEnd);
    let handle = messages.handle();
    col! {
        messages,
        button("Latest").on_press(move || handle.scroll_to_end()),
    }
}
```

Use `.follow_end(Follow::WhenAtEnd)` for incoming messages. When a user sends a draft, call `handle.append_with_follow([message], Follow::Always)?` to reveal it even from the middle of the conversation. The native adapter receives one insertion and its target offset. The next ordinary `append` still follows the list's original policy. `Follow::Never` keeps the current offset and is the default.

The viewport defaults to 300 × 192 logical units. Set its initial dimensions with `.min_width()` and `.min_height()`. Rows start at 48. Set `.row_height(76)` between `.key(...)` and `.render(...)` to change the initial height for existing and inserted records. `set_height(key, height)` applies a late measurement. The handle holds a weak reference. Use `try_render` to handle duplicate initial keys as errors.

| Task | List handle |
| --- | --- |
| Load pages | `prepend(items)`, `append(items)` |
| Reveal a local send in one list update | `append_with_follow(items, Follow::Always)` |
| Insert next to a key | `insert_before(key, items)`, `insert_after(key, items)` |
| Edit an existing record | `replace(key, item)` with the same key |
| Reorder a row with its measured height | `move_before(key, target)`, `move_after(key, target)` |
| Remove a record or empty the list | `remove(key)` returns the item, `clear()` discards all |
| Navigate | `scroll_to_start()`, `scroll_to_key(key)`, `scroll_to_end()` |

## Pull to load again

`.refresh(refreshing, load)` lets the person pull the list down, as on a [scroll view](scrolling.md#pull-to-load-again). `load` runs when they do, and the platform shows its own sign of work for as long as `refreshing` is true.

```rust
#[screen]
fn inbox() -> impl View {
    let loading = state(|| false);
    let mail = list(0..20u64).key(|id| *id).render(|id| format!("Mail {id}"));
    let rows = mail.handle();
    mail.refresh(
        move || loading.get(),
        move || {
            loading.set(true);
            let rows = rows.clone();
            task(async move {
                let newer = fetch().await;
                let _ = rows.prepend(newer);
                loading.set(false);
            });
        },
    )
}
```

iOS and Android have the gesture. A desktop and a browser have none and never call `load`.

## Sections

A list takes rows of several kinds, each with its own height. Put the heads of the sections into the same data as the rows, and render each kind in its own way.

```rust
enum Line {
    Head(u64, &'static str),
    Item(u64, &'static str),
}

fn menu(lines: Vec<Line>) -> impl View {
    list(lines)
        .key(|line| match line {
            Line::Head(key, _) | Line::Item(key, _) => *key,
        })
        .render(|line| match line {
            Line::Head(_, name) => row! { text(*name).bold().font_size(13) }.padding(6).into_node(),
            Line::Item(_, name) => row! { text(*name) }.padding(12).into_node(),
        })
}
```

Keys are unique in the whole list, heads included. `.into_node()` gives the two kinds of rows one type. A head scrolls away with its rows: it does not stay at the top of the list.

For authors of custom list adapters, `Change::Append.follow` now carries
`Follow`. Handle `Never`, `WhenAtEnd` and `Always` in the same update that
applies the rows. For `WhenAtEnd`, use the viewport position before the
insertion.

Insertions keep iterator order. A missing reference key or duplicate incoming key fails the whole operation. Moving a record to its current place sends no native update. Inserting at either edge uses the corresponding page operation.

By default the first visible record and the offset inside it stay in view. Moving that record follows it. Removing it reveals its successor at the top, subject to the ends of the list. Set `.preserve_scroll_position(false)` to keep a fixed scroll offset instead. Appending follows the end only when explicitly enabled and the viewport was already there. Keep long-lived edits in the model, as native recycling can discard a cell's local state. See the [edit scenarios](../../scripts/layout/README.md#edit-rows-in-place).

| Target | Adapter | Run the example or check |
| --- | --- | --- |
| macOS | NSCollectionView inside NSScrollView | `cargo run --locked -p counter-native --example appkit_history` |
| iOS and iPadOS | UICollectionView | Launch the included Xcode app with `-history`. The `uikit_input` simulator probe also exercises history. |
| Android | AndroidX RecyclerView with LinearLayoutManager | Start CounterActivity with `--es screen history` or run `python3 examples/counter/hosts/android/check.py emulator-5554 --history` on a debug APK. |
| Windows | WinUI ItemsRepeater in a ScrollViewer | Run the WinUI example with `--history --check` on an interactive desktop. |
| Web | Browser scroll container with a recycled DOM window | Open [the history screen](http://127.0.0.1:4173/#history). The browser tests exercise composition and repeated disposal. |

Apple builds compile the Swift collection adapter through Cargo. The Android example includes the kit's Kotlin adapter and RecyclerView in both variants. Windows installs the C# repeater factory on the dispatcher before mounting the Rust-created screen. These lists use the native view path. The alternate packed command hosts do not transport Rust row closures.

Run `cargo test --locked -p rnkit-list` for the common contracts and `cargo run --locked --release -p rnkit-list --example measure` for Rust data operations. On macOS, `RNKIT_MEASURE=1 cargo run --locked --release -p counter-native --example appkit_history` compares synchronous label writes through the handle with direct AppKit calls. Both timings exclude deferred drawing. The Grow action models a delayed height change. See [Network images](images.md#network-images) for download and decode checks. Device frame timing remains separate work.

## Interactive rows

The [cards example](../../examples/counter/src/lib.rs) builds a reusable component with two labels and a button. A row may also return a stack directly.

```rust
use rust_native::prelude::*;

#[screen]
fn inbox() -> impl View {
    let selected = state(|| None::<u64>);
    list(0..100_000u64)
        .key(|id| *id)
        .row_height(76)
        .render(move |&id| {
            row! {
                col! { text(format!("Message {id}")), text("Inbox") }.gap(4),
                button(move || if selected.get() == Some(id) { "Picked" } else { "Pick" })
                    .on_press(move || selected.set(Some(id)))
            }.gap(12)
        })
}
```

- The platform controls placement, scrolling and recycling. The host mounts an independent component tree for each requested cell. A platform may keep cells outside the viewport in its cache.
- Local `state` and `updater()` expire when the row is unbound. Save durable selection on the screen with the item's stable key. A `model_by` entry stays in the root for its lifetime, so choose it deliberately for large feeds. Use `scoped_model_by` for shared values that may disappear with the last consumer.
- Use reactive properties for frequent field changes. They update the existing controls. `handle.replace(key, value)` rebuilds the content of that item if realized. Inserting records can also cause the OS to request visible rows again. The row height is explicit. Call `set_height` when the measured content size changes.
- To run the example, use `RNKIT_CARDS=1 cargo run --locked -p counter-native --example appkit_history`, the iOS launch argument `-cards`, Android `--es screen cards`, WinUI `--cards --check` or [the web example](http://127.0.0.1:4173/#cards). The Android debug probe accepts `--cards`.
- Run `cargo test --locked -p rust-native-kit --test rows` for lifetime, state and disposal checks. On macOS, `RNKIT_CARDS=1 RNKIT_MEASURE=1 cargo run --locked --release -p counter-native --example appkit_history` times a direct label write, a state update and a whole row replacement. These are synchronous UI thread costs. Layout and display run between batches.

## A conversation with images, paging and navigation

[Inbox](../../tools/rnkit-build/templates/conversation/src/screens/inbox.rs) uses a single Rust screen for the main conversation, an archive tab and typed message details. It starts with 100,000 rows and one draft. A delayed request prepends 100 messages and changes the source of the first thumbnail. The editor should retain its native object, cursor and marked text. Returning from details or switching tabs should keep the same draft and visible position. Posting adds one message and follows the end.

Run `python3 examples/counter/photos.py` on the machine hosting the app for the local image fixtures. The example stores messages in memory. It has no external chat service.

| Platform | How to run the example or its check |
| --- | --- |
| macOS | `RNKIT_PHOTOS=1 cargo run --locked -p counter-native --example appkit_inbox` or `sh examples/counter/hosts/macos/bundle.sh run --inbox` |
| iOS and iPadOS | Use the `-inbox` launch argument. Run `testInbox` for real UI actions. The separate `uikit_input` simulator probe exercises the marked range directly. |
| Android | Use the debug APK, `adb -s emulator-5554 reverse tcp:18637 tcp:18637`, then `python3 examples/counter/hosts/android/check.py emulator-5554 --inbox`. |
| Windows | Run `Counter.exe --inbox --rust --check` in a signed-in desktop session. |
| Web | Open `/#inbox` on the example server. The Chromium test uses its own image responses and releases the old photo after the replacement has appeared. |

Use the [standalone conversation fixture](../../scripts/inbox/README.md) for a generated host, the cross-platform scenario and the optimized Android APK.

The Android check runs two activities. The ordinary activity accepts system input. The debug probe drives a real editor connection with a single test input source so the system keyboard cannot commit the same range in parallel. The Windows check covers focus and selection. It does not simulate a Windows IME.

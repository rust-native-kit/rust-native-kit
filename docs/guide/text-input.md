# Text input

Single-line fields, the return key, focus and selection.

The [fields example](../../examples/counter/src/lib.rs) mounts two native text fields. The first commits edits to Rust automatically. The second lets the app accept or reject a new value.

```rust
use rust_native::prelude::*;

#[screen]
fn form() -> impl View {
    let draft = state(String::new);
    let code = state(String::new);
    col! {
        text_field().placeholder("Message").value(draft),
        text_field().placeholder("Digits").value(code).on_change(move |next| {
            if next.chars().all(|c| c.is_ascii_digit()) { code.set(next); }
        }),
    }.gap(12)
}
```

With both `.value` and `.on_change`, the handler writes the accepted value. Leaving the state unchanged restores the previous value. Without `.value`, the field keeps its own text. The platform owns focus, selection and marked text. The runtime defers writes to the editing field during composition and skips echoing accepted text back to the control.

Run `cargo test --locked -p rust-native-kit --test input` for the runtime contract. Run `cargo run --locked -p counter-native --example appkit_input` in a graphical macOS session for the AppKit check. In Xcode use the launch argument `-fields` or run `CounterUITests/testFields`. On Android, start `dev.rnkit.CounterActivity` with `--es screen fields --es mode rust`. The debug APK supports the three input probes in `check.py --fields` with the emulator serial before the flag. On Windows use `--fields` with either host. Open [the browser form](http://127.0.0.1:4173/#fields) after building the web example.

The geometry checks use the default font settings. They measure the two 220 × 48 logical frames and the distance between their top edges (94 logical units with a two-unit tolerance for rounding and native line heights). System typography and control decorations vary.

## Return in a single-line editor

```rust
use rust_native::prelude::*;

#[screen]
fn lookup() -> impl View {
    let draft = state(String::new);
    let submitted = state(String::new);
    col! {
        text_field().value(draft).placeholder("Search")
            .on_submit(move |value| {
                let query = value.trim();
                if !query.is_empty() {
                    submitted.set(query.to_owned());
                }
            }),
        text(submitted)
    }
}
```

`on_submit` receives the committed text as a borrowed `&str` when the native
single-line editor activates its return action. It also works without a
state binding. While the editor has marked input, confirming a candidate
does not submit through the runtime. A bound field uses the value accepted
by its change handler. Calling `set` or moving focus does not submit.
The callback decides whether to clear the draft. A `text_area` keeps the
native newline behavior. See the [conversation](../../tools/rnkit-build/templates/conversation/src/screens/inbox.rs)
for a send button and keyboard action sharing the same validation.

## Focus and selection

[The focus screen](../../examples/counter/src/focus.rs) moves between a single-line field and a note. Take a copy of a field's handle before placing the declaration into a container.

```rust
use rust_native::prelude::*;

#[screen]
fn search() -> impl View {
    let query = state(String::new);
    let input = text_field().placeholder("Search").value(query);
    let field = input.handle();
    col! {
        input,
        row! {
            button("Search").on_press(move || field.focus()),
            button("Example").on_press(move || {
                query.set("Native controls".into());
                field.select_all();
            }),
            button("Done").on_press(move || field.blur()),
        }.gap(8),
    }.gap(12)
}
```

`text_area()` provides the same handle. `select_all()` requests focus and selects the committed value, skipping active IME composition. `blur()` releases this field only when it owns focus. Keyboard visibility follows the host's policy. For initial focus, request it from `on_appear`. A handle cannot keep its control alive. Calls before mounting or after removal are discarded. `is_attached()` includes retained pages, but the runtime drops commands to a page that is hidden at dispatch.

Within one batch, content changes run first. Actions across fields then run in call order, including multiple requests for the same field. Reconnecting a host restores content without replaying those actions. For a custom control, use `rust_native::command_handle::<ActionType>()`, attach the receiver to the control's attributes, and implement the action in the native renderer. The byte transport supports the built-in field commands. Custom Rust payloads require a Rust-owned host. Run `cargo test --locked -p rust-native-kit --test commands` for lifetime and delivery checks.

## The keyboard on a phone

The screen ends above the keyboard. On iOS the content follows the keyboard layout guide, and on Android the window takes the keyboard as an inset, so a field at the bottom of a `col!` moves up with it. Put a long form inside a `scroll_view` so the person can reach every field while the keyboard is open. No wrapper view is needed.

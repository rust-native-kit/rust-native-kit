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

## Passwords

`text_field().secret()` hides what is typed and tells the platform that it is a password. Value, `on_change`, `on_submit` and the handle work as in any other field.

```rust
text_field().secret().placeholder("Password").value(password)
```

Use it for a single line. Store the value with `device::secrets` or in a [native service](api-functions.md#open-a-native-service-once), not in `device::storage`.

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

Tapping or clicking the background of an RNKit window or sheet releases
the focused editor. No screen handler is needed. A tap inside the editor
keeps focus. Tapping another editor transfers focus, and a button can
act on the first tap. On mobile, dragging to scroll does not count as a
tap. On the web, the browser handles focus changes.

`selection(answer)` tells which part of the text is selected, and `select(range)` sets it. Both count in bytes of the committed text, like a range of a `String`. An empty range is the place of the caret, and `None` means that nobody has been in the field yet. The field first commits a composition and reports what was typed, so the range always fits the value that your state has.

```rust
#[screen]
fn formula() -> impl View {
    let text = state(String::new);
    let input = text_field().value(text);
    let field = input.handle();
    col! {
        input,
        button("SUM").on_press(move || field.selection(move |at| {
            let Some(at) = at else { return };
            let end = at.start + "SUM()".len();
            text.update(|text| text.replace_range(at, "SUM()"));
            field.select(end - 1..end - 1);
        })),
    }
}
```

Within one batch, content changes run first. Actions across fields then run in call order, including multiple requests for the same field. Reconnecting a host restores content without replaying those actions. For a custom control, use `rust_native::command_handle::<ActionType>()`, attach the receiver to the control's attributes, and implement the action in the native renderer. The byte transport supports the built-in field commands. Custom Rust payloads require a Rust-owned host. Run `cargo test --locked -p rust-native-kit --test commands` for lifetime and delivery checks.

If submitting a sheet opens a page with an editor, request focus from the
new editor’s `on_appear`. Calling `blur()` first can start a keyboard dismissal.
On iOS, RNKit can transfer focus before releasing a sheet when both edits
arrive in the same update and UIKit accepts the new responder. A later
network response, a different keyboard type or an interactive dismissal
can still produce a separate keyboard transition. Check the
[intermediate frames](../transition-testing.md) as well as the final focus.

## The keyboard on a phone

By default the root shrinks to the area above the keyboard on iOS 17 and
later and in the Android activity. A bottom button then moves up. An
explicit `.safe_bottom()` or bottom padding can still leave space between
the button and the keyboard. A long form can opt into a `scroll_view`.

To keep the root at its full height while typing, use `.keyboard_overlay`
on the outermost `stack!`. The keyboard can cover the bottom button.
Provide a way to submit or dismiss the keyboard from the editor.

```rust
#[screen]
fn editor() -> impl View {
    let name = text_field();
    let focus = name.handle();
    stack! {
        col! {
            name.on_submit(move |_| focus.blur()),
            spacer(),
            button("Continue"),
        }.fill().safe_area()
    }
    .keyboard_overlay(|| true)
}
```

The closure can read reactive state to select a policy per page. This
setting leaves keyboard handling inside a presented sheet alone. Earlier
iOS hosts already use the full height. Desktop and web hosts ignore it.

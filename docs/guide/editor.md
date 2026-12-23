# An editor of your own

The `rnkit-editor` package brings the keyboard to text that your app draws itself, such as a page with its own fonts, a slide or a cell. When the system may draw the text, use [`text_field` and `text_area`](./text-input.md).

```toml
[dependencies]
rnkit-editor = "0.4"
```

## Type

```rust
use rnkit_editor::{Typed, typing};
use rust_native::prelude::*;

#[screen]
fn page() -> impl View {
    let line = state(|| Typed::at("", 0));
    col! {
        canvas_of(line),
        typing("Page", move || Some(line.get()))
            .on_type(move |typed| line.set(typed))
            .view()
            .dimensions(1, 20),
    }
}
```

`Typed` is a text and what is selected in it, from `from` to `to`. The caret is at `to`. Places count UTF-16 units, as the keyboards of both systems do.

- The closure gives the text that the keyboard works on. `None` hides the keyboard.
- `on_type` hears every change, letter by letter. While `composing` is true, the keyboard still puts a Korean letter or a Japanese word together. Draw it like any other text.
- What the closure gives after a change wins. An app that turns a straight quote into a curly one just gives the other text.

The view itself shows nothing. Place it where the caret is, one line high: the system puts its suggestions and the list of a Japanese keyboard beside it.

## A long document

Give the paragraph of the caret, not the whole document. Two calls help with what lies around it:

- `change(old, new, caret)` tells what was replaced: from where to where, and by what. Apply that to the document.
- `on_delete_at_start` hears the delete key where nothing stands before the caret. Join the paragraph with the one before it.

## The keyboard

`on_keyboard` tells how much of the window the keyboard covers, so that the page can bring the caret above it. A person can close the keyboard and go on reading. Change the number of `recall` when they tap the text again, and it comes back.

Other systems show a text area in this place, which is enough to test a document on your computer.

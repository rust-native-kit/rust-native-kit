# rnkit-editor

The keyboard for text that a [Rust Native Kit](https://github.com/rust-native-kit/rust-native-kit) app draws itself, such as a page, a slide or a cell. It tells of every change, also of a Korean letter or a Japanese word that is still being put together.

```rust,no_run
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
# fn canvas_of(_: State<Typed>) -> impl View { text("") }
```

Use `text_field` and `text_area` of the kit when the system may draw the text. The [guide](https://rnkit.dev/guide/editor) covers long texts, the caret and the height of the keyboard.

## License

Licensed under either of [Apache License 2.0](https://github.com/rust-native-kit/rust-native-kit/blob/main/LICENSE-APACHE) or [MIT](https://github.com/rust-native-kit/rust-native-kit/blob/main/LICENSE-MIT), at your option.

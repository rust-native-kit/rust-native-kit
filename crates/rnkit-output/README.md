# rnkit-output

The print window, pictures on the clipboard and pictures of the screen, for [Rust Native Kit](https://github.com/rust-native-kit/rust-native-kit) apps on iOS and Android.

```rust,no_run
use rnkit_output::{copied_picture, print};
use rust_native::prelude::*;

#[screen]
fn report() -> impl View {
    let note = state(String::new);
    col! {
        button("Print").on_press(move || {
            task(async move {
                if let Err(error) = print("Report", "/path/of/report.pdf").await {
                    note.set(error.to_string());
                }
            });
        }),
        button("Paste").on_press(move || {
            task(async move {
                if let Ok(Some(picture)) = copied_picture().await {
                    note.set(format!("{} × {}", picture.width, picture.height));
                }
            });
        }),
        text(note),
    }
}
```

Other systems answer `OutputError::Unsupported`. Text on the clipboard is `device::clipboard` of the kit. The [guide](https://rnkit.dev/guide/output) covers how long a file has to stay and what a picture of the screen shows.

## License

Licensed under either of [Apache License 2.0](https://github.com/rust-native-kit/rust-native-kit/blob/main/LICENSE-APACHE) or [MIT](https://github.com/rust-native-kit/rust-native-kit/blob/main/LICENSE-MIT), at your option.

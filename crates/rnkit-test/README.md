# rnkit-test

Tests for apps made with [Rust Native Kit](https://github.com/rust-native-kit/rust-native-kit). A new app from `rnkit init` already has it as a dev dependency.

## Test a screen in memory

No window and no device. This runs with `cargo test`.

```rust
use rnkit_test::TestRenderer;
use rust_native::{Runtime, prelude::*};

#[screen]
fn counter() -> impl View {
    let count = state(|| 0);
    col! {
        text(move || count.get().to_string()),
        button("Add").on_press(move || count.inc()),
    }
}

#[test]
fn a_press_adds_one() {
    let mut ui = Runtime::new(TestRenderer::default());
    ui.mount(counter());
    let add = ui.renderer().buttons("Add").next().unwrap();
    ui.press(add);
    assert_eq!(ui.renderer().labels(), ["1"]);
}
```

## Test the real app

Put the steps in `tests/ui.rs` and run them with `rnkit test add_one --target web`.

```rust
use rnkit_test::ui::App;

#[rnkit_test::ui]
fn add_one(app: &App) {
    app.button("Add").press();
    app.expect_text("1");
}
```

See the [testing guide](https://rust-native-kit.github.io/rust-native-kit/testing).

## License

Licensed under either of [Apache License 2.0](https://github.com/rust-native-kit/rust-native-kit/blob/main/LICENSE-APACHE) or [MIT](https://github.com/rust-native-kit/rust-native-kit/blob/main/LICENSE-MIT), at your option.

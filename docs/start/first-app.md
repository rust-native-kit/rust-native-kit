# Your first app

This page builds a counter and changes it while it runs. Start with a project from the [quick start](quick-start.md).

## Write a screen

`src/app.rs` holds the tabs of the app, and each screen has a folder in `src/screens`. Replace `src/screens/home/mod.rs` with this:

```rust
use rust_native::prelude::*;

#[screen]
pub fn home() -> impl View {
    let count = state(|| 0);
    col! {
        text(move || count.get().to_string()).font_size(48),
        row! {
            button("−").on_press(move || count.dec()),
            button("+").on_press(move || count.inc()),
        }
        .gap(12),
    }
    .gap(16)
    .padding(24)
}
```

Run `rnkit dev web` and press the buttons. The tests of the new project look for the screen you replaced, so change or remove them when you write your own.

- `#[screen]` marks a function that returns a screen. It runs once, when the screen opens.
- `state(|| 0)` creates a value that belongs to the screen. You can copy `count` into as many closures as you need.
- `col!` and `row!` place their children in a column and a row.
- `text(move || ...)` reads `count`, so a press updates this one label. The buttons stay as they are.

## Change it while it runs

Keep `rnkit dev` running. Add a third button inside `row!` and save:

```rust
button("Reset").on_press(move || count.set(0)),
```

The button appears in the open app. If the code does not compile, the last working screen stays and the terminal shows the error. Fix it and save again.

## Reuse a part

Move the row into a component and give it a step size:

```rust
#[component]
fn stepper(count: State<i32>, step: i32) -> impl View {
    row! {
        button("−").on_press(move || count.update(|n| *n -= step)),
        button("+").on_press(move || count.update(|n| *n += step)),
    }
    .gap(12)
}
```

Use it in the screen with `stepper(count, 1)` and `stepper(count, 10)`. Both change the same number.

## Run it on a phone

```sh
rnkit dev ios
rnkit dev android
```

The same code now uses UIKit or Android controls. A real iPhone needs Developer Mode and an Apple Development certificate. [Run and edit an app](run.md) covers devices in detail.

## Next

- [State](../guide/state.md) shares data between screens.
- [Navigation](../guide/navigation.md) adds tabs and detail screens.
- [Testing](../testing.md) checks the app on every platform.

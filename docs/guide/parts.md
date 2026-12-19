# Make a part of your own

A button with your look, a row of stars, a card: write it once as a function, and put it in a package when more than one app needs it.

The kit brings the views that every app needs. Anything else is yours to make from them, and it is used exactly like a view of the kit. [The rating example](../../examples/rating/src/lib.rs) is a complete package with one part: a row of stars.

```rust
use rnkit_example_rating::rating;
use rust_native::prelude::*;

#[screen]
fn review() -> impl View {
    let stars = state(|| 3u8);
    col! {
        rating(stars).count(5).size(32),
        text(move || format!("{} of 5", stars.get())),
    }
}
```

## A part is a function

Inside an app a part is a function that returns a view. Mark it `#[component]` when it has state of its own.

```rust
use rust_native::prelude::*;

pub fn badge(count: State<u32>) -> impl View {
    row! { text(move || count.get().to_string()).bold().foreground(Color::WHITE) }
        .padding(6)
        .background(Color::rgb(220, 53, 69))
        .radius(12)
}
```

| What the part needs | How it takes it |
| --- | --- |
| A value that the part changes too, such as the number of stars | `State<T>`: the app and the part read and set the same value |
| A value that only the app changes | a plain value, or `impl Fn() -> T` for one that follows state |
| An event, such as a press | `impl Fn(...) + 'static`, called by the part |
| Options that most apps leave alone | methods on a struct that the function returns, each with a default |

For options, return a struct and implement `View` for it. The struct keeps what the app chose, and `into_node` builds the views.

```rust
use rust_native::{Node, prelude::*};

#[must_use]
pub struct Rating {
    value: State<u8>,
    count: u8,
}

pub fn rating(value: State<u8>) -> Rating {
    Rating { value, count: 5 }
}

impl Rating {
    pub fn count(mut self, count: u8) -> Self {
        self.count = count;
        self
    }
}

impl View for Rating {
    fn into_node(self) -> Node {
        let Self { value, count } = self;
        let stars = (1..=count).map(|star| {
            button(icon(asset!("assets/star.png")))
                .label(format!("{star} of {count} stars"))
                .on_press(move || value.set(star))
        });
        row! {}.gap(4).children(stars).into_node()
    }
}
```

`row! {}.children(...)` takes any number of views from an iterator. Give a button without text a `.label(...)` for screen readers.

## Put it in a package

A package of parts is an ordinary Rust library.

```sh
cargo new --lib stars
```

```toml
[package]
name = "stars"
version = "0.1.0"
edition = "2024"

[dependencies]
rust-native-kit = "0.1"

[dev-dependencies]
rnkit-test = "0.1"

# Pictures and fonts that the parts use. Every app that depends on this
# package bundles them by itself.
[package.metadata.rnkit]
images = ["assets/star.png", "assets/star-outline.png"]
fonts = ["assets/fonts/Stars-Regular.ttf"]
```

- Name `rust-native-kit` by its line, `"0.1"`. Every release of that line works with the package, so the app decides which one it gets.
- Name a picture of the package with `asset!("assets/star.png")`. It points at the folder of the package, so the same path in an app never collides. See [Images inside a package](images.md#images-inside-a-package).
- A font of the package is named by its family, like a font of the app. See [Fonts inside a package](fonts.md#fonts-inside-a-package).

## Use it in an app

```toml
[dependencies]
stars = "0.1"                  # from crates.io
# stars = { path = "../stars" } # while you write it
```

Nothing else is needed: no registration and no native project to change. While you write the package next to an app, tell `rnkit dev` to follow its folder too:

```sh
rnkit dev ios --watch ../stars
```

A change in the app's own screens is reloaded in place. A change in the package builds the app again and starts it fresh.

## Test it

A part is tested without a device. `rnkit-test` gives a renderer that keeps the views in memory.

```rust
use rnkit_test::TestRenderer;
use rust_native::{Kind, Runtime, prelude::*};

#[screen]
fn review() -> impl View {
    let stars = state(|| 2u8);
    col! { stars::rating(stars), text(move || format!("{} of 5", stars.get())) }
}

#[test]
fn a_press_sets_the_value() {
    let mut ui = Runtime::new(TestRenderer::default());
    ui.mount(review());
    let fourth = ui.renderer().controls().iter()
        .filter(|control| matches!(control.kind, Kind::Pressable { .. }))
        .nth(3).unwrap().id;
    assert!(ui.press(fourth));
    assert_eq!(ui.renderer().labels().last(), Some(&"4 of 5"));
}
```

Run `cargo test`. [The test of the example](../../examples/rating/tests/rating.rs) is the whole file.

## A part from a class of the platform

When no view of the kit does the job, such as a map or a video player, a part can place a view class of the platform itself. That is a function with one module for each platform, see [Platform APIs](../native/index.md). Give the other platforms something to show:

```rust
#[cfg(target_os = "ios")]
mod ios;
#[cfg(target_os = "ios")]
pub use ios::map;

#[cfg(not(target_os = "ios"))]
pub fn map() -> impl View {
    text("The map is on iOS only")
}
```

Two things to know before you choose this:

- Hot reload runs your screens inside the open app, where the classes of a platform do not exist. An app with such a part builds the native app again after each save, or shows what the other platforms get. Keep parts of this kind few and small, and build what you can from views of the kit.
- A part that needs Swift, Kotlin, C# or JavaScript sources of its own ships them in the same package, see [Native packages](../tools/packages.md).

## Publish it

```sh
cargo publish
```

A package of parts is published like any Rust library. Keep `assets/` in the published files: Cargo includes it unless `include` or `exclude` in Cargo.toml leaves it out. Raise the first number of your version that is not zero when a change breaks the apps that use the package.

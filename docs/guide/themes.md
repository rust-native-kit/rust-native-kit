# Themes and window size

Reusable styles, light and dark colors, and layouts that follow the window.

A style is a Rust function. Stateful button rules apply per field, in descending priority of disabled, pressed, hovered and focused. Omitted fields keep the next matching value and then the base style. A later base setter can override the default without removing the rules. Hover requires an input device that can hover. A button that is off looks faint. `.disabled(...)` or an `.opacity(...)` of your own takes the place of that.

```rust
use rust_native::prelude::*;

const ACCENT: ColorToken = Token::new(
    Color::rgb(47, 85, 230), Color::rgb(177, 197, 255),
).high_contrast(Color::rgb(0, 19, 117), Color::WHITE);

fn primary(style: ButtonStyle) -> ButtonStyle {
    style.width(222).height(52).radius(16)
        .background(ACCENT)
        .foreground(Token::new(Color::WHITE, Color::rgb(15, 28, 74)))
        .pressed(|s| s.background(Color::rgb(24, 44, 133)).foreground(Color::WHITE))
        .disabled(|s| s.background(Color::rgb(219, 225, 242))
                       .foreground(Color::rgb(71, 82, 121)))
}

#[screen]
fn adaptive() -> impl View {
    let window = environment();
    let count = state(|| 0u32);
    col! {
        text(move || if window.compact() { "Compact" } else { "Roomy" }),
        button(move || format!("Saved {}", count.get()))
            .style(primary)
            .on_press(move || count.inc()),
    }.gap(12)
}
```

`environment()` uses the current window. Read `width()`, `height()`, `size()`, `width_class()`, `safe_area()`, `scale()`, `text_scale()`, `appearance()`, `right_to_left()`, `reduce_motion()`, `active()` or `locale()` in a property closure. Width classes are compact below 600 logical units, medium below 840 and expanded from 840. A binding reading only the class can skip resizes within one class. These are window breakpoints, independent of device family and the width of an individual control.

For Android folding displays, enable `rust-native-kit/android-folds`. Read `window.fold()` or `window.folds()` for the current posture and hinge geometry separately from window size and safe insets. A regular display or a host without a provider yields no folds. See the [folding display example and emulator check](../../scripts/folds/README.md).

## When the app leaves the front

`active()` tells whether the app is in front, where the person can use it. Read it in an effect to stop work and to start it again.

```rust
#[screen]
fn player() -> impl View {
    let window = environment();
    effect(move || {
        if window.active() { resume() } else { pause() }
    });
    text("Playing")
}
```

| Platform | `active()` is false when |
| --- | --- |
| iOS | another app or the home screen covers the app, the screen locks, or the app switcher or a system sheet is open |
| Android | the activity is paused: another app or activity is in front, or the screen is off |
| macOS | another app is in front |
| Windows | a window of another program is in front |
| Web | the page is in a tab behind another or in a minimized window |

## The language of the person

`locale()` is the first language that the person chose for the device or the browser.

```rust
let window = environment();
text(move || match window.locale().language() {
    "ko" => "안녕하세요",
    _ => "Hello",
})
```

`locale().tag()` is the whole name, such as `ko-KR` or `zh-Hant-TW`. `language()` is `ko` and `region()` is `Some("KR")`. It is English until a host reports another language.

## Colors that follow the window

Unqualified color tokens follow the window. `Theme::preference(state(|| None))` can override the appearance for a group of controls using `theme.bind(ACCENT)`. Clearing the preference resumes following the latest system appearance. `Theme::fixed(appearance)` is useful for previews. See [tints](../../examples/counter/src/tints.rs) and [adaptive](../../examples/counter/src/adaptive.rs).

Native observers start on first use and are shared with embedded rows. Custom command hosts can supply a `WindowSource` through `Connections::open_in` or `reconnect_in`. A detached tree keeps its last metrics. Before its first report it uses zero size, light mode and unit scale. System signals that a host cannot observe keep their defaults.

# rnkit-media

Video, sound and recording for [Rust Native Kit](https://github.com/rust-native-kit/rust-native-kit) apps, with the player of each system:
`AVPlayer` on iOS and macOS, Media3 `ExoPlayer` on Android, `MediaPlayer` on Windows and the media element of the browser.

```rust
use rnkit_media::{Media, player, video};
use rust_native::prelude::*;

#[screen]
fn film() -> impl View {
    let film = player();
    film.load(Media::url("https://example.com/film.mp4"));
    col! {
        video(film).view().fill_width().aspect_ratio(16, 9),
        text(move || format!("{:.0} s", film.status().position)),
        button("Play").on_press(move || film.play()),
    }
}
```

The [guide](https://rnkit.dev/guide/media) covers sound without a picture, recording and what happens behind other apps.

## License

Licensed under either of [Apache License 2.0](https://github.com/rust-native-kit/rust-native-kit/blob/main/LICENSE-APACHE) or [MIT](https://github.com/rust-native-kit/rust-native-kit/blob/main/LICENSE-MIT), at your option.

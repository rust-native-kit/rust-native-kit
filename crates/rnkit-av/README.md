# rnkit-av

The samples of the microphone, sound that the app makes, and films from pixels, for [Rust Native Kit](https://github.com/rust-native-kit/rust-native-kit) apps. It uses the recorder, the speaker and the codecs of iOS, macOS and Android.

```rust,no_run
use rnkit_av::{FilmWriter, Microphone, Speaker};

# fn main() -> Result<(), rnkit_av::AvError> {
let voice = Microphone::open(None, 22_050)?;
// Later:
let samples: Vec<i16> = voice.finish();

let silence = Speaker::open(48_000, 2, |samples, _| samples.fill(0.0))?;
silence.play()?;

let mut film = FilmWriter::new("film.mp4", [1280, 720], 30)?;
film.sound(&vec![0; 88_200])?;
film.picture(&vec![255; 1280 * 720 * 4], 0.0)?;
film.end_pictures();
film.finish(1.0)?;
# let _ = samples;
# Ok(())
# }
```

To play films and to record into a file, use [`rnkit-media`](https://crates.io/crates/rnkit-media). The [guide](https://rnkit.dev/guide/av) covers the permission, the choice of a microphone, a picture in time with its sound and how to keep an encoder busy.

## License

Licensed under either of [Apache License 2.0](https://github.com/rust-native-kit/rust-native-kit/blob/main/LICENSE-APACHE) or [MIT](https://github.com/rust-native-kit/rust-native-kit/blob/main/LICENSE-MIT), at your option.

# Samples and film files

The `rnkit-av` package gives an app the samples of the microphone, plays samples that the app makes, and writes films from pixels. To play a file or to record into one, use [`rnkit-media`](./media.md).

```toml
[dependencies]
rnkit-av = "0.4"
```

It runs on iOS, macOS and Android. Other systems answer `AvError::Unsupported`.

## Hear

```toml
[package.metadata.rnkit.permissions]
microphone = "Turn what you say into text."
```

```rust
use rnkit_av::{Microphone, allow_microphone, audio_inputs};

allow_microphone().await?;
let usual = audio_inputs().into_iter().next();
let voice = Microphone::open(usual.as_ref().map(|input| &*input.id), 22_050)?;
// Later:
let samples: Vec<i16> = voice.finish();
```

The samples come in one channel at the rate that you name, whatever the device records with. `heard()` counts them. Call it now and then, such as for a clock on the screen: on iOS it also goes on after a call has held the microphone. Dropping `voice` throws everything away.

## Play samples

```rust
use rnkit_av::Speaker;

let mut turn = 0_f32;
let tone = Speaker::open(48_000, 2, move |samples, _| {
    for frame in samples.chunks_exact_mut(2) {
        turn = (turn + 440.0 / 48_000.0).fract();
        frame.fill((turn * std::f32::consts::TAU).sin() * 0.2);
    }
})?;
tone.play()?;
```

The closure runs on a thread for sound whenever the device needs more. It fills all of the samples it gets, from -1 to 1. Do not wait in it: no files, no network and no lock that another thread holds for long.

Its second argument is the time until the first of these samples is heard. A player shows the picture that belongs to them after that time, or lips and voice drift apart. It is long with a Bluetooth headset.

## Write a film

```rust
use rnkit_av::{FILM_RATE, FilmWriter};

let mut film = FilmWriter::new("film.mp4", [1280, 720], 30)?;
for (n, picture) in pictures.enumerate() {
    let at = n as f64 / 30.0;
    film.sound(&samples_until(at + 0.5))?;
    film.picture(&picture, at)?;
}
film.end_pictures();
film.sound(&samples_until(seconds))?;
film.finish(seconds)?;
```

The film is an MP4 with H.264 and AAC, written by the encoder of the device. Pictures are red, green, blue and a byte that is not read. Sound is two channels at `FILM_RATE`.

- Work on a thread of your own. `picture` and `sound` wait while the encoder is busy. `takes_picture` and `takes_sound` tell whether they would, so that you can draw the next picture meanwhile.
- Keep the sound a little ahead of the picture. Some encoders take no more of the one before they get the other.
- `AvError::Unsupported` means that the device has no encoder for this size. Try a smaller one.
- A film that is dropped before `finish` deletes its file.

`decode_sound(path)` reads a sound file, or the sound of a film, into samples for `FilmWriter::sound`.

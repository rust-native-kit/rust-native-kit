# Video, sound and recording

The `rnkit-media` package plays films and sounds and records the microphone, with the player of each platform.

| Platform | Player | Picture | Recorder |
| --- | --- | --- | --- |
| iOS | `AVPlayer` | `AVPlayerViewController` | `AVAudioRecorder` |
| macOS | `AVPlayer` | `AVPlayerView` | `AVAudioRecorder` |
| Android | Media3 `ExoPlayer` | `PlayerView` | `MediaRecorder` |
| Windows | `MediaPlayer` | `MediaPlayerElement` | `MediaCapture` |
| Web | `<video>` | `<video>` | `MediaRecorder` |

```toml
[dependencies]
rnkit-media = "0.4"
```

## Play a film

```rust
use rnkit_media::{Media, VideoFit, player, video};
use rust_native::prelude::*;

#[screen]
fn film() -> impl View {
    let film = player();
    film.load(Media::url("https://example.com/film.mp4"));
    col! {
        video(film).fit(VideoFit::Contain).view().fill_width().aspect_ratio(16, 9),
        text(move || format!("{:.0} s", film.status().position)),
        button("Play or pause").on_press(move || film.toggle()),
    }
}
```

`player()` belongs to the screen that made it and stops when the screen closes. `load` opens the file and waits. Use `Media::file(path)` for a file on the device.

| Call | |
| --- | --- |
| `play`, `pause`, `toggle` | `play` after the end starts again |
| `seek(seconds)` | |
| `volume(0.0..=1.0)` | iPhone browsers ignore it |
| `rate(0.25..=4.0)` | The pitch of a voice stays |
| `repeat(true)` | Starts again at the end |

The picture comes with the controls of the system. `.controls(false)` hides them for controls of your own, and `bind_controls` and `bind_fit` follow a state. Show one player in one place at a time.

## Play a sound

A sound is a player without `video`:

```rust
let song = player();
song.load(Media::url("https://example.com/song.mp3"));
button(move || if song.is_playing() { "Pause" } else { "Play" }).on_press(move || song.toggle())
```

## Follow the player

`status()` keeps a view up to date, about four times a second while it plays:

- `state`: `Idle`, `Loading`, `Playing`, `Paused`, `Ended` or `Failed`
- `position`, `duration` and `buffered` in seconds. `duration` is `None` before the file is open and for a live stream
- `error`: what the system said, for people who fix it rather than for the person who watches

Browsers do not start a sound before the person has pressed something. `error` then holds the reason and the player stays paused.

## Record

```toml
[package.metadata.rnkit.permissions]
microphone = "Record a voice note."
```

```rust
use rnkit_media::{player, recorder};

let voice = recorder();
let playback = player();
col! {
    text(move || format!("{:.0} s", voice.status().elapsed)),
    button("Record").on_press(move || {
        task(async move {
            if let Err(error) = voice.start().await {
                note.set(error.to_string());
            }
        });
    }),
    button("Stop").on_press(move || {
        task(async move {
            if let Ok(recording) = voice.stop().await {
                playback.load(recording.media());
                playback.play();
            }
        });
    }),
}
```

`start` asks for the microphone when needed and returns `MediaError::Denied` when the person refuses. `status().level` goes from 0 to 1 for a meter, about ten times a second. `cancel` throws the recording away, and so does closing the screen.

The file is AAC in an M4A among the temporary files of the app, so move or upload it to keep it. In a browser `path` is a `blob:` address and `mime` names the format, which can be WebM.

On Windows the privacy settings of the system decide about the microphone. `start` returns `MediaError::Denied` when they refuse it. `level` shows the default microphone.

## Behind other apps

- **iOS**: The player pauses. A recording stops growing when the system suspends the app.
- **Android**: The player pauses. It also pauses for a call, for another player and when headphones are pulled out. Android silences the microphone for an app that stays behind others.
- **macOS, Windows, Web**: The sound goes on.

For the samples of the microphone, sound that the app makes and films from pixels, see [`rnkit-av`](./av.md).

Playing on behind other apps, controls on the lock screen, captions, picture-in-picture of your own and protected films are not part of this package. Which files play depends on the system. MP4 with H.264 and AAC is the safe choice. HLS plays on iOS, macOS and Android; on Windows and in a browser, test your stream first.

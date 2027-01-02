# Sound

Register a WAV or Ogg Vorbis file in `assets.json` with the kind `audio`. Select an object, choose the sound in **Project** and press **Assign**. That is enough for a waterfall or music.

## From code

```rust
use rnkit_game::audio::{Bus, Clip, Sound, SoundBank};

struct Stage {
    clip: Option<Clip>,
    hit: Option<Sound>,
}

impl GameScene for Stage {
    type Command = ();
    type Event = ();

    fn prepare_audio(&mut self, bank: &mut SoundBank) -> std::io::Result<()> {
        // At most four of this sound at once.
        self.hit = self.clip.take().map(|clip| bank.add(clip, 4));
        Ok(())
    }

    fn update(&mut self, ctx: &mut GameContext<Self>) {
        if let Some(hit) = self.hit && ctx.actions.pressed(Action::ATTACK) {
            let _ = ctx.play(hit.on(Bus::Effects).gain(0.7).priority(100));
        }
    }
}
```

There are five groups: `Music`, `Effects`, `Voice`, `Ambience` and `Ui`. Each has its own volume, and your options menu can offer them. 32 sounds play at once. When more are asked for, the important and loud ones win.

## Places

A sound with a place gets quieter with distance and comes from its side. Put an **Audio listener** on the camera or the hero.

| Add | For |
| --- | --- |
| Reverb zone | A hall, a cave. **Decay** is the time until the echo is gone. |
| Sound zone, High cut 500 | Under water |
| Sound zone, Low cut 400 and High cut 3000 | A radio, a phone |
| Sound zone, Quieter by 0.6 while `voice` plays | Music that steps back when somebody speaks |

Walls can muffle a sound. Your game says what is in the way:

```rust
use rnkit_game::audio::{Audio, AudioError};

fn door(sounds: &mut SceneSounds, player: &ScenePlayer, audio: &Audio, door: Rect, closed: bool) -> Result<usize, AudioError> {
    sounds.sync_with_occlusion(player, audio, 32, |ray| {
        if closed && ray.crosses_rect(door) { Occlusion::WALL } else { Occlusion::OPEN }
    })
}
```

## Rhythm games

`SongClock` follows the sound that is heard, not the clock of the computer. `Lane` judges a press.

```rust
use rnkit_game::audio::{Hit, Lane};

fn judge(lane: &mut Lane, heard: f64) -> &'static str {
    match lane.press(heard) {
        Some(Hit::Perfect(_)) => "Perfect",
        Some(Hit::Good(_)) => "Good",
        _ => "",
    }
}
```

Let the player set the delay of their headphones.

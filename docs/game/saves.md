# Saves

```rust
use rnkit_game::save::{Loaded, Slot};
use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize, Deserialize)]
struct Game {
    level: String,
    gold: u32,
}

impl SaveData for Game {
    const GAME: &'static str = "com.example.cave";
}

fn round_trip(folder: &std::path::Path) -> Result<Option<Loaded<Game>>, rnkit_game::save::Error> {
    let slot = Slot::<Game>::new(folder.join("slot-1.save"));
    slot.write(&Game { level: "cave".into(), gold: 120 })?;
    slot.load()
}
```

A file has a checksum, and the one before it stays as a backup. If power is lost in the middle of writing, `load` returns the older one and says so in `source`.

`SaveWriter` writes on another thread, so a large save does not hold up a picture.

## Change the format later

```rust
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
struct Game {
    level: String,
    coins: u32,
}

impl SaveData for Game {
    const GAME: &'static str = "com.example.cave";
    const VERSION: u32 = 2;

    fn migrate(from: u32, mut old: serde_json::Value) -> Result<serde_json::Value, String> {
        if from == 1 {
            old["coins"] = old["gold"].take();
        }
        Ok(old)
    }
}
```

Test this with a file from the version that people have.

## Time away

`Away` tells how long the game was closed, up to a limit that you set, for a farm that grows or a shop that earns. A clock that was turned back gives zero.

```rust
use rnkit_game::save::Away;
use std::time::Duration;

fn harvest(away: &mut Away) -> u64 {
    away.come_back().as_secs() / 60
}
fn leave(away: &mut Away) {
    away.leave();
}
fn new_game() -> Away {
    Away::new(Duration::from_secs(8 * 60 * 60))
}
```

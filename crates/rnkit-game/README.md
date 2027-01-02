# RNKit Game

An engine for 2D and 3D games in Rust. A game runs in a window of its own, in a
view of a [Rust Native Kit](https://crates.io/crates/rust-native-kit) app, or
without a screen in a test. It is built on [Bevy](https://bevy.org) and
[Rapier](https://rapier.rs).

The guide is at [rnkit.dev/game](https://rnkit.dev/game/).

## Start a game

```sh
cargo install rnkit --locked
rnkit game init my-game --dimension 3d --player --touch
cd my-game
rnkit game run
```

`rnkit game init` makes a project with a character that walks and jumps. The
first command that needs a tool, such as the editor, installs it once. That
takes some minutes.

```sh
rnkit game studio --with-game   # edit the scenes and run the Rust code of the game
rnkit game test                 # play the rules without a window
rnkit game profile              # measure frames
rnkit game build --target macos # an app to hand out
rnkit game doctor --target ios  # what is missing for a platform
```

Rust 1.97.1 or later is needed.

## Put a game in an app

```sh
rnkit game add --project path/to/app --dimension 3d --physics --audio
```

This adds the package to an app of Rust Native Kit. `game_view` places a scene
among the other views of a screen.

## Write a scene in Rust

Studio writes the same documents that the code can make.

```rust
use rnkit_game::{prelude::*, scene::SceneResult};

fn scene() -> SceneResult<SceneDocument> {
    let mut doc = SceneDocument::new("Walk")?;
    doc.edit(|edit| {
        let player = edit.add_player_and_floor(BodySpace::Spatial, Vec3::ZERO)?;
        edit.add_touch_controls(player)?;
        Ok(())
    })?;
    Ok(doc)
}
```

## Features

| Feature | What it adds |
| --- | --- |
| `2d`, `3d` | Drawing. Both are on by default. |
| `window` | A window, controllers and touch. On by default. |
| `native` | The view for a Rust Native Kit app. On by default. |
| `physics2d`, `physics3d` | Bodies, joints, characters and vehicles |
| `audio` | Sound effects, music and voices |
| `net` | Play together: connections over WebSocket, UDP or anything on Tokio |

Without default features the rules of a game run without a window, as tests need them.

## What has been tried

The engine is young and its API still changes between versions. Games run on
Macs, on Windows PCs with Direct3D 12, on an iPhone 17 and in the Android
emulator. It has not been tried on an Android phone yet. The same goes for
vibration of real controllers, and for purchases and leaderboards of a
published app.

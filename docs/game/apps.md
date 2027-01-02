# A game inside an app

A game can be one view of a [Rust Native Kit](/) app, between ordinary buttons and lists.

```sh
rnkit game add --project path/to/app --dimension 3d --physics --audio
rnkit game doctor --project path/to/app
```

`--dry-run` shows the changes first. Your screens are not touched.

```rust
use rust_native::prelude::*;
use rnkit_game::{input::Action, prelude::*};

struct Throw {
    rolls: u32,
}

impl GameScene for Throw {
    type Command = ();
    type Event = u32;

    fn update(&mut self, ctx: &mut GameContext<Self>) {
        if !ctx.taps.is_empty() || ctx.actions.pressed(Action::JUMP) {
            self.rolls += 1;
            ctx.emit(self.rolls);
        }
    }
}

#[screen]
fn table() -> impl View {
    let rolls = state(|| 0_u32);
    col! {
        text(move || format!("Rolls: {}", rolls.get())),
        game_view(|| Throw { rolls: 0 }).on_event(move |n| rolls.set(n)).fill_width().height(320),
    }
}
```

- The game starts when the view appears and ends when it goes away.
- It stops while the app is in the background, and goes on where it was.
- `try_game_view` is for a scene that may fail to load. Show a message in that case.
- A view can draw all the time, only when something changes, or not at all. A board game that waits for a move should not warm the phone.

On iPhone, Android, macOS and Windows the view is drawn by the graphics chip directly, without a browser.

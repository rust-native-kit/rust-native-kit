# How a game is put together

A game is a struct that implements `GameScene`. `update` is called for every step of the game clock.

```rust
pub struct Cave {
    player: ScenePlayer,
    door: NodeId,
}

impl Cave {
    pub fn new(doc: &SceneDocument) -> SceneResult<Self> {
        Ok(Self { player: ScenePlayer::new(doc, Self::TICK_RATE)?, door: doc.find("Door")? })
    }
}

impl GameScene for Cave {
    type Command = ();
    type Event = ();

    fn update(&mut self, ctx: &mut GameContext<Self>) {
        // Before the step: what should happen.
        if ctx.actions.pressed(Action::INTERACT) {
            let _ = self.player.move_by(self.door, Vec3::Y * 3.);
        }
        // Everything in the scene moves on by one step.
        self.player.step_context(ctx);
        // After the step: what did happen.
        for hit in self.player.collisions() {
            if hit.started && hit.other(self.door).is_some() {
                ctx.feel(Feel::Medium);
            }
        }
    }
}
```

A new project has such a struct with the name `ProjectScene`. It also handles several scenes, dialogue, a bag and sound. Add your fields to it.

## Two clocks

The rules run 60 or 120 times in a second of game time. The screen draws when it can. Between two steps the engine draws positions in between, so movement is smooth on a screen of any speed.

That is why `update` gets no time since the last picture. `ctx.delta()` is the length of a step and never changes. A jump has the same height on a slow phone and on a fast computer.

## ScenePlayer

The player holds a running scene. What you change there does not change the saved file.

| You want to | Call |
| --- | --- |
| Find an object | `doc.find("Door")` once, at the start |
| Read its place | `player.node(id)` |
| Move it | `player.move_by(id, offset)`, `player.set_local(id, transform)` |
| Hide it | `player.set_visible(id, false)` |
| Push a body | `player.apply_impulse(id, impulse)` |
| Know what touched | `player.collisions()`, `player.touching(id)`, `player.contacts(id)` |
| Change light, water or a surface | `player.set_light(..)`, `player.set_water(..)`, `player.set_surface(..)` |
| Ask about a button | `player.ui().clicked(button)` |

In Studio, **Copy Rust** copies the line that finds the chosen object.

## Talk to the app around it

`Command` is what the outside sends in, `Event` is what the game sends out. [A game inside an app](./apps.md) uses both.

```rust
struct Race { laps: u32 }

impl GameScene for Race {
    type Command = ();
    type Event = u32;

    fn update(&mut self, ctx: &mut GameContext<Self>) {
        if ctx.actions.pressed(Action::MENU) {
            ctx.emit(self.laps);
        }
    }
}
```

## Wait for something slow

`Later` runs a request while the game goes on. Use it for purchases, leaderboards and your own server.

```rust
use rnkit_game::Later;

struct Menu {
    sign_in: Later<Result<(), rnkit_scores::ScoresError>>,
}

impl Menu {
    fn update(&mut self) {
        if let Some(answer) = self.sign_in.take() {
            println!("{answer:?}");
        }
    }
}
```

Dropping it stops the request.

## Play it in a test

`SceneTest` plays a scene without a window, as fast as the computer can.

```rust
fn lands_within_a_second<S: GameScene>(scene: S, grounded: impl Fn(&S) -> bool) {
    let mut game = SceneTest::new(scene);
    game.advance_ticks(60, Input::default());
    assert!(grounded(&game.scene()));
}
```

Press buttons with `click_button`, tap with `tap`, and read events with `take_events`. `rnkit game test` runs all tests of the project.

To catch a bug that someone has shown you, record the input in Studio with **Input → Record**. Then play it again:

```sh
rnkit game test --input-script checks/take-001.input.json --expect "Player grounded=1"
```

## Bevy underneath

The engine is built on [Bevy](https://bevy.org), and `rnkit_game::bevy` is that same version. Add your own systems with `ScenePlayer::configure`, and plugins for the picture in `GameScene::install`. Most games need neither.

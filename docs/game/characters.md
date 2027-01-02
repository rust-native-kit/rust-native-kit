# Characters and controls

Choose **Create → Add player and floor**, or start with `rnkit game init --player`. To turn a picture or a model into the player, select it and choose **Make player from selection**.

| Mode | For |
| --- | --- |
| Platformer | A side view. Runs, jumps and dashes. |
| Top-down | Eight directions, without gravity |
| Walker | 3D, from behind, from a fixed side or from the eyes |

## Make it feel right

| Setting | What it does |
| --- | --- |
| Speed, Acceleration | How fast, and how soon |
| Jump height, Time to apex | Gravity follows from both |
| Coyote time | A jump still counts shortly after the edge |
| Jump buffer | A jump pressed shortly before landing counts too |
| Air jumps, Dash speed | Zero turns them off |
| Step height, Max slope | What it walks up |
| Camera lag, Yaw, Pitch, Distance | How the camera follows |
| View, Look speed | `first_person` looks from the eyes. The mouse, the right stick and a drag turn. |

Ladders, moving platforms, water and currents work without code. In deep water a 3D character swims.

## Read and steer from code

```rust
fn read(player: &ScenePlayer, hero: NodeId) -> (bool, bool) {
    player.character(hero).map_or((false, false), |c| (c.grounded(), c.state().swimming))
}

/// Somebody else than the person at the controls: an opponent, or a replay.
fn walk_right(player: &mut ScenePlayer, other: NodeId) -> SceneResult<()> {
    player.queue_character(other, Input { direction: vec2(1., 0.), ..Input::default() })
}
```

Set **Control** to **Game code** for a character that your rules steer.

## Keys, controllers and touch

| | Keyboard | Controller |
| --- | --- | --- |
| Move | W A S D, arrows | Left stick |
| Look | Mouse | Right stick |
| `Action::JUMP` | Space | The lower button |
| `Action::ATTACK` | J, left mouse button | The left button |
| `Action::DODGE` | Left Shift | The right button |
| `Action::INTERACT` | E | The upper button |
| `Action::GUARD` | L | Left shoulder |
| `Action::AIM` | Q, right mouse button | Right shoulder |
| `Action::MENU` | Escape | Start |
| `Action::INVENTORY` | I | Select |

`Action::new(slot)` makes more of them. `ActionMap` changes which key does what.

```rust
fn strike(actions: rnkit_game::input::Actions) -> bool {
    // True for one step. `held` stays true, `released` is the moment of letting go.
    actions.pressed(Action::ATTACK)
}
```

For a phone choose **Create → Add touch controls**. The stick and the buttons are ordinary parts of the screen: move them, color them, and check them in the shape of a phone. Two thumbs work at the same time.

## Vibration

`ctx.feel(Feel::Heavy)` shakes the phone, and a controller if one is in use. `Select`, `Light`, `Medium`, `Heavy` and `Success` exist. A button can have its own under **Vibration**.

## Cars

Add **Vehicle** to a rigid body of the size of a car. Four children with the names `Wheel 1` to `Wheel 4` turn and steer. **Drive**, **Top speed**, **Grip** and **Spring travel** decide how it behaves. The jump key is the hand brake.

```rust
fn speedometer(player: &ScenePlayer, car: NodeId) -> f32 {
    player.vehicle(car).map_or(0., |v| v.speed() * 3.6)
}
```

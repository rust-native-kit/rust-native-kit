# Opponents and ways

## Patrols

Choose **Create → Add patrol**. Numbers in the scene are the stops. Drag them, and set **Wait** where somebody should stay. **Target** makes the object notice, follow and strike.

To walk around walls, choose **Avoid tile walls** in 2D, or add **Floor navigation** in 3D and choose the floor. In 3D the way goes over stairs and slopes and between storeys. **Navigation link** adds a jump, a ladder or a door that can be locked.

![The way around a wall of tiles, drawn in Studio](/game/studio-tile-route.webp)

## Behavior in plain lines

Add **Brain** to an object with a patrol.

```text
if distance < 6, health > 20
  chase 1.5
  play attack
  wait 0.8
if home > 12
  return
patrol
```

It looks for the first line from the top that fits, and looks again in every step. `distance` is the way to the target and `home` the way to where it started. All other values are yours:

```rust
fn guard(player: &mut ScenePlayer, guard: NodeId, health: f32) -> SceneResult<()> {
    player.set_brain_value(guard, "health", health)?;
    let asked = player.brain_events(guard).iter().any(|e| &*e.name == "gate");
    if asked {
        player.answer_brain(guard, "gate", true)?;
    }
    Ok(())
}
```

| Line | What it does |
| --- | --- |
| `first`, `repeat 3`, `within 2` | The first that works, three times, give up after two seconds |
| `patrol`, `stand`, `return` | Walk the stops, stay, go back |
| `chase 1.5`, `flee 8` | Go near the target, or away from it |
| `wait 0.8`, `play attack` | Wait, tell the animator |
| `set anger 1`, `say hit`, `ask gate` | Keep a value, tell the game, wait for its answer |

![The lines of a guard in Studio](/game/studio-brain.webp)

While the game runs, Studio marks the line that is at work.

## Many units

For a strategy game, `ai::crowd` chooses units with a frame, gives each a place at the goal, and lets them walk without standing in each other.

```rust
use rnkit_game::ai::crowd::{Crowd, Unit, formation};

fn send(units: &mut [Unit], goal: Vec2) {
    let now: Vec<Vec2> = units.iter().map(|u| u.at).collect();
    for (unit, place) in units.iter_mut().zip(formation(&now, goal, 1.2)) {
        unit.goal = Some(place);
    }
}
fn step(crowd: &mut Crowd, units: &mut [Unit], dt: f32) {
    crowd.step(units, dt);
}
```

## Levels from a number

```rust
use rnkit_game::generate::{Dice, Plan, Rooms};

fn dungeon(seed: u64) -> Result<(Plan, Vec<[i32; 2]>), String> {
    let plan = Plan::rooms(seed, [64, 48], Rooms::default())?;
    let enemies = plan.spots(&mut Dice::new(seed), 8, 6);
    Ok((plan, enemies))
}
```

The same number makes the same dungeon on every device. All open cells are connected, and `start` and `end` are far apart. `Plan::caves` makes caves. `Dice` also picks rewards with `weighted`, and can be saved.

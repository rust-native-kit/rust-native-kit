# Physics

Add **Rigid body** to an object.

| Motion | For |
| --- | --- |
| Dynamic | Falls, is pushed |
| Fixed | Floors and walls |
| Kinematic | Moves on its own way and carries others: lifts, doors |

**Sensor** notices others without stopping them: coins, goals, traps. Objects of 2D and of 3D never meet.

## Push and listen

```rust
fn jump(player: &mut ScenePlayer, ball: NodeId) -> SceneResult<()> {
    player.apply_impulse(ball, Vec3::Y * 4.)
}

/// After `step_context`: who met the ball in this step?
fn met(player: &ScenePlayer, ball: NodeId) -> Vec<NodeId> {
    let hits = player.collisions().iter().filter(|hit| hit.started);
    hits.filter_map(|hit| hit.other(ball)).collect()
}

/// Where and how hard do they touch right now?
fn landed_hard(player: &ScenePlayer, ball: NodeId) -> bool {
    player.contacts(ball).iter().any(|c| c.normal.y > 0.7 && c.impulse > 5.)
}
```

`contacts` costs nothing until you ask.

## The shape that collides

| Shape | For | Time for 400 objects |
| --- | --- | ---: |
| Box | Most things | 0.55 ms |
| Ball | Small and many | 0.66 ms |
| Cylinder | Barrels, columns | 1.60 ms |
| Hull of the model | Rocks, furniture | 3.32 ms |
| Every triangle | Fixed ground with caves and bowls | |

The times are the median of one step at 60 Hz on a MacBook Pro with M1 Pro, with the objects on a bumpy floor of 8,192 triangles.

**Auto fit** follows a shape or a picture. For a table or a car, add children with a **Collider**. They become part of the nearest body above them.

## Joints

Add **Joint** and choose what it is connected to. Without a choice it hangs on the world.

| Joint | For |
| --- | --- |
| Hinge | Doors, wheels, pendulums |
| Slider | Lifts, drawers |
| Ball | Chains, dolls |
| Fixed | Parts that break off |
| Rope | A longest distance |
| Spring | Suspension, elastic |

A hinge and a slider can have limits and a motor. Every joint can have a **Break force** in newtons.

```rust
fn drive(player: &mut ScenePlayer, lift: NodeId, rope: NodeId) -> SceneResult<()> {
    let height = player.joint(lift).map_or(0., |j| j.position());
    player.set_motor(lift, if height > 2.9 { 0. } else { 1.5 })?;
    if player.joint(rope).is_some_and(|j| j.broken()) {
        println!("The rope tore");
    }
    Ok(())
}
```

A motor at speed 0 is a brake.

## When it behaves oddly

- **It falls through the floor.** Both need a body of the same dimension, and **Layers** and **Mask** have to match on both sides. `rnkit game doctor` checks this.
- **It is fast and passes through a wall.** Turn on **CCD** for it.
- **Pause** in Studio and select it. Orange lines show where it touches and how hard.

Large piles are computed on up to four threads. The result is the same with any number of them.

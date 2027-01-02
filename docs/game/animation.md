# Animation

## States

Add **Animator** to a model or a sprite. A state plays a clip of the model, or cells of the sheet such as `4-7`. Transitions say when to change.

| Write | Meaning |
| --- | --- |
| `speed: 0 Idle, 2 Walk, 6 Run` | Blend by speed, with the steps in time |
| `0.4 hit, 0.9 step` | Moments in a clip that the game hears about |
| `speed > 0.3`, `grounded <= 0.5` | Compare a value |
| `attack` | Wait for a signal from the game |
| `end`, `after 0.5` | When the clip is over, or half over |

`speed`, `rise` and `grounded` come from the character or the body. You set all others.

```rust
fn attack(player: &mut ScenePlayer, hero: NodeId) -> SceneResult<()> {
    player.trigger_animation(hero, "attack")?;
    player.set_animation_value(hero, "tired", 0.4)
}

/// The sword hits at this moment of the clip, not when the button is pressed.
fn hits(player: &ScenePlayer) -> usize {
    player.animation_events().iter().filter(|e| &*e.name == "hit").count()
}
```

States follow the game clock. A test and a server see the same moments as the screen.

**Body parts** let the arms attack while the legs run. Choose the bone where the part begins.

## Hands, eyes and feet

Put an object where a hand should be, add **Hand or look goal** and name the bone. `Reach` bends the arm, `Look` turns the head, and `Foot on the ground` puts feet on stairs and slopes.

## Things that move by themselves

**Tween** moves, turns and scales between two places: lifts, doors, saws. Make the body **Kinematic** and it carries people. Turn off **Start playing** and open a door from code:

```rust
fn open(player: &mut ScenePlayer, door: NodeId) -> SceneResult<()> {
    player.tween_mut(door)?.play();
    Ok(())
}
```

`play_back()` closes it from wherever it is.

## Paper puppets

Put the parts of a 2D body below each other, add **Puppet** and write the clips.

```text
clip walk 0.7 loop
"Leg L" turn 0:25 0.35:-25 0.7:25
Body move 0:0,0 0.35:0,0.05 0.7:0,0
clip hit 0.2
"Arm L" turn 0:0 0.1:80 0.2:0
```

Below a character, the clips `idle`, `walk`, `jump`, `fall`, `climb` and `swim` are chosen for you.

## Cutscenes

Add **Cutscene** and write a line for each moment, with its second in front.

```text
0   camera "Shot 1"
1   camera "Shot 2" look Hero over 3
2   move Door 0,3,0 over 1
3   talk elder
4   follow over 1
5   end
```

The shots are objects in the scene. Time waits while people talk. A cutscene that is skipped ends in the same state as one that was watched.

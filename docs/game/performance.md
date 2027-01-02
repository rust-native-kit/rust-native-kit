# Speed

## Measure your game

```sh
rnkit game profile
rnkit game profile --input-script checks/walk.input.json --render-stats
rnkit game report --latest --previous
```

The second command plays the same input every time, so two versions can be compared. It writes `frames.html` with every picture: the rules, the drawing and the graphics chip. In Studio the **Profiler** shows the same while you play.

Measure on the device that you care about. The graphics of a fast computer say little about a phone.

Name a number of your own, and it is in every report:

```rust
struct Wave { enemies: u64 }

impl GameScene for Wave {
    type Command = ();
    type Event = ();

    fn update(&mut self, _: &mut GameContext<Self>) {}

    fn counters(&self, values: &mut rnkit_game::inspect::Counters) {
        values.set("Enemies", self.enemies);
    }
}
```

## If it is slow

1. Look at which side is slow. Fewer pixels do not help slow rules.
2. Graphics: turn off **Shadows** of lights that nobody notices, lower **Distance** of grass, or use `SceneResolution::Auto`.
3. Rules: prefer **Box** and **Ball** for many bodies, and keep **Layers** apart that never meet.
4. Memory: pictures of 4096 pixels are rarely seen in full. `"texture": { "max_edge": 1024 }` in `assets.json` limits one, and `mobile_max_edge` limits it on phones only.

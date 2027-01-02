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

## Our numbers

MacBook Pro with M1 Pro, 1920 × 1080, High, in a checkout of the source, January 2027. CPU and graphics work at the same time, so the slower one decides.

| Scene | CPU | Graphics | Pictures a second |
| --- | ---: | ---: | ---: |
| 10,000 objects with sun and shadows | 6.4 ms | 12.2 ms | 84 |
| 3,000 boxes that fall on each other | 11.6 ms | 8.4 ms | 87 |
| 64 lamps without shadows over 1,200 objects | 3.7 ms | 9.1 ms | 114 |
| About 100 objects with sky, shadows and metal | 4.0 ms | 9.4 ms | 111 |

Other programs on the computer used the graphics chip too, so these are on the slow side.

iPhone 17, hills with grass, a lake and a character, 2622 × 1206:

| Setting | Pictures a second |
| --- | ---: |
| As it comes | 60, without a late picture in 1,409 |
| 120 asked for, resolution chosen by itself | 118 |

At 120 the phone gets hot within two minutes and the system slows it down, so games start with 60.

## If it is slow

1. Look at which side is slow. Fewer pixels do not help slow rules.
2. Graphics: turn off **Shadows** of lights that nobody notices, lower **Distance** of grass, or use `SceneResolution::Auto`.
3. Rules: prefer **Box** and **Ball** for many bodies, and keep **Layers** apart that never meet.
4. Memory: pictures of 4096 pixels are rarely seen in full. `"texture": { "max_edge": 1024 }` in `assets.json` limits one, and `mobile_max_edge` limits it on phones only.

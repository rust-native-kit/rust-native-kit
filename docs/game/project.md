# The project

```text
walk/
  game.json          name, size of a step, icon, platforms
  assets.json        every picture, model, sound, scene and story
  scenes/main.scene  the first scene
  src/lib.rs         the rules
  src/main.rs        opens the window
  tests/             plays the scenes without a window
  checks/            recorded input
```

Studio and the code share the same files. Everything is text, so changes can be compared and merged.

## game.json

```json
{
  "title": "Walk",
  "bundle_id": "com.example.walk",
  "package": "walk",
  "library": "walk_entry",
  "dimension": "3d",
  "simulation_hz": 60,
  "assets": "assets.json",
  "icon": "icon.png",
  "release": "1.0.0",
  "build": 1,
  "orientation": "landscape",
  "android": {},
  "version": 1
}
```

`simulation_hz` is the number of steps of the game clock in a second, 60 or 120. The screen may show fewer or more pictures than that.

## assets.json

Each file has an id, and everything else uses the id. You can move or replace a file without touching a scene.

```json
{
  "version": 1,
  "assets": [
    { "id": "main", "kind": "scene", "source": "scenes/main.scene" },
    { "id": "hero", "kind": "model", "source": "models/hero.glb" },
    { "id": "step", "kind": "audio", "source": "sounds/step.wav" },
    { "id": "story.village", "kind": "story", "source": "story/village.story" },
    { "id": "font", "kind": "font", "source": "fonts/game.ttf" }
  ]
}
```

- Models are GLB files.
- Sounds are WAV or Ogg Vorbis.
- A font with the id `font` replaces the built-in one, which has only Latin letters and digits. Letters that are missing come from the device.

A build turns pictures into the format that the graphics chip reads directly: BC7 and BC5 on computers, ASTC on phones. They take a quarter of the memory.

## More than one scene

```sh
rnkit game level cave              # a new, empty scene
rnkit game level tower --from main # a copy of another one
rnkit game level                   # all of them
rnkit game studio --project scenes/cave.scene --with-game
```

To lead from one to the next, give an object a **Rigid body** that is **Fixed** and a **Sensor**, and add **Level exit**. Enter `cave` in **Open level**. Leave it empty to start the same scene again. **Change** fades, closes a circle or wipes.

From code, call `open_level` of your `ProjectScene`:

```rust
trait Project {
    fn open_level(&mut self, name: &str) -> SceneResult<()>;
}
fn won(game: &mut impl Project) -> SceneResult<()> {
    game.open_level("tower")
}
```

Your own fields in `ProjectScene` keep their values. That is the place for a score or a bag. Positions, physics and menus start fresh.

A door that leads to a scene that does not exist is an error when you build, with its name.

## Parts that you use again

Select an object and choose **Export** under **Prefabs**. The object and all that is below it become a file. When you place it in a scene it stays linked: a change to the file reaches every copy, and the values that you changed in one copy stay.

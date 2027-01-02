# Your first game

You need Rust 1.97.1 or later. On a Mac install Xcode, on Windows the C++ build tools of Visual Studio.

```sh
cargo install rnkit --locked
rnkit game init walk --dimension 3d --player --touch
cd walk
rnkit game run
```

The first run compiles the engine, which takes some minutes. After that only your own code is compiled again. A window opens with a floor and a character. Walk with W, A, S and D, and jump with Space.

## Choose what to start from

| Command | What you get |
| --- | --- |
| `rnkit game init walk --dimension 3d --player` | A character, a floor and a camera that follows |
| `rnkit game init walk --dimension 3d --player --landscape` | The same with hills, grass and a lake |
| `rnkit game init hop --player` | A side view with a character that runs, jumps and dashes |
| `rnkit game init hop --player --tiles` | The same on a floor of tiles that you paint |
| `rnkit game init room --multiplayer` | Two players, shared rules and a server |
| `rnkit game init empty` | One shape, and nothing decided |

Add `--touch` to `--player` for a stick and buttons on the screen. Add `--hz 120` to compute the rules 120 times a second instead of 60.

## Change something

Open the scene in Studio, the editor of the engine. It is installed the first time you ask for it.

```sh
rnkit game studio --with-game
```

1. Select **Player** in the list on the left.
2. Change **Jump height** on the right and press Return.
3. Press **Run game**. Your change is in the game, although you have not saved it.
4. Press **Stop game**, and **Save** when you like it.

`--with-game` compiles and runs the Rust code of the project. Leave it out to look at a project that you do not trust.

## Add a rule

The rules are in `src/lib.rs`. `ProjectScene::update` is called once for every step of the game clock. This part opens a door while the character stands on a plate:

```rust
fn door(player: &mut ScenePlayer, hero: NodeId, plate: NodeId, door: NodeId) -> SceneResult<()> {
    let open = player.touching(hero).contains(&plate);
    let mut way = player.tween_mut(door)?;
    if open { way.play() } else { way.play_back() }
    Ok(())
}
```

The plate is a **Rigid body** that is **Fixed** and a **Sensor**. The door has a **Tween** that moves it up, with **Start playing** turned off.

Find the objects by name once, when the scene starts, and keep what you get:

```rust
fn objects(doc: &SceneDocument) -> SceneResult<[NodeId; 3]> {
    Ok([doc.find("Player")?, doc.find("Plate")?, doc.find("Door")?])
}
```

## Check it

```sh
rnkit game test
```

This plays the scene without a window. A new project already has a test that runs for one second. With `--player` there is one more, which walks, turns around and jumps twice.

## Hand it out

```sh
rnkit game build --target macos
```

The command prints where the app is. [Release a game](./release.md) covers phones, icons and stores.

## When something does not work

```sh
rnkit game doctor
rnkit game doctor --target android
```

`FIX` names a file and what to change in it. `NOTE` is about something optional.

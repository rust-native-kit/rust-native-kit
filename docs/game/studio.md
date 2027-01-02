# Studio

Studio is the editor. It runs on macOS and Windows.

```sh
rnkit studio                     # your projects, or a new one
rnkit studio walk                # the scenes of one game
rnkit studio walk --with-game    # and its Rust code
```

![Studio with a 2D scene: the list of objects on the left, the scene in the middle and the settings on the right](/game/studio-2d.webp)

The middle is the same view that your game uses, so the picture is the picture of the game. The list on the left holds all objects and what belongs to what. The right side shows the settings of the chosen object. Files, messages and time are at the bottom.

## Work on a scene

- **Create** has shapes, lights, terrain, water, a player, touch controls and much more.
- Drag the arrows, rings and squares to move, turn and scale. Undo takes back a whole drag.
- Type numbers, or drag the name of an axis.
- **Frame selected** brings the chosen object into view.
- <kbd>⌘K</kbd> or <kbd>Ctrl K</kbd> finds every command by name.

There are two sets of keys. Choose at the top: **W E R** has a key for each tool, and **G R S** starts a change right away.

| | W E R | G R S |
| --- | --- | --- |
| Move, turn, scale | W, E, R | G, R, S |
| Show the chosen object | F | The point of the number pad |
| Orbit | Option or Alt with the left button | The middle button |
| Copy | ⌘D, Ctrl D | Shift D |
| Play | ⌘P, Ctrl P | Space |

Numbers work too: `G X 2` and Return moves by two along X.

## Play and run

**Play** runs the scene with its built-in parts, such as characters, physics and animation. **Run game** runs your Rust code, and needs `--with-game`. Both use a copy. When you stop, your scene is as it was.

While it runs you can

- pause, and go one step of the game clock at a time
- select an object and read its speed, its contacts and what it is doing
- record the input, and play the same input again after a change
- open the **Profiler** and see what each picture costs

![An animated model in Studio, with its states and their transitions](/game/studio-animator.webp)

## Look at it on a phone

**Free aspect** below the view offers the shapes of a phone and a tablet. The lines show where a notch and the home bar would be. This is for the layout. Speed has to be measured on a real device.

![The same scene in the shape of a phone](/game/studio-phone-3d.webp)

## Your own settings

Describe a component of your own in `game.components.json`, and Studio shows fields for it. In the game you register the same name and get your Rust type on the object.

## If the window is lost

Studio keeps a recovery file next to the scene while you have unsaved changes, and offers it the next time you open the project.

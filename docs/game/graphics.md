# Light and landscape

![Metal and plastic balls, a stair and pebbles in front of a wall, under a blue sky](/game/materials.webp)

## Sky and sun

A new 3D project has an object **World** with **Environment** and **Picture**, and a **Sun**. Turn the sun, and the sky, the light and the reflections go from noon to sunset.

| Environment | What it does |
| --- | --- |
| Sky from the sun | A real sky instead of one color |
| Ambient light | Light from all sides |
| Fog | Color, where it begins and where it is complete |
| Light beams | Dust in the air that shows the light. Costs about a third more in a room. |

There are point lights, spot lights and suns. **Shadows** draws the scene again for a light, six times for a point light, so turn it on where it is seen. Up to 256 lights fit in a scene.

```rust
fn flicker(player: &mut ScenePlayer, lamp: NodeId, seconds: f32) -> SceneResult<()> {
    if let Some(mut light) = player.light(lamp) {
        light.brightness = 1. + (seconds * 13.).sin() * 0.2;
        player.set_light(lamp, light)?;
    }
    Ok(())
}
```

## The picture

**Picture** is the last step before the screen: how bright light becomes color, glow, shade in corners, color, focus and motion blur. `player.set_picture(picture)` changes it while the game runs, for example to blur the world behind a menu. Menus and text stay sharp.

## Hills, grass and water

- **Create → Add 3D terrain** makes a field and hands you a brush. U raises, J digs, K smooths, L levels and B paints one of four grounds. **Hills** makes a landscape in one press. Everything collides as it looks.
- **Create → Add grass or scattered models** covers the ground. Grass grows on the first ground only, so painting a path removes it. Choose a model to scatter trees and rocks.
- **Create → Add water** fills a valley. Bodies float, boats lie flat, and characters swim.

```rust
/// A crater where a shell lands. The saved scene stays as it is.
fn crater(player: &mut ScenePlayer, ground: NodeId, at: Vec3) -> SceneResult<()> {
    player.sculpt_terrain(ground, at, 4., Sculpt::Raise(-2.))?;
    Ok(())
}
```

## Materials

Select a shape, choose a picture in **Project** and press **Assign**. `brick_color` also finds `brick_normal` and `brick_arm`. The size of the pattern is in meters, so a longer wall has more bricks, not larger ones.

**Reflections** on a shape mirrors what is on the screen: wet streets, marble. For metal in a room choose **Create → Add reflection probe for a room** and fit the box to the walls.

![Metal balls in a red room that mirror its walls](/game/room.webp)

**Create → Add decal on a surface** puts signs, moss and burns on anything.

## Particles

Smoke, sparks and rain are an **Effect** on an object: how many, where to, how long, from which color to which. An effect has its own dice, so it never changes the rules of the game.

## 2D

- Sprite sheets with a grid, and tile maps with collision. Maps larger than memory are read in pieces as the camera moves.
- **Point light** and **Spot light** exist in 2D too. Walls and tiles throw shadows.

## Keep it fast

Put `SceneQuality` on a menu of your game. It changes shadows, grass, reflections and effects together. Computers start with High, phones with Balanced.

```rust
use rnkit_game::{bevy::prelude::App, scene::{SceneQuality, SceneResolution}};

fn install(app: &mut App) {
    app.insert_resource(SceneQuality(GraphicsTier::High));
    // Lower the number of pixels when 60 pictures a second are in danger.
    app.insert_resource(SceneResolution::Auto { fps: 60. });
}
```

Menus and text keep the full resolution. **Draw distance** hides small things far away, or swaps a model for a simple one.

//! Which lights and walls matter for this view.
use super::*;
use crate::{scene::ScenePlayer, sprites::Glow};
use bevy::color::{Color, LinearRgba};

fn linear([r, g, b]: [u8; 3], brightness: f32) -> LinearRgba {
    let c = Color::srgb_u8(r, g, b).to_linear();
    LinearRgba::rgb(
        c.red * brightness,
        c.green * brightness,
        c.blue * brightness,
    )
}

impl SceneLens {
    /// Light everything drawn so far with the 2D lights of the scene. Draw
    /// after it what glows by itself, and the HUD. A scene without 2D lights
    /// stays as it is.
    pub fn draw_lights(self, draw: &mut crate::sprites::Draw2D, player: &ScenePlayer) {
        let Self::Planar(l) = self else {
            return;
        };
        let Some(ambient) = player.ambient_2d() else {
            return;
        };
        let out = draw.illuminate(linear(ambient.color, ambient.brightness));
        let middle = y_up(l.center);
        let half = l.size * 0.5 / l.scale;
        let lights: Vec<_> = player
            .lights_2d()
            .map(|(_, light, world)| {
                let at = world.w_axis.truncate().truncate();
                (light, at, world.x_axis.truncate().truncate())
            })
            .filter(|(light, at, _)| {
                light.brightness > 0. && (*at - middle).abs().cmple(half + light.range).all()
            })
            .collect();
        // Look for walls once, around all lights that need them.
        let area = lights
            .iter()
            .filter(|(light, ..)| light.shadows)
            .map(|(light, at, _)| (*at - light.range, *at + light.range))
            .reduce(|a, b| (a.0.min(b.0), a.1.max(b.1)));
        let casters = area.map_or_else(Vec::new, |(min, max)| player.casters_2d(min, max));
        let mut walls = Vec::new();
        for (light, at, forward) in lights {
            walls.clear();
            for c in casters
                .iter()
                .filter(|c| light.shadows && c.layers & light.blocked_by != 0)
            {
                if at.distance(c.center) > light.range + c.radius || c.contains(player, at) {
                    continue;
                }
                let (lo, hi) = (at - light.range, at + light.range);
                walls.extend(
                    c.edges
                        .iter()
                        // Only the far side blocks. The object itself is lit
                        // and its shadow begins behind it.
                        .filter(|[a, b]| {
                            (*b - *a).perp_dot(at - *a) > 0.
                                && a.min(*b).cmple(hi).all()
                                && a.max(*b).cmpge(lo).all()
                        })
                        .map(|edge| edge.map(|p| l.screen(y_up(p)))),
                );
            }
            out.add(
                Glow {
                    center: l.screen(y_up(at)),
                    radius: light.range * l.scale,
                    color: linear(light.color, light.brightness),
                    aim: y_up(forward),
                    cone: light.cone.to_radians(),
                    softness: light.softness,
                },
                &walls,
            );
        }
    }
}

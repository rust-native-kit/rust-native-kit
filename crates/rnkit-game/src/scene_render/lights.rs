//! Authored lights, background and fog. One GPU light per visible scene light,
//! updated only when its settings or world matrix changed.
use super::*;
use crate::scene::{Environment, Light3D, LightKind};
use bevy::{
    light::PointLightShadowMap,
    pbr::{DistanceFog, FogFalloff},
};

/// Light output of a point or spot light with a brightness of one.
const LUMENS: f32 = 1_000_000.;

#[derive(Component)]
pub(super) struct AuthoredLight;

struct Lamp {
    entity: Entity,
    light: Light3D,
    world: Mat4,
    seen: bool,
}
#[derive(Default)]
pub(super) struct Lamps {
    casting: Vec<(f32, NodeId, usize)>,
    lights: HashMap<NodeId, Lamp>,
    environment: Option<Environment>,
}

/// Give the shadow budget to the lights closest to the camera, measured from
/// where their light begins. A light that has a shadow keeps it until another
/// one is clearly closer, so a camera between two of them does not flicker.
fn choose(lights: &mut Vec<(f32, NodeId, usize)>, mut views: usize) {
    lights.sort_unstable_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    // Stop at the first one that does not fit. A far spot light must not get
    // a shadow while a closer point light goes without.
    let count = lights
        .iter()
        .take_while(|(_, _, cost)| {
            let fits = *cost <= views;
            views = views.saturating_sub(*cost);
            fits
        })
        .count();
    lights.truncate(count);
}

fn color([r, g, b]: [u8; 3]) -> Color {
    Color::srgb_u8(r, g, b)
}

fn spawn(entity: &mut EntityCommands, light: Light3D, sun: f32, tier: crate::render::GraphicsTier) {
    // Replacing the kind must also take its shadow views away.
    entity.remove::<(PointLight, SpotLight, DirectionalLight)>();
    let intensity = light.brightness * LUMENS;
    match light.kind {
        LightKind::Point => entity.insert(PointLight {
            color: color(light.color),
            intensity,
            range: light.range,
            shadow_maps_enabled: light.shadows,
            contact_shadows_enabled: light.shadows,
            ..default()
        }),
        LightKind::Spot => {
            let outer = (light.cone / 2.).to_radians();
            entity.insert(SpotLight {
                color: color(light.color),
                intensity,
                range: light.range,
                outer_angle: outer,
                inner_angle: outer * (1. - light.softness),
                shadow_maps_enabled: light.shadows,
                contact_shadows_enabled: light.shadows,
                ..default()
            })
        }
        LightKind::Sun => entity.insert((
            DirectionalLight {
                color: color(light.color),
                illuminance: light.brightness * sun,
                shadow_maps_enabled: light.shadows,
                contact_shadows_enabled: light.shadows,
                ..default()
            },
            super::picture::cascades(tier),
        )),
    };
}

pub(super) fn sync<S: SceneSource>(
    game: Res<Session<SceneRunner<S>>>,
    defaults: Res<SceneLighting>,
    mut commands: Commands,
    mut lamps: Local<Lamps>,
    mut camera: Query<(Entity, &mut Camera, &Transform), With<SceneEye>>,
    mut sun: Query<&mut Visibility, With<SceneSun>>,
    mut ambient: ResMut<GlobalAmbientLight>,
    (quality, mut cubes): (
        Res<super::SceneQuality>,
        Option<ResMut<PointLightShadowMap>>,
    ),
    mut poses: Query<&mut Transform, (With<AuthoredLight>, Without<SceneEye>)>,
) {
    let scene = &game.game.scene;
    let Ok((eye, mut camera, view)) = camera.single_mut() else {
        return;
    };
    let player = camera.is_active.then(|| scene.scene_player()).flatten();
    let lamps = &mut *lamps;
    let tier = quality.0;
    let mut suns = 0;
    lamps.casting.clear();
    for (id, light, world) in player.into_iter().flat_map(ScenePlayer::lights) {
        if !light.shadows || light.kind == LightKind::Sun {
            continue;
        }
        let distance = world.w_axis.truncate().distance(view.translation) - light.range;
        let held = lamps.lights.get(&id).is_some_and(|l| l.light.shadows);
        // One meter, or a tenth of the range of a large light.
        let bonus = if held {
            (light.range * 0.1).max(1.)
        } else {
            0.
        };
        let cost = if light.kind == LightKind::Point { 6 } else { 1 };
        lamps.casting.push((distance - bonus, id, cost));
    }
    choose(&mut lamps.casting, defaults.shadow_views);
    // The renderer makes these maps even when no lamp throws a shadow.
    if let Some(cubes) = &mut cubes {
        let lamp = |id| player.and_then(|p| p.lights().find(|(other, ..)| *other == id));
        let used = lamps.casting.iter().any(|(_, id, _)| {
            lamp(*id).is_some_and(|(_, light, _)| light.kind == LightKind::Point)
        });
        let size = if used { 1024 } else { 16 };
        if cubes.size != size {
            cubes.size = size;
        }
    }
    for (id, mut light, world) in player.into_iter().flat_map(ScenePlayer::lights) {
        light.shadows &=
            light.kind == LightKind::Sun || lamps.casting.iter().any(|(_, cast, _)| *cast == id);
        suns += usize::from(light.kind == LightKind::Sun);
        // Range and brightness are in meters and never follow the node scale.
        let (_, rotation, translation) = world.to_scale_rotation_translation();
        let pose = Transform::from_translation(translation).with_rotation(rotation);
        if let Some(lamp) = lamps.lights.get_mut(&id)
            && let Ok(mut current) = poses.get_mut(lamp.entity)
        {
            lamp.seen = true;
            if lamp.world != world {
                lamp.world = world;
                *current = pose;
            }
            if lamp.light != light {
                lamp.light = light;
                spawn(&mut commands.entity(lamp.entity), light, defaults.sun, tier);
            }
            continue;
        }
        let mut entity = commands.spawn((AuthoredLight, pose, lighter::light_layers()));
        spawn(&mut entity, light, defaults.sun, tier);
        let lamp = Lamp {
            entity: entity.id(),
            light,
            world,
            seen: true,
        };
        lamps.lights.insert(id, lamp);
    }
    lamps.lights.retain(|_, lamp| {
        if !lamp.seen {
            commands.entity(lamp.entity).try_despawn();
        }
        std::mem::take(&mut lamp.seen)
    });

    let authored = player.and_then(ScenePlayer::environment);
    if let Ok(mut visibility) = sun.single_mut() {
        let builtin = camera.is_active && suns == 0 && authored.is_none_or(|e| e.default_sun);
        visibility.set_if_neq(if builtin {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
    if !camera.is_active || lamps.environment == authored {
        return;
    }
    lamps.environment = authored;
    let Some(settings) = authored else {
        camera.clear_color = ClearColorConfig::Custom(defaults.clear);
        *ambient = super::ambient(&defaults);
        commands.entity(eye).remove::<DistanceFog>();
        return;
    };
    camera.clear_color = ClearColorConfig::Custom(color(settings.background));
    ambient.color = color(settings.ambient_color);
    // A sky lights the scene itself, with a color for each direction.
    ambient.brightness = if settings.sky {
        0.
    } else {
        defaults.ambient * settings.ambient
    };
    if settings.fog {
        commands.entity(eye).insert(DistanceFog {
            color: color(settings.fog_color),
            falloff: FogFalloff::Linear {
                start: settings.fog_start,
                end: settings.fog_end,
            },
            ..default()
        });
    } else {
        commands.entity(eye).remove::<DistanceFog>();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_closest_lights_get_the_shadows_and_the_budget_is_never_exceeded() {
        let id = NodeId;
        let lights = vec![
            (9., id(1), 6),
            (2., id(2), 6),
            (5., id(3), 1),
            (5., id(4), 6),
            (7., id(5), 1),
        ];
        for (views, expected) in [
            (0, vec![]),
            (5, vec![]),
            (6, vec![2]),
            (12, vec![2, 3]),
            (13, vec![2, 3, 4]),
            (24, vec![2, 3, 4, 5, 1]),
        ] {
            let mut chosen = lights.clone();
            choose(&mut chosen, views);
            let ids: Vec<_> = chosen.iter().map(|l| l.1.0).collect();
            assert_eq!(ids, expected, "{views}");
        }
    }
}

//! Shafts of light in dusty or humid air, from the sun and all lamps.
use super::{lights::AuthoredLight, *};
use crate::render::GraphicsTier;
use bevy::light::{FogVolume, VolumetricFog, VolumetricLight};

/// Air around the camera that catches light. Farther away it is too even to
/// show shafts.
const REACH: f32 = 26.;

#[derive(Component)]
pub(super) struct Air;

fn steps(tier: GraphicsTier) -> u32 {
    match tier {
        GraphicsTier::Economy => 0,
        GraphicsTier::Balanced => 12,
        GraphicsTier::High => 20,
        GraphicsTier::Ultra => 48,
    }
}

type Lamps = (
    Or<(With<AuthoredLight>, With<SceneSun>)>,
    Without<VolumetricLight>,
);

pub(super) fn sync<S: SceneSource>(
    session: Res<Session<SceneRunner<S>>>,
    quality: Res<SceneQuality>,
    mut commands: Commands,
    eyes: Query<
        (
            Entity,
            &Camera,
            &Transform,
            Has<bevy::render::camera::TemporalJitter>,
        ),
        With<SceneEye>,
    >,
    mut air: Query<(Entity, &mut Transform), (With<Air>, Without<SceneEye>)>,
    lamps: Query<Entity, Lamps>,
    mut last: Local<Option<(f32, GraphicsTier, bool)>>,
) {
    let Ok((eye, camera, view, smooth)) = eyes.single() else {
        return;
    };
    if !camera.is_active {
        return;
    }
    let steps = steps(quality.0);
    let haze = session
        .game
        .scene
        .scene_player()
        .and_then(ScenePlayer::environment)
        .map_or(0., |e| e.haze);
    if haze <= 0. || steps == 0 {
        if last.take().is_some() {
            commands.entity(eye).remove::<VolumetricFog>();
            for (air, _) in &air {
                commands.entity(air).despawn();
            }
        }
        return;
    }
    // Without one of them in the light it stays dark.
    for lamp in &lamps {
        commands.entity(lamp).insert(VolumetricLight);
    }
    let place = Transform::from_translation(view.translation).with_scale(Vec3::splat(REACH * 2.));
    if let Ok((_, mut current)) = air.single_mut() {
        current.set_if_neq(place);
    }
    let now = (haze, quality.0, smooth);
    if last.replace(now) == Some(now) {
        return;
    }
    commands.entity(eye).insert(VolumetricFog {
        ambient_intensity: 0.,
        step_count: steps,
        // Smoothing over several pictures turns noise into even light.
        jitter: if smooth { REACH / steps as f32 } else { 0. },
        ..default()
    });
    let volume = FogVolume {
        // Thin air with a strong light shows shafts, but does not swallow
        // what is behind them.
        density_factor: 0.004 * haze,
        absorption: 0.,
        scattering: 1.,
        scattering_asymmetry: 0.6,
        light_intensity: 60.,
        ..default()
    };
    match air.single() {
        Ok((air, _)) => {
            commands.entity(air).insert(volume);
        }
        Err(_) => {
            commands.spawn((Air, volume, place));
        }
    }
}

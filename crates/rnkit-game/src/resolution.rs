//! Optional single-view compositor. Render a 3D scene below the primary
//! window resolution, but keep Draw2D and pointer coordinates in layout points.
use bevy::{
    asset::RenderAssetUsages,
    camera::{CameraUpdateSystems, ImageRenderTarget, RenderTarget},
    image::ImageSampler,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat, TextureUsages},
    window::{PrimaryWindow, WindowRef},
};

use rnkit_gpu::NativeImageTarget;

/// Attach to one Camera3d targeting the primary window. Set 1.0 to release
/// the intermediate image. Requires a full-window overlay Camera2d at a later
/// order. Do not combine this component with custom viewport cropping.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct RenderScale(pub f32);
impl RenderScale {
    pub fn pixels(&self, size: UVec2) -> Option<UVec2> {
        if size.min_element() == 0 || !self.0.is_finite() || self.0 <= 0. || self.0 >= 1. {
            return None;
        }
        let extent = (size.as_vec2() * self.0.max(0.25))
            .round()
            .as_uvec2()
            .max(UVec2::ONE);
        (extent != size).then_some(extent)
    }
}

pub struct ResolutionPlugin;
impl Plugin for ResolutionPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Surface>().add_systems(
            PostUpdate,
            resize
                .before(NativeImageTarget::redirect)
                .before(CameraUpdateSystems),
        );
    }
}
#[derive(Default, Resource)]
struct Surface(Option<Backing>);
struct Backing {
    owner: Entity,
    sprite: Entity,
    image: Handle<Image>,
    size: UVec2,
    logical: Vec2,
    original: RenderTarget,
}
fn image(size: UVec2) -> Image {
    let mut image = Image::new_uninit(
        Extent3d {
            width: size.x,
            height: size.y,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    image.texture_descriptor.usage =
        TextureUsages::TEXTURE_BINDING | TextureUsages::RENDER_ATTACHMENT;
    image.sampler = ImageSampler::linear();
    image
}

fn resize(
    mut commands: Commands,
    windows: Query<(Entity, &Window), With<PrimaryWindow>>,
    selected: Query<(Entity, &RenderScale, &Camera), With<Camera3d>>,
    mut targets: Query<(&mut RenderTarget, &mut Projection)>,
    (mut surface, native): (ResMut<Surface>, Option<Res<NativeImageTarget>>),
    mut images: ResMut<Assets<Image>>,
    mut sprites: Query<&mut Sprite>,
) {
    let desired = windows.single().ok().and_then(|(window_id, window)| {
        let (id, scale, camera) = selected.single().ok()?;
        if camera.viewport.is_some() || !camera.is_active {
            return None;
        }
        let size = scale.pixels(window.physical_size())?;
        Some((id, size, window.size(), window_id))
    });
    if let Some(current) = surface.0.as_ref() {
        let owned = targets
            .get(current.owner)
            .ok()
            .and_then(|(target, _)| target.as_image())
            == Some(&current.image);
        if owned
            && let Some((id, size, logical, _)) = desired
            && id == current.owner
            && let Ok(mut sprite) = sprites.get_mut(current.sprite)
        {
            if size == current.size && logical == current.logical {
                return;
            }
            let current = surface.0.as_mut().unwrap();
            if current.size != size {
                if let Some(mut asset) = images.get_mut(&current.image) {
                    *asset = image(size);
                }
                current.size = size;
            }
            sprite.custom_size = Some(logical);
            current.logical = logical;
            if let Ok((mut target, mut projection)) = targets.get_mut(id)
                && let RenderTarget::Image(img) = &mut *target
            {
                img.scale_factor = size.y as f32 / logical.y.max(1.);
                projection.set_changed();
            }
            return;
        }
        if owned && let Ok((mut target, mut projection)) = targets.get_mut(current.owner) {
            *target = current.original.clone();
            projection.set_changed();
        }
        commands.entity(current.sprite).try_despawn();
        surface.0 = None;
    }
    let Some((owner, size, logical, window_id)) = desired else {
        return;
    };
    let Ok((mut target, mut projection)) = targets.get_mut(owner) else {
        return;
    };
    let original = match &*target {
        RenderTarget::Window(WindowRef::Primary) => target.clone(),
        RenderTarget::Window(WindowRef::Entity(id)) if *id == window_id => target.clone(),
        // On an embedded panel a primary camera may already have been
        // redirected before the player requests reduced resolution. Restore
        // to Primary so the host can supply its current image and DPI.
        RenderTarget::Image(image)
            if native.as_ref().is_some_and(|p| p.texture == image.handle) =>
        {
            RenderTarget::Window(WindowRef::Primary)
        }
        _ => return,
    };
    projection.set_changed();
    let handle = images.add(image(size));
    *target = RenderTarget::Image(ImageRenderTarget {
        handle: handle.clone(),
        scale_factor: size.y as f32 / logical.y.max(1.),
    });
    let sprite = commands
        .spawn((
            Sprite {
                image: handle.clone(),
                custom_size: Some(logical),
                ..default()
            },
            Transform::from_xyz(0., 0., -900.),
            bevy::camera::visibility::NoFrustumCulling,
        ))
        .id();
    surface.0 = Some(Backing {
        owner,
        sprite,
        image: handle,
        size,
        logical,
        original,
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn view_scale_lifetime_and_resize() {
        let mut app = App::new();
        app.init_resource::<Assets<Image>>()
            .add_plugins(ResolutionPlugin);
        let win = app
            .world_mut()
            .spawn((
                Window {
                    resolution: (1000, 600).into(),
                    ..default()
                },
                PrimaryWindow,
            ))
            .id();
        let camera = app
            .world_mut()
            .spawn((Camera3d::default(), RenderScale(0.8)))
            .id();
        app.update();
        let current = app.world().resource::<Surface>().0.as_ref().unwrap();
        let id = current.sprite;
        let texture = current.image.id();
        assert_eq!(current.size, UVec2::new(800, 480));
        app.world_mut()
            .get_mut::<Window>(win)
            .unwrap()
            .resolution
            .set_physical_resolution(1100, 720);
        app.update();
        let current = app.world().resource::<Surface>().0.as_ref().unwrap();
        assert_eq!(current.size, UVec2::new(880, 576));
        assert_eq!(current.image.id(), texture);
        assert_eq!(current.sprite, id);
        app.world_mut().get_mut::<RenderScale>(camera).unwrap().0 = 1.;
        app.update();
        assert!(app.world().get_entity(id).is_err());
        assert!(matches!(
            app.world().get::<RenderTarget>(camera),
            Some(RenderTarget::Window(_))
        ));
        app.world_mut().get_mut::<RenderScale>(camera).unwrap().0 = 0.6;
        app.update();
        let id = app.world().resource::<Surface>().0.as_ref().unwrap().sprite;
        app.world_mut().despawn(camera);
        app.update();
        assert!(app.world().get_entity(id).is_err());
        assert!(app.world().resource::<Surface>().0.is_none());
    }
    #[test]
    fn invalid_scale_and_minimized_window_skip_allocations() {
        for f in [0., -1., 1., 1.1, f32::NAN] {
            assert!(RenderScale(f).pixels(UVec2::splat(1080)).is_none());
        }
        assert!(RenderScale(0.7).pixels(UVec2::new(0, 480)).is_none());
    }
}

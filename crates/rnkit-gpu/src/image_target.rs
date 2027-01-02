//! Native compositors that copy a camera output to a panel's swap chain.
//! Keep a game's custom offscreen targets and secondary windows untouched.
use bevy::{
    camera::{ImageRenderTarget, RenderTarget},
    prelude::*,
    window::{PrimaryWindow, WindowRef},
};

/// The persistent camera destination of one native panel. Install
/// `Self::redirect` before CameraUpdateSystems. A size-only resize of the
/// texture should mark this resource changed to update projections at once.
#[derive(Resource)]
pub struct NativeImageTarget {
    pub texture: Handle<Image>,
    pub scale: f32,
}

impl NativeImageTarget {
    /// Route new primary cameras and update the scale of cameras that this
    /// panel already owns. No camera component changes on an idle frame.
    pub fn redirect(
        target: Res<Self>,
        primary: Query<Entity, With<PrimaryWindow>>,
        mut cameras: Query<(&mut RenderTarget, Option<&mut Projection>), With<Camera>>,
    ) {
        for (mut output, projection) in &mut cameras {
            let redirect = match &*output {
                RenderTarget::Window(WindowRef::Primary) => true,
                RenderTarget::Window(WindowRef::Entity(id)) if primary.contains(*id) => true,
                RenderTarget::Image(image) if image.handle == target.texture => {
                    image.scale_factor != target.scale
                }
                _ => continue,
            };
            if redirect {
                *output = RenderTarget::Image(ImageRenderTarget {
                    handle: target.texture.clone(),
                    scale_factor: target.scale,
                });
            }
            // Bevy 0.20 invalidates an image camera for asset events and
            // Changed<Projection>. Replacing RenderTarget by itself leaves
            // its old scale cached when the physical image didn't resize.
            if (redirect || target.is_changed())
                && let Some(mut p) = projection
            {
                p.set_changed();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn binds_only_the_panel_and_leaves_unchanged_projections_clean() {
        let mut app = App::new();
        let mut images = Assets::<Image>::default();
        let panel = images.add(Image::default());
        let other = images.add(Image::default());
        app.insert_resource(NativeImageTarget {
            texture: panel.clone(),
            scale: 1.,
        })
        .add_systems(Update, NativeImageTarget::redirect);
        let camera = |target| (Camera::default(), Projection::default(), target);
        let primary = app
            .world_mut()
            .spawn(camera(RenderTarget::Window(WindowRef::Primary)))
            .id();
        let main_window = app.world_mut().spawn(PrimaryWindow).id();
        let explicit = app
            .world_mut()
            .spawn(camera(RenderTarget::Window(WindowRef::Entity(main_window))))
            .id();
        let custom = app
            .world_mut()
            .spawn(camera(RenderTarget::Image(other.clone().into())))
            .id();
        let win = app.world_mut().spawn_empty().id();
        let secondary = app
            .world_mut()
            .spawn(camera(RenderTarget::Window(WindowRef::Entity(win))))
            .id();
        app.update();
        assert_eq!(
            app.world().get::<RenderTarget>(primary).unwrap().as_image(),
            Some(&panel)
        );
        assert_eq!(
            app.world()
                .get::<RenderTarget>(explicit)
                .unwrap()
                .as_image(),
            Some(&panel)
        );
        let tick = |app: &App, id: Entity| {
            app.world()
                .entity(id)
                .get_ref::<Projection>()
                .unwrap()
                .last_changed()
        };
        let first = tick(&app, primary);
        let custom_initial = tick(&app, custom);
        app.update();
        assert_eq!(tick(&app, primary), first);
        app.world_mut().resource_mut::<NativeImageTarget>().scale = 2.;
        app.update();
        assert_ne!(tick(&app, primary), first);
        assert!(
            matches!(app.world().get::<RenderTarget>(primary),Some(RenderTarget::Image(t)) if t.scale_factor==2.)
        );
        assert_eq!(tick(&app, custom), custom_initial);
        assert_eq!(
            app.world().get::<RenderTarget>(custom).unwrap().as_image(),
            Some(&other)
        );
        assert!(
            matches!(app.world().get::<RenderTarget>(secondary),Some(RenderTarget::Window(WindowRef::Entity(id))) if *id==win)
        );
    }
}

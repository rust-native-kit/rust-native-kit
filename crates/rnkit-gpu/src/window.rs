//! Native hosts embed a Bevy window without winit's event loop.
//! Camera target sizes are cached until a resize/scale message arrives.
use bevy::{
    prelude::{Entity, UVec2, World},
    window::{Window, WindowResized, WindowScaleFactorChanged},
};

/// Update the physical backing surface and notify every camera before its
/// next update. Pass the display scale, or None to keep the current scale.
/// Returns true only for a change to a valid live window. WindowPlugin must
/// have registered both window message types.
pub fn resize_native_window(
    world: &mut World,
    entity: Entity,
    pixels: UVec2,
    scale: Option<f32>,
) -> bool {
    if pixels.min_element() == 0 {
        return false;
    }
    let (logical, changed_scale) = {
        let Some(mut window) = world.get_mut::<Window>(entity) else {
            return false;
        };
        let old = window.resolution.scale_factor();
        let scale = scale.unwrap_or(old);
        if !scale.is_finite() || scale <= 0. || !(pixels.as_vec2() / scale).is_finite() {
            return false;
        }
        let changed = scale != old;
        if !changed && pixels == window.resolution.physical_size() {
            return false;
        }
        if changed {
            window.resolution.set_scale_factor(scale);
        }
        window
            .resolution
            .set_physical_resolution(pixels.x, pixels.y);
        (window.resolution.size(), changed.then_some(scale))
    };
    if let Some(scale) = changed_scale {
        world.write_message(WindowScaleFactorChanged {
            window: entity,
            scale_factor: f64::from(scale),
        });
    }
    world.write_message(WindowResized {
        window: entity,
        width: logical.x,
        height: logical.y,
    });
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::prelude::{App, Messages};
    #[test]
    fn native_resize_notifies_the_matching_window_only_when_dirty() {
        let mut app = App::new();
        app.add_message::<WindowResized>()
            .add_message::<WindowScaleFactorChanged>();
        let world = app.world_mut();
        let window = world.spawn(Window::default()).id();
        let second = world.spawn(Window::default()).id();
        let pixels = UVec2::new(1920, 1280);
        assert!(resize_native_window(world, window, pixels, Some(2.)));
        assert!(!resize_native_window(world, window, pixels, Some(2.)));
        assert!(!resize_native_window(world, window, UVec2::ZERO, None));
        assert!(!resize_native_window(world, window, pixels, Some(f32::NAN)));
        assert!(resize_native_window(
            world,
            window,
            UVec2::new(1220, 900),
            None
        ));
        assert!(resize_native_window(world, second, pixels, Some(1.5)));
        assert!(resize_native_window(
            world,
            window,
            UVec2::new(1220, 900),
            Some(1.)
        ));
        let sizes = world
            .resource_mut::<Messages<WindowResized>>()
            .drain()
            .collect::<Vec<_>>();
        assert_eq!(sizes.len(), 4);
        assert_eq!(
            sizes[0],
            WindowResized {
                window,
                width: 960.,
                height: 640.
            }
        );
        assert_eq!(
            sizes[1],
            WindowResized {
                window,
                width: 610.,
                height: 450.
            }
        );
        assert_eq!(sizes[2].window, second);
        assert_eq!(
            sizes[3],
            WindowResized {
                window,
                width: 1220.,
                height: 900.
            }
        );
        assert_eq!(
            world.resource::<Messages<WindowScaleFactorChanged>>().len(),
            3
        );
        world.despawn(window);
        assert!(!resize_native_window(world, window, pixels, None));
    }
}

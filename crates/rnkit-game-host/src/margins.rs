//! Native windows expose safe content coordinates in pixels. Embedded views
//! can already be laid out inside a safe area, so leave their overrides alone.
#![cfg(any(test, target_os = "ios", target_os = "android"))]
use bevy::prelude::*;
use rnkit_game_ui::Insets;

fn margins(view: Vec2, origin: Vec2, extent: Vec2, scale: f32) -> Insets {
    let end = origin + extent;
    if !scale.is_finite()
        || scale <= 0.
        || !view.is_finite()
        || !end.is_finite()
        || !extent.cmpgt(Vec2::ZERO).all()
        || !origin.cmpge(Vec2::ZERO).all()
        || !end.cmple(view + Vec2::ONE).all()
        || extent == view
    {
        return Insets::default();
    }
    let tail = (view - end).max(Vec2::ZERO) / scale;
    Insets {
        left: origin.x / scale,
        right: tail.x,
        top: origin.y / scale,
        bottom: tail.y,
    }
}

#[cfg(any(target_os = "ios", target_os = "android"))]
pub(super) fn read(
    _main: bevy::ecs::system::NonSendMarker,
    windows: Query<(Entity, &Window), With<bevy::window::PrimaryWindow>>,
    mut controls: ResMut<super::Controls>,
) {
    let Ok((entity, window)) = windows.single() else {
        return;
    };
    let physical = window.resolution.physical_size().as_vec2();
    let scale = window.scale_factor();
    let sample = bevy::winit::WINIT_WINDOWS.with(|all| {
        let all = all.try_borrow().ok()?;
        let _native = all.get_window(entity)?;
        #[cfg(target_os = "ios")]
        {
            let start = _native.inner_position().ok()?;
            let screen = _native.outer_position().ok()?;
            let content = _native.inner_size();
            let origin = vec2((start.x - screen.x) as f32, (start.y - screen.y) as f32);
            Some(margins(
                physical,
                origin,
                vec2(content.width as f32, content.height as f32),
                scale,
            ))
        }
        #[cfg(target_os = "android")]
        {
            let c = bevy::android::ANDROID_APP.get()?.content_rect();
            let origin = vec2(c.left as f32, c.top as f32);
            Some(margins(
                physical,
                origin,
                vec2(c.right as f32, c.bottom as f32) - origin,
                scale,
            ))
        }
    });
    if let Some(value) = sample
        && value != controls.insets
    {
        controls.insets = value;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn full_bleed_and_constrained_views() {
        let view = vec2(2600., 1200.);
        let origin = vec2(159., 0.);
        let safe = vec2(2279., 1137.);
        let area = margins(view, origin, safe, 3.);
        assert_eq!(
            area,
            Insets {
                left: 53.,
                right: 54.,
                top: 0.,
                bottom: 21.
            }
        );
        // Embedding inside a previously cropped layout must not inset twice.
        assert_eq!(margins(safe, origin, safe, 3.), Insets::default());
        for extent in [Vec2::ZERO, view.yx(), Vec2::NAN] {
            assert_eq!(margins(view, origin, extent, 3.), Insets::default());
        }
    }
}

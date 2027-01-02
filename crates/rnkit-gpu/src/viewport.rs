//! Aspect-preserving mapping between a game and a rectangle in logical window
//! units. The world origin is the center. Positive Y points down, like touch
//! input. Invert Y once when translating into a Y-up camera.
use bevy::math::{Rect, Vec2};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ViewFit {
    /// Show all content, allowing space around it.
    Contain,
    /// Fill the destination, cropping excess content symmetrically.
    Cover,
    /// Use an integer physical-pixel scale when the reference fits.
    /// Smaller destinations fall back to fractional containment.
    PixelPerfect,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GameViewport {
    bounds: Rect,
    reference: Vec2,
    origin: Vec2,
    scale: f32,
}

impl GameViewport {
    /// Returns None when the view is detached, minimized or invalid.
    pub fn new(bounds: Rect, reference: Vec2, fit: ViewFit, pixels_per_point: f32) -> Option<Self> {
        if !bounds.min.is_finite()
            || !bounds.max.is_finite()
            || !reference.is_finite()
            || !pixels_per_point.is_finite()
            || bounds.size().min_element() <= 0.
            || reference.min_element() * 0.5 <= 0.
            || pixels_per_point <= 0.
        {
            return None;
        }
        let ratios = bounds.size() / reference;
        let mut scale = ratios.min_element();
        let mut origin = bounds.center();
        match fit {
            ViewFit::Cover => scale = ratios.max_element(),
            ViewFit::PixelPerfect if scale * pixels_per_point >= 1. => {
                scale = (scale * pixels_per_point).floor() / pixels_per_point;
                let corner = origin - reference * (0.5 * scale);
                let snapped = (corner * pixels_per_point).round() / pixels_per_point;
                origin += snapped - corner;
            }
            _ => {}
        }
        (scale.is_finite() && scale > 0. && origin.is_finite()).then_some(Self {
            bounds,
            reference,
            origin,
            scale,
        })
    }

    /// Magnify around a point, constraining the camera at the edges.
    pub fn zoomed(mut self, center: Vec2, factor: f32) -> Self {
        if factor > 1. && center.is_finite() && (self.scale * factor).is_finite() {
            self.scale *= factor;
            let limit = ((self.reference - self.bounds.size() / self.scale) * 0.5).max(Vec2::ZERO);
            self.origin = self.bounds.center() - center.clamp(-limit, limit) * self.scale;
        }
        self
    }

    pub fn bounds(self) -> Rect {
        self.bounds
    }
    /// Visible part of the reference rectangle after zooming, snapping and
    /// clipping, in the same logical window units as pointer events.
    pub fn visible_bounds(self) -> Rect {
        let half = self.reference * 0.5;
        Rect {
            min: self.world_to_screen(-half).max(self.bounds.min),
            max: self.world_to_screen(half).min(self.bounds.max),
        }
    }
    pub fn scale(self) -> f32 {
        self.scale
    }
    pub fn world_to_screen(self, world: Vec2) -> Vec2 {
        self.origin + world * self.scale
    }
    /// Includes areas outside the reference. Useful when positioning a HUD.
    pub fn screen_to_world(self, point: Vec2) -> Vec2 {
        (point - self.origin) / self.scale
    }
    /// Input in margins, off-view or at the exclusive right/bottom edge is ignored.
    pub fn pick(self, point: Vec2) -> Option<Vec2> {
        // Test in screen space. Dividing first can round a point exactly on
        // the right edge back into the world, or exclude the left edge.
        let rect = self.visible_bounds();
        if !point.cmpge(rect.min).all() || !point.cmplt(rect.max).all() {
            return None;
        }
        let half = self.reference * 0.5;
        Some(
            self.screen_to_world(point)
                .clamp(-half, half.map(f32::next_down)),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::math::vec2;
    const WORLD: Vec2 = Vec2::new(960., 540.);

    #[test]
    fn round_trip_and_ignore_bars_in_nonzero_origin_view() {
        for size in [
            vec2(320., 180.),
            vec2(390., 844.),
            vec2(1800., 620.),
            vec2(1024., 768.),
        ] {
            let bounds = Rect::from_corners(vec2(35., 27.), vec2(35., 27.) + size);
            let v = GameViewport::new(bounds, WORLD, ViewFit::Contain, 2.).unwrap();
            for p in [Vec2::ZERO, vec2(-402., -233.), vec2(479., 269.)] {
                assert!(v.pick(v.world_to_screen(p)).unwrap().distance(p) < 0.001);
            }
            assert_eq!(v.pick(bounds.max), None);
            if size.x / size.y != WORLD.x / WORLD.y {
                assert_eq!(v.pick(bounds.min + Vec2::ONE), None);
            }
            assert_eq!(v.pick(Vec2::NAN), None);
        }
    }

    #[test]
    fn pixel_perfect_uses_physical_pixels_and_snaps_top_left() {
        let area = Rect::new(0., 0., 313., 167.);
        let size = vec2(128., 72.);
        let v = GameViewport::new(area, size, ViewFit::PixelPerfect, 2.625).unwrap();
        assert!((v.scale() * 2.625 - 6.).abs() < 1e-5);
        let pos = v.world_to_screen(-size * 0.5) * 2.625;
        assert!(pos.distance(pos.round()) < 0.001);
        let small = GameViewport::new(area, WORLD, ViewFit::PixelPerfect, 1.).unwrap();
        assert!(small.scale() < 1. && small.scale() > 0.);
    }

    #[test]
    fn cover_and_zoom_do_not_admit_cropped_input() {
        let bounds = Rect::new(0., 0., 540., 540.);
        let v = GameViewport::new(bounds, WORLD, ViewFit::Cover, 1.).unwrap();
        assert_eq!(v.scale(), 1.);
        assert_eq!(v.pick(v.world_to_screen(vec2(-320., 0.))), None);
        let z = v.zoomed(vec2(450., 230.), 2.);
        assert_eq!(z.pick(bounds.center()), Some(vec2(345., 135.)));
        assert_eq!(z.pick(vec2(539., 539.)), Some(vec2(479.5, 269.5)));
        assert_eq!(v.zoomed(Vec2::ZERO, f32::NAN), v);
    }

    #[test]
    fn detached_or_invalid_view_never_produces_a_camera() {
        for sz in [Vec2::ZERO, vec2(0., 420.), Vec2::NAN, Vec2::INFINITY] {
            assert!(
                GameViewport::new(
                    Rect {
                        min: Vec2::ZERO,
                        max: sz
                    },
                    WORLD,
                    ViewFit::Contain,
                    1.
                )
                .is_none()
            );
            assert!(
                GameViewport::new(Rect::new(0., 0., 960., 540.), sz, ViewFit::Contain, 1.)
                    .is_none()
            );
        }
    }
}

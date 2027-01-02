//! Letterbox a logical screen in an existing surface. A single transform
//! drives the scene, HUD guides and picking, without resizing the native view.
use crate::{
    scene::{NodeId, RenderNode, SceneCamera, SceneLens},
    ui::{Hud, Insets},
    viewport::{GameViewport, ViewFit},
};
use bevy::math::{Rect, Vec2, vec2};

/// A fitted scene in local layout points. Coordinates start at the top left.
/// Recompute on resize or when the source camera or safe area changes.
#[derive(Clone, Copy, Debug)]
pub struct SceneFrame {
    map: GameViewport,
    reference: Vec2,
    bounds: Rect,
    safe: Rect,
    camera: SceneCamera,
    lens: SceneLens,
}

impl SceneCamera {
    /// Fit a reference screen into a full GameView, preserving aspect ratio.
    /// Insets are in reference points and only affect the HUD safe rectangle.
    /// Returns None for an invalid camera, dimensions or insets.
    ///
    /// Use the resulting camera for the full 3D target, or its lens for 2D.
    /// Mask the margins after drawing. This adjusts projection, not GPU cost.
    pub fn fit_frame(self, size: Vec2, reference: Vec2, insets: Insets) -> Option<SceneFrame> {
        let map = GameViewport::new(
            Rect {
                min: Vec2::ZERO,
                max: size,
            },
            reference,
            ViewFit::Contain,
            1.,
        )?;
        let hud = Hud::new(reference, insets, 1.)?;
        let half = reference * 0.5;
        let point = |v| map.world_to_screen(v - half).clamp(Vec2::ZERO, size);
        let bounds = map.visible_bounds();
        let safe = Rect {
            min: point(hud.safe.min),
            max: point(hud.safe.max),
        };
        if !safe.max.cmpgt(safe.min).all() {
            return None;
        }
        let camera = match self {
            Self::Planar {
                center,
                points_per_unit,
            } => Self::Planar {
                center,
                points_per_unit: points_per_unit * map.scale(),
            },
            Self::Spatial { pose, fov_y } => {
                // Keep focal length equal to the reference projection scaled
                // by the fit. A short frame inside a tall surface needs a
                // wider full-surface vertical FOV, even at the same distance.
                if !(fov_y > 0. && fov_y < std::f32::consts::PI) {
                    return None;
                }
                let factor = size.y / (reference.y * map.scale());
                Self::Spatial {
                    pose,
                    fov_y: 2. * ((0.5 * fov_y).tan() * factor).atan(),
                }
            }
        };
        let lens = camera.lens(size)?;
        Some(SceneFrame {
            map,
            reference,
            bounds,
            safe,
            camera,
            lens,
        })
    }
}

impl SceneFrame {
    /// Camera to use when rendering into the entire containing view.
    pub fn camera(self) -> SceneCamera {
        self.camera
    }
    pub fn lens(self) -> SceneLens {
        self.lens
    }
    /// Visible game rectangle in containing-view points.
    pub fn bounds(self) -> Rect {
        self.bounds
    }
    /// Safe HUD rectangle in containing-view points.
    pub fn safe_area(self) -> Rect {
        self.safe
    }
    pub fn scale(self) -> f32 {
        self.map.scale()
    }
    /// Convert reference points to containing-view points.
    pub fn to_surface(self, point: Vec2) -> Vec2 {
        self.map.world_to_screen(point - self.reference * 0.5)
    }
    /// Convert a new contact to reference points. Excludes all letterboxing
    /// and the right/bottom edges. In-progress drags may use the lens directly.
    pub fn to_reference(self, point: Vec2) -> Option<Vec2> {
        if !point.cmpge(self.bounds.min).all() || !point.cmplt(self.bounds.max).all() {
            return None;
        }
        // A subpixel contact just inside the edge can round to the reference
        // width or height. Keep valid coordinates safe for integer indexing.
        Some(((point - self.bounds.min) / self.scale()).min(self.reference.map(f32::next_down)))
    }
    pub fn pick(self, nodes: &[RenderNode], point: Vec2) -> Option<NodeId> {
        self.to_reference(point)?;
        self.lens.pick(nodes, point)
    }
    /// Pick the authored scene, including aspect-correct sprite bounds.
    pub fn pick_scene(self, player: &crate::scene::ScenePlayer, point: Vec2) -> Option<NodeId> {
        self.to_reference(point)?;
        self.lens.pick_scene(player, point)
    }
    /// Outside strips for a final overlay. Zero-area strips are omitted.
    pub fn margins(self) -> impl Iterator<Item = Rect> {
        let size = self.map.bounds().max;
        let Rect { min, max } = self.bounds;
        [
            (Vec2::ZERO, vec2(size.x, min.y)),
            (vec2(0., max.y), size),
            (vec2(0., min.y), vec2(min.x, max.y)),
            (vec2(max.x, min.y), vec2(size.x, max.y)),
        ]
        .into_iter()
        .filter_map(|(min, max)| max.cmpgt(min).all().then_some(Rect { min, max }))
    }
}

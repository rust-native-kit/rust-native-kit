//! Layout and picking use the same rectangles, in logical window units.
//! The game only knows the part of the window that its host gave it.
use crate::model::{Mode, PROPERTIES};
use bevy::prelude::*;
use rnkit_game::viewport::{GameViewport, ViewFit};

pub const TOOLS: usize = 11;
pub const ZOOM: usize = TOOLS - 1;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Hit {
    Edit,
    Switch,
    Reset,
    Pause,
    Diagnostics,
    Tool(usize),
    Property(usize, i32),
    Close,
    World(Vec2),
    Background,
}
impl Hit {
    pub fn point(self) -> Option<Vec2> {
        if let Self::World(p) = self {
            Some(p)
        } else {
            None
        }
    }
}

pub const ACTIONS: [Hit; 4] = [Hit::Edit, Hit::Switch, Hit::Reset, Hit::Pause];

#[derive(Clone, Copy)]
pub struct Layout {
    pub size: Vec2,
    pub scene: GameViewport,
    pub editing: bool,
    pub focus: Option<Vec2>,
    pub rails: bool,
    pub title: Option<Rect>,
    pub score: Rect,
    pub actions: [Rect; 4],
    pub tools: [Rect; TOOLS],
    pub info: Rect,
    pub panel: Rect,
}

fn slot(r: Rect, cols: usize, rows: usize, index: usize) -> Rect {
    debug_assert!(index < rows * cols);
    let step = r.size() / vec2(cols as f32, rows as f32);
    let min = r.min + step * vec2((index % cols) as f32, (index / cols) as f32);
    Rect::from_corners(min, min + step)
}
fn inside(r: Rect, pos: Vec2) -> bool {
    pos.cmpge(r.min).all() && pos.cmplt(r.max).all()
}

impl Layout {
    pub fn new(size: Vec2, mobile_window: bool, editing: bool, focus: Option<Vec2>) -> Self {
        // Embedded hosts already inset their native container. Standalone
        // mobile windows also need room for system gestures.
        let inset = if mobile_window {
            (size * vec2(0.055, 0.046)).min(vec2(54., 20.))
        } else {
            Vec2::ZERO
        };
        let safe = Rect::from_corners(inset, size - inset);
        let w = safe.width();
        let h = safe.height();
        let rails = w >= 436. && w / h >= 2.65;
        let (bounds, title, score, actions, tools, info) = if rails {
            // An embedded, very wide view has room to the sides of the board.
            let rail = ((w - 1.94 * h) * 0.5).clamp(112., 202.).min(w * 0.265);
            let l = Rect::from_corners(inset, inset + vec2(rail, h));
            let r = Rect::from_corners(safe.max - vec2(rail, h), safe.max);
            let board = Rect::new(l.max.x, safe.min.y, r.min.x, safe.max.y);
            let actions = std::array::from_fn(|i| slot(l, 2, 4, i + 2));
            let tools = std::array::from_fn(|i| match i {
                7 | 8 => slot(l, 2, 4, i - 1), // undo / redo
                9 => slot(l, 2, 4, 1),         // save, next to the selected cell
                ZOOM => slot(r, 2, 4, 7),
                _ => slot(r, 2, 4, i),
            });
            let title = (!editing).then(|| slot(l, 1, 4, 0));
            let score = if editing {
                slot(l, 2, 4, 0)
            } else {
                slot(l, 1, 4, 3)
            };
            (board, title, score, actions, tools, r)
        } else {
            let wrap = w < 490.;
            let rows = if editing && wrap { 2. } else { 1. };
            let bar = (h * 0.115).clamp(40., 56.).min(h * 0.45 / (1. + rows));
            let top = Rect::from_corners(safe.min, safe.min + vec2(w, bar));
            let footer = Rect::from_corners(safe.max - vec2(w, bar * rows), safe.max);
            let board = Rect::new(safe.min.x, top.max.y, safe.max.x, footer.min.y);
            let title_width = if w >= 605. { (w * 0.235).min(240.) } else { 0. };
            let title = (title_width > 0.)
                .then(|| Rect::from_corners(top.min, top.min + vec2(title_width, bar)));
            let button = (0.158 * w).min(if w >= 800. { 98. } else { 74. });
            let first = Rect::from_corners(
                top.min + vec2(title_width, 0.),
                top.min + vec2(title_width + button, bar),
            );
            let last = Rect::from_corners(top.max - vec2(button * 3., bar), top.max);
            let actions = [
                first,
                slot(last, 3, 1, 0),
                slot(last, 3, 1, 1),
                slot(last, 3, 1, 2),
            ];
            let score = Rect::new(first.max.x, top.min.y, last.min.x, top.max.y);
            let tools = std::array::from_fn(|i| {
                if wrap {
                    if i < 6 {
                        slot(footer, 6, 2, i)
                    } else {
                        slot(footer, 5, 2, i - 1)
                    }
                } else {
                    slot(footer, TOOLS, 1, i)
                }
            });
            (board, title, score, actions, tools, footer)
        };
        // Use the full playable height between the controls. The 2D grid is
        // 840 x 432. The same envelope contains the projected 3D board.
        let mut scene = GameViewport::new(bounds, vec2(960., 456.), ViewFit::Contain, 1.)
            .expect("window dimensions checked by the host");
        if let Some(center) = focus {
            scene = scene.zoomed(center, 2.);
        }
        let panel_size = bounds.size().min(vec2(310., 270.));
        let panel = Rect::from_center_size(
            vec2(bounds.max.x - panel_size.x * 0.5, bounds.center().y),
            panel_size,
        );
        Self {
            size,
            scene,
            editing,
            focus,
            rails,
            title,
            score,
            actions,
            tools,
            info,
            panel,
        }
    }
    pub fn row(&self, i: usize) -> Rect {
        slot(self.panel, 1, PROPERTIES.len() + 1, i)
    }
    pub fn field(&self, row: usize, right: usize) -> Rect {
        let r = self.row(row);
        let w = (r.width() * 0.2).min(56.);
        let p = r.max - vec2(w * right as f32, 0.);
        Rect::from_corners(p - vec2(w, r.height()), p)
    }
    pub fn hit(&self, p: Vec2, inspector: bool) -> Hit {
        for (r, action) in self.actions.iter().zip(ACTIONS) {
            if inside(*r, p) {
                return action;
            }
        }
        if !self.editing && inside(self.score, p) {
            return Hit::Diagnostics;
        }
        if self.editing {
            if let Some(i) = self.tools.iter().position(|r| inside(*r, p)) {
                return Hit::Tool(i);
            }
            if inspector {
                if inside(self.field(0, 0), p) {
                    return Hit::Close;
                }
                for i in 0..PROPERTIES.len() {
                    if inside(self.row(i + 1), p) {
                        let sign = if inside(self.field(i + 1, 0), p) {
                            1
                        } else if inside(self.field(i + 1, 1), p) {
                            -1
                        } else {
                            0
                        };
                        return Hit::Property(i, sign);
                    }
                }
                return Hit::Background;
            }
        }
        self.scene
            .pick(p)
            .map(Hit::World)
            .unwrap_or(Hit::Background)
    }
    /// If a short view has no free corner for a status caption, put it
    /// inside the settings header. Never overlap a value or touch target.
    pub fn caption(&self, inspector: bool) -> (Rect, bool) {
        let mut area = self.scene.bounds();
        if inspector && self.panel.min.y - area.min.y < 60. {
            area.max.x = self.panel.min.x;
            return (area, area.width() < 165.);
        }
        (area, false)
    }

    pub fn screen_center(&self) -> Vec2 {
        self.scene.screen_to_world(self.size * 0.5)
    }
}

/// Projected cell center, including the inclination of the 3D camera.
pub fn cell_center(mode: Mode, x: usize, y: usize) -> Vec2 {
    let p = vec2(x as f32 - 7., y as f32 - 4.);
    if mode == Mode::Harbor {
        p * vec2(56., 48.) + vec2(0., 8.)
    } else {
        p * vec2(960., 768.) / 17.2
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        editor::cell_at,
        model::{H, W},
    };

    const WINDOWS: [Vec2; 10] = [
        Vec2::new(320., 180.),
        Vec2::new(390., 844.),
        Vec2::new(1024., 768.),
        Vec2::new(960., 540.),
        Vec2::new(640., 360.),
        Vec2::new(844., 390.),
        Vec2::new(574., 157.),
        Vec2::new(539., 143.),
        Vec2::new(1280., 720.),
        Vec2::new(2560., 1080.),
    ];
    #[test]
    fn score_toggles_diagnostics_only_in_play_mode() {
        for size in WINDOWS {
            for mobile in [true, false] {
                let play = Layout::new(size, mobile, false, None);
                assert_eq!(play.hit(play.score.center(), false), Hit::Diagnostics);
                let edit = Layout::new(size, mobile, true, None);
                assert_ne!(edit.hit(edit.score.center(), false), Hit::Diagnostics);
            }
        }
    }

    #[test]
    fn header_tools_and_panel_use_their_render_rectangles() {
        for size in WINDOWS {
            for mobile in [false, true] {
                let l = Layout::new(size, mobile, true, None);
                let (caption, heading) = l.caption(true);
                assert!(
                    heading
                        || caption.max.x <= l.panel.min.x
                        || l.panel.min.y - caption.min.y >= 60.
                );
                for (r, action) in l.actions.iter().zip(ACTIONS) {
                    assert_eq!(l.hit(r.center(), false), action);
                    assert_eq!(l.hit(r.center(), true), action);
                }
                for (i, r) in l.tools.iter().enumerate() {
                    assert!(
                        r.min.cmpge(Vec2::splat(-0.001)).all() && r.max.cmple(size + 0.001).all()
                    );
                    assert_eq!(l.hit(r.center(), false), Hit::Tool(i), "{size} tool {i}");
                    assert_eq!(l.hit(r.center(), true), Hit::Tool(i));
                    assert!(l.scene.pick(r.center()).is_none());
                }
                for row in 0..PROPERTIES.len() {
                    for (col, dir) in [(1, -1), (0, 1)] {
                        let button = l.field(row + 1, col);
                        assert_eq!(l.hit(button.center(), true), Hit::Property(row, dir));
                    }
                }
                assert_eq!(l.hit(l.field(0, 0).center(), true), Hit::Close);
                assert!(l.hit(l.scene.bounds().min, true).point().is_none());
            }
        }
    }

    #[test]
    fn every_projected_cell_is_pickable_in_both_dimensions() {
        for size in WINDOWS {
            for mode in [Mode::Harbor, Mode::Grove] {
                for mobile in [false, true] {
                    let l = Layout::new(size, mobile, true, None);
                    for y in 0..H {
                        for x in 0..W {
                            let p = l.scene.world_to_screen(cell_center(mode, x, y));
                            let picked = l.hit(p, false).point().and_then(|pos| cell_at(mode, pos));
                            assert_eq!(picked, Some((x, y)), "{size} {mode:?}");
                        }
                    }
                    assert_eq!(l.hit(vec2(-1., 0.), false), Hit::Background);
                    assert_eq!(l.hit(size, false), Hit::Background);
                }
            }
        }
    }

    #[test]
    fn zoom_preserves_the_selected_cell_and_control_sizes() {
        for size in WINDOWS {
            let fit = Layout::new(size, false, true, None);
            for (x, y) in [(0, 0), (7, 4), (14, 8)] {
                let mode = Mode::Harbor;
                let p = cell_center(mode, x, y);
                let zoom = Layout::new(size, false, true, Some(p));
                assert_eq!(zoom.actions, fit.actions);
                assert_eq!(zoom.tools, fit.tools);
                assert_eq!(zoom.scene.scale(), fit.scene.scale() * 2.);
                let pick = zoom
                    .hit(zoom.scene.world_to_screen(p), false)
                    .point()
                    .unwrap();
                assert_eq!(cell_at(mode, pick), Some((x, y)));
            }
        }
    }
    #[test]
    fn compact_embedded_view_uses_both_sides_and_keeps_board_height() {
        let size = vec2(539., 143.);
        let l = Layout::new(size, false, true, None);
        assert!(l.rails);
        assert_eq!(l.scene.bounds().height(), size.y);
        for b in l.tools.iter().chain(&l.actions) {
            assert!(b.width() >= 54. && b.height() >= 35.);
        }
        let portrait = Layout::new(vec2(390., 844.), true, true, None);
        assert!(portrait.tools[0].center().y < portrait.tools[6].center().y);
    }
}

//! A game HUD uses the logical point space of its containing RNKit view.
//! The host decides the view size. The HUD handles internal anchors and touch.
use bevy::math::{Rect, Vec2, vec2};
use rnkit_game_input::{Action, Actions, Contact, PointerEvent};

/// Distance from each edge of the containing view, in layout points.
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Insets {
    pub left: f32,
    pub right: f32,
    pub top: f32,
    pub bottom: f32,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hud {
    pub safe: Rect,
    pub scale: f32,
}
impl Hud {
    pub fn new(size: Vec2, margin: Insets, scale: f32) -> Option<Self> {
        let min = vec2(margin.left, margin.top);
        let trailing = vec2(margin.right, margin.bottom);
        let max = size - trailing;
        if !min.is_finite()
            || !max.is_finite()
            || !size.is_finite()
            || !max.cmpgt(min).all()
            || !min.cmpge(Vec2::ZERO).all()
            || !trailing.cmpge(Vec2::ZERO).all()
            || !max.cmple(size).all()
            || !scale.is_finite()
            || scale <= 0.
        {
            return None;
        }
        Some(Self {
            safe: Rect { min, max },
            scale,
        })
    }
    pub fn anchor(&self, anchor: Vec2, offset: Vec2) -> Vec2 {
        self.safe.min + self.safe.size() * anchor + self.scale * offset
    }
    pub fn rect(&self, anchor: Vec2, pivot: Vec2, offset: Vec2, size: Vec2) -> Rect {
        let dimensions = size * self.scale;
        let corner = self.anchor(anchor, offset) - pivot * dimensions;
        Rect::from_corners(corner, corner + dimensions)
    }
    pub fn bottom_left(&self, inset: Vec2) -> Vec2 {
        self.anchor(Vec2::Y, inset * vec2(1., -1.))
    }
    pub fn bottom_right(&self, inset: Vec2) -> Vec2 {
        self.anchor(Vec2::ONE, -inset)
    }
    pub fn top_left(&self, inset: Vec2) -> Vec2 {
        self.anchor(Vec2::ZERO, inset)
    }
    pub fn top_right(&self, inset: Vec2) -> Vec2 {
        self.anchor(Vec2::X, inset * vec2(-1., 1.))
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Circle {
    pub center: Vec2,
    pub radius: f32,
}
impl Circle {
    pub const fn new(center: Vec2, radius: f32) -> Self {
        Self { center, radius }
    }
    pub fn contains(&self, p: Vec2) -> bool {
        self.radius > 0. && self.center.distance_squared(p) <= self.radius * self.radius
    }
}
#[derive(Clone, Copy, Debug)]
pub struct PadButton {
    pub action: Action,
    pub circle: Circle,
}
impl PadButton {
    pub const fn new(action: Action, center: Vec2, radius: f32) -> Self {
        Self {
            action,
            circle: Circle::new(center, radius),
        }
    }
}
#[derive(Clone, Copy, Debug)]
enum Owner {
    Button(Action),
    Stick,
    Look,
}
#[derive(Clone, Copy, Debug)]
struct Capture {
    id: u64,
    owner: Owner,
    last: Vec2,
}
#[derive(Default, Debug)]
pub struct TouchPad {
    fingers: Vec<Capture>,
    pub direction: Vec2,
    pub drag: Vec2,
    pub actions: Actions,
}
impl TouchPad {
    pub fn reset(&mut self) {
        self.fingers.clear();
        self.direction = Vec2::ZERO;
        self.drag = Vec2::ZERO;
        self.actions = Actions::default();
    }
    pub fn captured(&self, id: u64) -> bool {
        self.fingers.iter().any(|c| c.id == id)
    }
    fn release(&mut self, id: u64) {
        if let Some(i) = self.fingers.iter().position(|c| c.id == id) {
            match self.fingers.swap_remove(i).owner {
                Owner::Stick => self.direction = Vec2::ZERO,
                Owner::Button(a)
                    if !self
                        .fingers
                        .iter()
                        .any(|c| matches!(c.owner,Owner::Button(b) if b==a)) =>
                {
                    self.actions.release(a)
                }
                _ => {}
            }
        }
    }
    /// Hit-test on press, retain ownership until release or cancellation.
    /// Pass the same circles to draw the controls. Call every simulation tick.
    pub fn update(
        &mut self,
        events: &[PointerEvent],
        stick: Circle,
        buttons: &[PadButton],
        look: Option<Rect>,
    ) {
        self.actions.finish_tick();
        self.drag = Vec2::ZERO;
        for &event in events {
            let p = event.position;
            let id = event.id;
            match event.phase {
                Contact::Up | Contact::Cancel => {
                    self.release(id);
                    continue;
                }
                Contact::Down => {
                    self.release(id);
                    if !p.is_finite() {
                        continue;
                    }
                    let owner = if let Some(b) = buttons.iter().rev().find(|b| b.circle.contains(p))
                    {
                        if !self.actions.held(b.action) {
                            self.actions.press(b.action);
                        }
                        Owner::Button(b.action)
                    } else if stick.contains(p)
                        && !self.fingers.iter().any(|c| matches!(c.owner, Owner::Stick))
                    {
                        Owner::Stick
                    } else if look.is_some_and(|r| r.contains(p))
                        && !self.fingers.iter().any(|c| matches!(c.owner, Owner::Look))
                    {
                        Owner::Look
                    } else {
                        continue;
                    };
                    self.fingers.push(Capture { id, owner, last: p });
                }
                Contact::Move => {}
            }
            if p.is_finite()
                && let Some(c) = self.fingers.iter_mut().find(|c| c.id == id)
            {
                match c.owner {
                    Owner::Stick => {
                        let a = (p - stick.center) / stick.radius.max(0.1);
                        let strength = ((a.length() - 0.12) / 0.65).clamp(0., 1.);
                        self.direction = a.normalize_or_zero() * strength;
                    }
                    Owner::Look => self.drag += p - c.last,
                    Owner::Button(_) => {}
                }
                c.last = p;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn safe_anchors_and_cancel_with_overlapping_touches() {
        let h = Hud::new(
            vec2(300., 200.),
            Insets {
                left: 10.,
                bottom: 20.,
                ..Default::default()
            },
            2.,
        )
        .unwrap();
        assert_eq!(h.bottom_left(Vec2::splat(5.)), vec2(20., 170.));
        let mut pad = TouchPad::default();
        let stick = Circle::new(vec2(60., 120.), 50.);
        let button = PadButton::new(Action::JUMP, vec2(220., 150.), 23.);
        let e = |id, phase, x| PointerEvent {
            id,
            phase,
            position: vec2(x, 140.),
        };
        use Contact::*;
        pad.update(
            &[e(1, Down, 90.), e(2, Down, 220.), e(3, Down, 223.)],
            stick,
            &[button],
            None,
        );
        assert!(pad.actions.pressed(Action::JUMP) && pad.direction.x > 0.7);
        pad.update(
            &[e(2, Cancel, 0.), e(1, Move, 230.)],
            stick,
            &[button],
            None,
        );
        assert!(pad.actions.held(Action::JUMP) && !pad.actions.released(Action::JUMP));
        pad.update(&[e(1, Cancel, 0.), e(3, Up, 0.)], stick, &[button], None);
        assert!(pad.actions.released(Action::JUMP));
        assert_eq!(pad.direction, Vec2::ZERO);
    }
}

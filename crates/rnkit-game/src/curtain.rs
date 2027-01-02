//! The change from one level to the next, as a picture that closes, lets the
//! game open the level behind it, and opens again.
use crate::{
    TickRate,
    scene::{ChangeStyle, SceneChange},
};

/// Keep one next to the player of a game.
///
/// ```
/// # use rnkit_game::{TickRate, scene::{ChangeStyle, Curtain, SceneChange}};
/// # let mut opened = String::new();
/// let mut curtain = Curtain::default();
/// curtain.close("cave", SceneChange::new(ChangeStyle::Fade, 0.5));
/// // Every tick. Names the level once, when nothing of the old one is seen.
/// for _ in 0..60 {
///     if let Some(level) = curtain.step(TickRate::HZ_60) {
///         opened = level;
///     }
/// }
/// assert_eq!(opened, "cave");
/// assert!(!curtain.is_active());
/// ```
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Curtain {
    change: SceneChange,
    /// The level that is not open yet.
    next: Option<String>,
    /// 0 to 1 closing, 1 to 2 opening.
    at: f32,
    last: f32,
}
impl Curtain {
    /// Go to a level. Ignored while another one is on its way, so an exit that
    /// is entered twice does no harm.
    pub fn close(&mut self, level: impl Into<String>, change: SceneChange) {
        if self.next.is_some() {
            return;
        }
        // Closes again from where it is, if it was still opening.
        let at = if self.at > 1. { 2. - self.at } else { 0. };
        *self = Self {
            change,
            next: Some(level.into()),
            at,
            last: at,
        };
    }
    /// Call once per tick. Returns the level to open now.
    pub fn step(&mut self, rate: TickRate) -> Option<String> {
        self.last = self.at;
        if !self.is_active() {
            return None;
        }
        let half = self.change.seconds * 0.5;
        if self.change.style == ChangeStyle::Cut || half <= 0. {
            (self.at, self.last) = (0., 0.);
            return self.next.take();
        }
        let step = rate.delta() / half;
        if self.next.is_none() {
            self.at += step;
            if self.at >= 2. {
                (self.at, self.last) = (0., 0.);
            }
            return None;
        }
        if self.at >= 1. {
            // The covered picture was shown. What loading costs falls here.
            return self.next.take();
        }
        self.at = (self.at + step).min(1.);
        None
    }
    /// Closing or opening. A game can ignore the player meanwhile.
    pub fn is_active(&self) -> bool {
        self.next.is_some() || self.at > 0.
    }
    /// How much is covered, 0 to 1, between the last two ticks.
    pub fn covered(&self, alpha: f32) -> f32 {
        let at = self.last + (self.at - self.last) * alpha.clamp(0., 1.);
        1. - (1. - at).abs()
    }
    /// Above everything that was drawn, text included. Call it last.
    #[cfg(feature = "2d")]
    pub fn draw(&self, canvas: &mut crate::sprites::Draw2D, alpha: f32) {
        use bevy::prelude::*;
        let part = self.covered(alpha);
        if part <= 0. {
            return;
        }
        let eased = part * part * (3. - 2. * part);
        let size = canvas.size();
        let [r, g, b] = self.change.color;
        let color = Color::srgb_u8(r, g, b);
        let full = Rect::from_corners(Vec2::ZERO, size);
        let canvas = canvas.cover();
        match self.change.style {
            ChangeStyle::Cut => {}
            _ if part >= 1. => canvas.rect(full, color),
            ChangeStyle::Fade => canvas.rect(full, color.with_alpha(eased)),
            ChangeStyle::Wipe => {
                let edge = size.x * eased;
                // In from the left, and out to the right.
                let opening = self.next.is_none();
                canvas.rect(
                    if opening {
                        Rect::new(size.x - edge, 0., size.x, size.y)
                    } else {
                        Rect::new(0., 0., edge, size.y)
                    },
                    color,
                );
            }
            ChangeStyle::Circle => {
                const SIDES: usize = 96;
                let center = size * 0.5;
                // Its sides are straight, so reach a little beyond the corners.
                let outer = center.length() * 1.01;
                let inner = center.length() * (1. - eased);
                let mut ring = canvas.quad_batch(None);
                let mut from = Vec2::X;
                for i in 1..=SIDES {
                    let to = Vec2::from_angle(std::f32::consts::TAU * i as f32 / SIDES as f32);
                    let corners = [
                        center + from * inner,
                        center + from * outer,
                        center + to * outer,
                        center + to * inner,
                    ];
                    ring.push(corners, [[0.; 2]; 2], color);
                    from = to;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(curtain: &mut Curtain, ticks: u32) -> Vec<(u32, String)> {
        let step = |i| Some((i, curtain.step(TickRate::HZ_60)?));
        (0..ticks).filter_map(step).collect()
    }
    #[test]
    fn a_level_opens_once_behind_a_closed_curtain() {
        for style in [ChangeStyle::Fade, ChangeStyle::Circle, ChangeStyle::Wipe] {
            let mut curtain = Curtain::default();
            assert_eq!(curtain.covered(1.), 0.);
            curtain.close("cave", SceneChange::new(style, 1.));
            assert!(run(&mut curtain, 10).is_empty());
            let part = curtain.covered(1.);
            assert!(part > 0.3 && part < 0.4, "{part}");
            // Between two ticks it is between both.
            assert!(curtain.covered(0.) < curtain.covered(0.5));
            curtain.close("elsewhere", SceneChange::default());
            let opened = run(&mut curtain, 21);
            assert_eq!(opened.len(), 1);
            assert_eq!(opened[0].1, "cave");
            assert_eq!(curtain.covered(1.), 1.);
            assert!(run(&mut curtain, 31).is_empty());
            assert!(!curtain.is_active() && curtain.covered(1.) == 0.);
        }
    }
    #[test]
    fn a_cut_does_not_wait_and_a_second_exit_closes_from_where_it_is() {
        let mut curtain = Curtain::default();
        curtain.close("", SceneChange::default());
        assert_eq!(run(&mut curtain, 3), [(0, String::new())]);
        assert!(!curtain.is_active());
        curtain.close("a", SceneChange::new(ChangeStyle::Fade, 1.));
        assert_eq!(run(&mut curtain, 46).len(), 1);
        let part = curtain.covered(1.);
        assert!(part > 0.3 && part < 0.7, "{part}");
        curtain.close("b", SceneChange::new(ChangeStyle::Fade, 1.));
        assert!((curtain.covered(1.) - part).abs() < 1e-5);
    }
}

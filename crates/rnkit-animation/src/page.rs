//! How one page gives way to another. A platform plays its own transition until
//! an app describes one, and then every platform plays the same.
use crate::{Animation, Curve};

/// How a page looks at the far end of a transition. Offsets are fractions of
/// the page: `offset(0.0, 1.0)` starts one full height below its place.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "vm-wire", derive(serde::Serialize, serde::Deserialize))]
pub struct PagePose {
    pub x: f32,
    pub y: f32,
    pub opacity: f32,
    pub scale: f32,
}

impl PagePose {
    pub const REST: Self = Self {
        x: 0.0,
        y: 0.0,
        opacity: 1.0,
        scale: 1.0,
    };
    pub const fn offset(mut self, x: f32, y: f32) -> Self {
        self.x = x;
        self.y = y;
        self
    }
    pub const fn opacity(mut self, value: f32) -> Self {
        self.opacity = value;
        self
    }
    pub const fn scale(mut self, value: f32) -> Self {
        self.scale = value;
        self
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "vm-wire", derive(serde::Serialize, serde::Deserialize))]
enum Style {
    Platform,
    None,
    Custom,
}

/// The motion of a page that opens, and in reverse of the same page closing.
#[derive(Debug, Clone, Copy, PartialEq)]
#[must_use]
#[cfg_attr(feature = "vm-wire", derive(serde::Serialize, serde::Deserialize))]
pub struct Transition {
    style: Style,
    enter: PagePose,
    exit: PagePose,
    animation: Animation,
}

impl Default for Transition {
    fn default() -> Self {
        Self::platform()
    }
}

impl Transition {
    const fn new(style: Style) -> Self {
        Self {
            style,
            enter: PagePose::REST,
            exit: PagePose::REST,
            animation: Animation::ease_out().duration_ms(320),
        }
    }
    /// The system's own transition. iOS, Android and Windows each have one.
    /// macOS and the web show the next page at once.
    pub const fn platform() -> Self {
        Self::new(Style::Platform)
    }
    pub const fn none() -> Self {
        Self::new(Style::None)
    }
    /// Start from two pages at rest. Describe them with `enter` and `exit`.
    pub const fn custom() -> Self {
        Self::new(Style::Custom)
    }
    /// From the trailing side, over a page that moves a little the other way.
    pub const fn slide() -> Self {
        let mut this = Self::custom();
        this.enter = PagePose::REST.offset(1.0, 0.0);
        this.exit = PagePose::REST.offset(-0.3, 0.0);
        this
    }
    /// From the bottom edge, like a sheet that fills the window.
    pub const fn slide_up() -> Self {
        let mut this = Self::custom();
        this.enter = PagePose::REST.offset(0.0, 1.0);
        this
    }
    pub const fn fade() -> Self {
        let mut this = Self::custom();
        this.enter = PagePose::REST.opacity(0.0);
        this.animation = Animation::ease_in_out().duration_ms(220);
        this
    }
    pub const fn zoom() -> Self {
        let mut this = Self::custom();
        this.enter = PagePose::REST.scale(0.92).opacity(0.0);
        this.animation = Animation::ease_out().duration_ms(240);
        this
    }
    /// Where the new page starts. Closing it moves the page back there.
    pub fn enter(mut self, pose: impl FnOnce(PagePose) -> PagePose) -> Self {
        self.style = Style::Custom;
        self.enter = pose(PagePose::REST);
        self
    }
    /// Where the page below ends up.
    pub fn exit(mut self, pose: impl FnOnce(PagePose) -> PagePose) -> Self {
        self.style = Style::Custom;
        self.exit = pose(PagePose::REST);
        self
    }
    pub const fn duration_ms(mut self, ms: u32) -> Self {
        self.animation = self.animation.duration_ms(ms);
        self
    }
    /// Curve, duration and delay of both pages.
    pub const fn animation(mut self, animation: Animation) -> Self {
        self.animation = animation;
        self
    }
    pub fn is_none(self) -> bool {
        self.style == Style::None || (self.style == Style::Custom && self.animation.is_instant())
    }
    #[doc(hidden)]
    pub fn motion(self) -> Option<PageMotion> {
        (self.style == Style::Custom).then_some(PageMotion {
            enter: self.enter,
            exit: self.exit,
            animation: self.animation,
        })
    }
    /// Plain numbers for a hot reload, which restores the open pages.
    #[doc(hidden)]
    pub fn to_parts(self) -> [f32; 16] {
        let (a, b) = (self.enter, self.exit);
        let style = match self.style {
            Style::Platform => 0.0,
            Style::None => 1.0,
            Style::Custom => 2.0,
        };
        let [x1, y1, x2, y2] = self.animation.control_points();
        let curve = f32::from(self.animation.curve() as u8);
        let (ms, delay) = (self.animation.duration(), self.animation.delay());
        [
            style,
            a.x,
            a.y,
            a.opacity,
            a.scale,
            b.x,
            b.y,
            b.opacity,
            b.scale,
            curve,
            ms as f32,
            delay as f32,
            x1,
            y1,
            x2,
            y2,
        ]
    }
    #[doc(hidden)]
    pub fn from_parts(p: [f32; 16]) -> Self {
        let pose = |p: &[f32]| PagePose::REST.offset(p[0], p[1]).opacity(p[2]).scale(p[3]);
        let mut animation = match p[9] as u8 {
            0 => Animation::linear(),
            1 => Animation::ease_in(),
            2 => Animation::ease_out(),
            3 => Animation::ease_in_out(),
            5 => Animation::bezier(p[12], p[13], p[14], p[15]),
            _ => Animation::spring(),
        };
        animation = animation.duration_ms(p[10] as u32).delay_ms(p[11] as u32);
        Self {
            style: match p[0] as u8 {
                0 => Style::Platform,
                1 => Style::None,
                _ => Style::Custom,
            },
            enter: pose(&p[1..5]),
            exit: pose(&p[5..9]),
            animation,
        }
    }
}

/// An app's own transition, ready for a platform to play.
#[doc(hidden)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PageMotion {
    pub enter: PagePose,
    pub exit: PagePose,
    pub animation: Animation,
}

impl PageMotion {
    /// The poses of the page that arrives and the page that leaves, each away
    /// from its place. Going back plays the opening in reverse.
    pub fn poses(&self, back: bool) -> (PagePose, PagePose) {
        if back {
            (self.exit, self.enter)
        } else {
            (self.enter, self.exit)
        }
    }
    pub fn curve(&self) -> Curve {
        self.animation.curve()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_description_survives_a_reload_and_reverses_on_the_way_back() {
        let up = Transition::slide_up().duration_ms(280);
        for value in [
            up,
            Transition::platform(),
            Transition::none(),
            Transition::zoom(),
        ] {
            assert_eq!(Transition::from_parts(value.to_parts()), value);
        }
        let motion = up.motion().unwrap();
        assert_eq!(motion.poses(false).0, motion.poses(true).1);
        assert!(Transition::platform().motion().is_none());
        assert!(up.duration_ms(0).is_none() && !up.is_none());
    }
}

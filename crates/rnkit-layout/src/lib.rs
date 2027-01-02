//! Logical lengths and stack layout. Hosts measure and position their own children.
/// Adapters that can update an existing control's size in place.
pub const LIVE_SIZING: bool = cfg!(any(
    target_os = "macos",
    all(windows, not(rnkit_vm_guest)),
    all(
        target_arch = "wasm32",
        target_os = "unknown",
        not(rnkit_vm_guest)
    )
));

/// Window root policy. A keyboard overlay leaves the page at its normal height.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeyboardOverlay(pub bool);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BoundSize {
    pub width: u16,
    pub height: Option<u16>,
}
mod window_options;
pub use window_options::WindowOptions;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "vm-wire", derive(serde::Serialize, serde::Deserialize))]
pub enum Axis {
    Horizontal,
    Vertical,
}

/// Whole logical units (pt, dp, DIP or CSS px), independent of font scale.
/// Zero minima leave intrinsic sizing to the host. Padding belongs inside the
/// container. Only siblings participate in gap spacing.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "vm-wire", derive(serde::Serialize, serde::Deserialize))]
pub struct Layout {
    pub min_width: u16,
    pub min_height: u16,
    /// Limit the native measurement within the immediate parent, in logical units.
    pub max_width: Option<u16>,
    pub max_height: Option<u16>,
    pub aspect: Option<(u16, u16)>,
    /// The design size of one child whose drawing fits the available rectangle.
    pub fit: Option<(u16, u16)>,
    /// Ignore the entire decorative subtree during pointer hit testing.
    pub passive: bool,
    /// Allocate native backing for the outer shadow or a non-uniform clip.
    #[doc(hidden)]
    pub shaped_surface: bool,
    /// When fixed, the corresponding length is an explicit dimension.
    pub fixed_width: bool,
    pub fixed_height: bool,
    /// Stretch across a bounded native parent, retaining any minimum.
    pub fill_width: bool,
    pub fill_height: bool,
    /// Share of the main axis in a row or column. Zero preserves native size.
    pub grow: u16,
    /// Set on a stack that must split the available space by weight.
    pub weighted: bool,
    pub gap: u16,
    pub padding: u16,
    /// Set only on the direct child of an overlay. Not part of the length word.
    pub placement: Option<Alignment>,
    /// Logical outside margins of an overlay child, included in measurement.
    pub insets: Insets,
}

impl Layout {
    /// An explicit lower bound takes precedence over a conflicting upper bound.
    pub fn resolved(mut self) -> Self {
        self.max_width = self.max_width.map(|n| n.max(self.min_width));
        self.max_height = self.max_height.map(|n| n.max(self.min_height));
        if self.fixed_width && self.fixed_height {
            self.aspect = None;
        }
        self
    }

    /// Fill bits are outside the existing packed creation flags.
    pub fn fill_bits(self) -> u8 {
        u8::from(self.fill_width) | (u8::from(self.fill_height) << 1)
    }

    #[doc(hidden)]
    pub fn stretch_width(&mut self) {
        if self.fixed_width {
            self.min_width = 0;
        }
        self.fixed_width = false;
        self.fill_width = true;
    }

    #[doc(hidden)]
    pub fn stretch_height(&mut self) {
        if self.fixed_height {
            self.min_height = 0;
        }
        self.fixed_height = false;
        self.fill_height = true;
    }

    /// The low nibble describes overlay placement. The remaining bits are
    /// independent flags shared by both cross-language adapters.
    pub fn flags(self) -> u8 {
        self.placement.map_or(0, |p| p as u8)
            | (u8::from(self.fixed_width) << 4)
            | (u8::from(self.fixed_height) << 5)
            | (u8::from(self.grow > 0) << 6)
            | (u8::from(self.weighted) << 7)
    }

    /// A child belongs to either an overlay or a linear stack. Reuse the
    /// overlay margins word for the latter's weight without another record.
    pub fn child_word(self) -> u64 {
        if self.grow > 0 {
            debug_assert!(self.placement.is_none() && self.insets == Insets::default());
            u64::from(self.grow)
        } else {
            self.insets.word()
        }
    }
}

/// Logical positions in a parent's padded content area. Start follows the
/// reading direction. The numeric values are stable command header codes.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
#[cfg_attr(feature = "vm-wire", derive(serde::Serialize, serde::Deserialize))]
pub enum Alignment {
    TopStart = 1,
    Top = 2,
    TopEnd = 3,
    Start = 4,
    #[default]
    Center = 5,
    End = 6,
    BottomStart = 7,
    Bottom = 8,
    BottomEnd = 9,
    /// Physical origin of position(x, y), independent of reading direction.
    TopLeft = 10,
}

/// Placement on one axis, relative to the reading direction.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
#[cfg_attr(feature = "vm-wire", derive(serde::Serialize, serde::Deserialize))]
pub enum Position {
    Start = 1,
    #[default]
    Center = 2,
    End = 3,
}

/// A container applies its settings before adding children and on spacing changes.
/// Uniform centered containers retain the compact layout record.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "vm-wire", derive(serde::Serialize, serde::Deserialize))]
pub struct ContentLayout {
    pub gap: u16,
    pub padding: Insets,
    pub align: Position,
}

impl Alignment {
    pub fn horizontal(self) -> Position {
        match self {
            Self::TopLeft | Self::TopStart | Self::Start | Self::BottomStart => Position::Start,
            Self::Top | Self::Center | Self::Bottom => Position::Center,
            Self::TopEnd | Self::End | Self::BottomEnd => Position::End,
        }
    }

    pub fn vertical(self) -> Position {
        match self {
            Self::TopLeft | Self::TopStart | Self::Top | Self::TopEnd => Position::Start,
            Self::Start | Self::Center | Self::End => Position::Center,
            Self::BottomStart | Self::Bottom | Self::BottomEnd => Position::End,
        }
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "vm-wire", derive(serde::Serialize, serde::Deserialize))]
pub struct Insets {
    pub start: u16,
    pub top: u16,
    pub end: u16,
    pub bottom: u16,
}

impl Insets {
    pub const fn all(value: u16) -> Self {
        Self {
            start: value,
            top: value,
            end: value,
            bottom: value,
        }
    }
    pub fn inset(self, by: u16) -> Self {
        Self {
            start: self.start.saturating_add(by),
            top: self.top.saturating_add(by),
            end: self.end.saturating_add(by),
            bottom: self.bottom.saturating_add(by),
        }
    }
    pub fn word(self) -> u64 {
        u64::from(self.start)
            | u64::from(self.top) << 16
            | u64::from(self.end) << 32
            | u64::from(self.bottom) << 48
    }
}

/// A finite displacement in logical units with subpixel precision.
#[derive(Debug, Default, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "vm-wire", derive(serde::Serialize, serde::Deserialize))]
pub struct Point(f32, f32);

// The fields are private and every constructor rejects NaN.
impl Eq for Point {}

impl Point {
    /// Panics if a coordinate is not finite or cannot fit in f32.
    pub fn new(x: impl Into<f64>, y: impl Into<f64>) -> Self {
        let (x, y) = (x.into() as f32, y.into() as f32);
        assert!(
            x.is_finite() && y.is_finite(),
            "expected finite coordinates"
        );
        Self(x, y)
    }
    pub fn x(self) -> f32 {
        self.0
    }
    pub fn y(self) -> f32 {
        self.1
    }
}

impl<X: Into<f64>, Y: Into<f64>> From<(X, Y)> for Point {
    fn from((x, y): (X, Y)) -> Self {
        Point::new(x, y)
    }
}

impl std::ops::Add for Point {
    type Output = Self;
    fn add(self, rhs: Self) -> Self {
        Self::new(self.0 + rhs.0, self.1 + rhs.1)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "vm-wire", derive(serde::Serialize, serde::Deserialize))]
pub struct ScrollSpec {
    pub axis: Axis,
    pub indicators: bool,
    pub observe: bool,
    pub ios: IosScroll,
    pub android: AndroidScroll,
    pub macos: MacScroll,
    pub windows: WindowsScroll,
}

/// Whether a scroll view shows that its content is being loaded again, at
/// the place where the person pulled it down. A view takes this value only
/// when it lets the person pull.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Refreshing(pub bool);

/// What a view asks of the scroll view around it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "vm-wire", derive(serde::Serialize, serde::Deserialize))]
#[repr(u8)]
pub enum Around {
    /// Nothing for now.
    Rest,
    /// Scroll by the least that brings the view into sight.
    Show,
    /// No finger moves it, until the next `Rest`.
    Still,
    /// Go to where the content starts, at once.
    Start,
}

/// A platform says with this offset and this maximum that the person pulled
/// the content down to load it again. No content is this long.
pub const PULLED: u32 = u32::MAX;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "vm-wire", derive(serde::Serialize, serde::Deserialize))]
pub enum ScrollTarget {
    Offset(u32),
    End,
}

impl ScrollTarget {
    /// A negative value selects the end after the native layout pass.
    pub fn wire(self) -> i64 {
        match self {
            Self::End => -1,
            Self::Offset(value) => i64::from(value),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "vm-wire", derive(serde::Serialize, serde::Deserialize))]
pub enum OverScrollMode {
    Always,
    IfContentScrolls,
    Never,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "vm-wire", derive(serde::Serialize, serde::Deserialize))]
pub struct AndroidScroll {
    pub overscroll: Option<OverScrollMode>,
    pub nested: bool,
    /// The person can pull the content down to load it again. Android puts
    /// a layout around such a scroll view when it makes it.
    #[doc(hidden)]
    pub refresh: bool,
}
impl Default for AndroidScroll {
    fn default() -> Self {
        Self {
            overscroll: None,
            nested: true,
            refresh: false,
        }
    }
}
impl AndroidScroll {
    pub fn over_scroll_mode(mut self, mode: OverScrollMode) -> Self {
        self.overscroll = Some(mode);
        self
    }
    pub fn nested_scrolling(mut self, enabled: bool) -> Self {
        self.nested = enabled;
        self
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "vm-wire", derive(serde::Serialize, serde::Deserialize))]
pub struct IosScroll {
    pub bounces: bool,
    pub directional_lock: bool,
    pub delays_content_touches: bool,
    pub can_cancel_content_touches: bool,
}
impl Default for IosScroll {
    fn default() -> Self {
        Self {
            bounces: true,
            directional_lock: true,
            delays_content_touches: false,
            can_cancel_content_touches: true,
        }
    }
}
impl IosScroll {
    pub fn bounces(mut self, enabled: bool) -> Self {
        self.bounces = enabled;
        self
    }
    /// Let UIKit delay a child's touch until it can distinguish a pan.
    /// Disable this for immediate highlight in a scrolling button strip.
    pub fn delays_content_touches(mut self, enabled: bool) -> Self {
        self.delays_content_touches = enabled;
        self
    }
    /// Allow a drag to cancel a button that already started tracking.
    pub fn can_cancel_content_touches(mut self, enabled: bool) -> Self {
        self.can_cancel_content_touches = enabled;
        self
    }
    pub fn directional_lock(mut self, enabled: bool) -> Self {
        self.directional_lock = enabled;
        self
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "vm-wire", derive(serde::Serialize, serde::Deserialize))]
pub struct MacScroll {
    pub elasticity: bool,
}
impl Default for MacScroll {
    fn default() -> Self {
        Self { elasticity: true }
    }
}
impl MacScroll {
    pub fn elasticity(mut self, enabled: bool) -> Self {
        self.elasticity = enabled;
        self
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "vm-wire", derive(serde::Serialize, serde::Deserialize))]
pub struct WindowsScroll {
    pub chaining: bool,
}
impl Default for WindowsScroll {
    fn default() -> Self {
        Self { chaining: true }
    }
}
impl WindowsScroll {
    pub fn chaining(mut self, enabled: bool) -> Self {
        self.chaining = enabled;
        self
    }
}

mod window;
pub use window::{
    Appearance, ColorScheme, FoldPosture, FoldReport, Locale, SafeArea, WidthClass, WindowFold,
    WindowMetrics, WindowReport, WindowSize, WindowSource,
};

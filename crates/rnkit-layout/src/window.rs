//! Logical window measurements and accessibility settings from the native host.
//! The host still owns the layout of every child.
use std::{any::Any, rc::Rc};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[cfg_attr(feature = "vm-wire", derive(serde::Serialize, serde::Deserialize))]
pub struct WindowSize {
    pub width: f32,
    pub height: f32,
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[cfg_attr(feature = "vm-wire", derive(serde::Serialize, serde::Deserialize))]
pub struct SafeArea {
    pub top: f32,
    pub left: f32,
    pub bottom: f32,
    pub right: f32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WidthClass {
    #[default]
    Compact,
    Medium,
    Expanded,
}
impl WindowSize {
    /// An application convention in logical units, independent of device type.
    pub fn width_class(self) -> WidthClass {
        if self.width < 600. {
            WidthClass::Compact
        } else if self.width < 840. {
            WidthClass::Medium
        } else {
            WidthClass::Expanded
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "vm-wire", derive(serde::Serialize, serde::Deserialize))]
pub enum ColorScheme {
    #[default]
    Light,
    Dark,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "vm-wire", derive(serde::Serialize, serde::Deserialize))]
pub struct Appearance {
    pub scheme: ColorScheme,
    pub high_contrast: bool,
}

/// Logical units are points on Apple platforms, dp on Android, effective
/// pixels on WinUI and CSS pixels in a browser.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "vm-wire", derive(serde::Serialize, serde::Deserialize))]
pub struct WindowMetrics {
    pub size: WindowSize,
    pub safe_area: SafeArea,
    pub appearance: Appearance,
    pub scale: f32,
    pub text_scale: f32,
    pub right_to_left: bool,
    pub reduce_motion: bool,
}
impl Default for WindowMetrics {
    fn default() -> Self {
        Self {
            size: Default::default(),
            safe_area: Default::default(),
            appearance: Default::default(),
            scale: 1.,
            text_scale: 1.,
            right_to_left: false,
            reduce_motion: false,
        }
    }
}
impl WindowMetrics {
    /// Sanitize transient native values while a window is being attached.
    pub fn normalized(mut self) -> Self {
        fn nonnegative(n: f32) -> f32 {
            if n.is_finite() { n.max(0.) } else { 0. }
        }
        fn factor(n: f32) -> f32 {
            if n.is_finite() && n > 0. { n } else { 1. }
        }
        self.size.width = nonnegative(self.size.width);
        self.size.height = nonnegative(self.size.height);
        self.safe_area.top = nonnegative(self.safe_area.top);
        self.safe_area.bottom = nonnegative(self.safe_area.bottom);
        self.safe_area.left = nonnegative(self.safe_area.left);
        self.safe_area.right = nonnegative(self.safe_area.right);
        self.scale = factor(self.scale);
        self.text_scale = factor(self.text_scale);
        self
    }
}

/// Physical position of a folding display, as reported by the window host.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FoldPosture {
    Flat,
    HalfOpen,
}

/// A fold or hinge in logical coordinates relative to the content root.
/// A vertical crease can have zero width, a horizontal one zero height.
/// A separating fold can be visible and interactive on both sides.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WindowFold {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub axis: crate::Axis,
    pub posture: FoldPosture,
    pub separating: bool,
    pub occluding: bool,
}

impl WindowFold {
    /// Ignore stale and malformed host geometry while a window changes size.
    pub fn is_valid(self) -> bool {
        [self.x, self.y, self.width, self.height]
            .iter()
            .all(|n| n.is_finite() && *n >= 0.)
            && match self.axis {
                crate::Axis::Vertical => self.height > 0.,
                crate::Axis::Horizontal => self.width > 0.,
            }
    }
}

/// A host sends the full current set, including an empty list after a fold disappears.
pub type FoldReport = Rc<dyn Fn(Vec<WindowFold>)>;
type StartFolds = Box<dyn FnOnce(FoldReport) -> Box<dyn Any>>;

pub type WindowReport = Rc<dyn Fn(WindowMetrics)>;
type Start = Box<dyn FnOnce(WindowReport) -> Box<dyn Any>>;

/// Dormant until the first environment or adaptive token is used in a window.
/// The guard owns the native subscriptions and drops with the attached host.
pub struct WindowSource(Start, Option<StartFolds>);
impl WindowSource {
    pub fn new<T: 'static>(start: impl FnOnce(WindowReport) -> T + 'static) -> Self {
        Self(Box::new(move |report| Box::new(start(report))), None)
    }
    /// Attach a window-local provider for folding displays. Hosts without a
    /// provider report an empty list. Geometry is independent of safe insets.
    pub fn with_folds<T: 'static>(mut self, start: impl FnOnce(FoldReport) -> T + 'static) -> Self {
        self.1 = Some(Box::new(move |report| Box::new(start(report))));
        self
    }
    #[doc(hidden)]
    pub fn observe_window(self, report: WindowReport, folds: FoldReport) -> Box<dyn Any> {
        let guard = (self.0)(report);
        if let Some(start) = self.1 {
            Box::new((guard, start(folds)))
        } else {
            guard
        }
    }
    #[doc(hidden)]
    pub fn observe(self, report: WindowReport) -> Box<dyn Any> {
        (self.0)(report)
    }
}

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

/// The first language of the person, as a BCP 47 tag such as `ko-KR` or
/// `zh-Hant-TW`. It is English until a host reports another.
#[derive(Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "vm-wire", derive(serde::Serialize, serde::Deserialize))]
pub struct Locale {
    bytes: [u8; 23],
    len: u8,
}
impl Default for Locale {
    fn default() -> Self {
        let mut bytes = [0; 23];
        bytes[..2].copy_from_slice(b"en");
        Self { bytes, len: 2 }
    }
}
impl Locale {
    /// Takes what a system gives: `ko-KR`, `ko_KR` and `ko_KR.UTF-8` are the
    /// same. A name that is not a language, such as `C`, is English. What
    /// follows the language, script, region and variants is left out, such
    /// as the numbering system in `ar-EG-u-nu-latn`.
    pub fn new(name: &str) -> Self {
        let name = name.split(['.', '@']).next().unwrap_or_default();
        let mut locale = Self {
            bytes: [0; 23],
            len: 0,
        };
        for (i, part) in name.split(['-', '_']).enumerate() {
            let fits = usize::from(locale.len) + part.len() + usize::from(i > 0) <= 23;
            let word = !part.is_empty() && part.bytes().all(|c| c.is_ascii_alphanumeric());
            let language =
                matches!(part.len(), 2 | 3) && part.bytes().all(|c| c.is_ascii_alphabetic());
            if !fits || !word || (i == 0 && !language) || (i > 0 && part.len() == 1) {
                break;
            }
            if i > 0 {
                locale.bytes[usize::from(locale.len)] = b'-';
                locale.len += 1;
            }
            let start = usize::from(locale.len);
            for (at, c) in part.bytes().enumerate() {
                locale.bytes[start + at] = match (i, part.len()) {
                    (0, _) => c.to_ascii_lowercase(),
                    // A region is in capitals and a script starts with one.
                    (_, 2) => c.to_ascii_uppercase(),
                    (_, 4) if at == 0 => c.to_ascii_uppercase(),
                    _ => c.to_ascii_lowercase(),
                };
            }
            locale.len += part.len() as u8;
        }
        if locale.len == 0 {
            return Self::default();
        }
        locale
    }
    /// The whole tag, such as `ko-KR`.
    pub fn tag(&self) -> &str {
        std::str::from_utf8(&self.bytes[..usize::from(self.len)]).unwrap_or("en")
    }
    /// The language alone, such as `ko`.
    pub fn language(&self) -> &str {
        self.tag().split('-').next().unwrap_or("en")
    }
    /// The country or area, such as `KR`, if the person chose one.
    pub fn region(&self) -> Option<&str> {
        self.tag().split('-').skip(1).find(|part| {
            (part.len() == 2 && part.bytes().all(|c| c.is_ascii_uppercase()))
                || (part.len() == 3 && part.bytes().all(|c| c.is_ascii_digit()))
        })
    }
}
impl std::fmt::Debug for Locale {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Locale({})", self.tag())
    }
}
impl std::fmt::Display for Locale {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.tag())
    }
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
    /// The app is in front and the person can use it. It is false while
    /// another app covers it, the screen is locked or the page is hidden.
    pub active: bool,
    pub locale: Locale,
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
            active: true,
            locale: Locale::default(),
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

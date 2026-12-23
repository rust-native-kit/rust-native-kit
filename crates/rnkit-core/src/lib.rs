//! Stable identities for one UI runtime. Tokens can cross a platform boundary.
//! The associated state and callbacks stay on the UI thread.
use std::{
    any::Any,
    cell::{Cell, RefCell},
    fmt,
    rc::Rc,
    sync::atomic::{AtomicU64, Ordering},
    thread::LocalKey,
};

/// Paths have a single canonical spelling. The platform adapter verifies
/// the origin and decodes URL segments before handing them to the resolver.
pub fn valid_page_path(path: &str) -> bool {
    if path == "/" {
        return true;
    }
    path.len() <= 4096
        && path.starts_with('/')
        && !path
            .chars()
            .any(|c| c.is_control() || c.is_whitespace() || matches!(c, '?' | '#' | '%' | '\\'))
        && path[1..]
            .split('/')
            .all(|part| !matches!(part, "" | "." | ".."))
}

/// Describes how a registered page became visible.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "vm-wire", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum VisitKind {
    /// First display or change of tab. Tab selections do not push details.
    Tab,
    /// A new detail was opened.
    Push,
    /// A page was replaced or reset.
    Replace,
    /// A detail was closed.
    Back,
    /// A browser or other external history requested this address.
    Restore,
}

/// A committed, app-local address. It never includes an origin, query or fragment.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "vm-wire", derive(serde::Serialize, serde::Deserialize))]
pub struct PageVisit {
    pub path: std::rc::Rc<str>,
    pub kind: VisitKind,
}

/// A complete set of optional accessibility overrides on one control.
/// A missing field leaves the platform default intact. A title and an
/// accessibility label can change independently.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "vm-wire", derive(serde::Serialize, serde::Deserialize))]
pub struct Accessibility {
    pub label: Option<String>,
    pub hint: Option<String>,
    pub identifier: Option<String>,
    /// Zero for ordinary content, one through six for a text heading.
    pub heading: u8,
}
impl Accessibility {
    /// Low three bits describe which UTF-8 strings follow in field order.
    #[doc(hidden)]
    pub fn flags(&self) -> u8 {
        u8::from(self.label.is_some())
            | (u8::from(self.hint.is_some()) << 1)
            | (u8::from(self.identifier.is_some()) << 2)
            | (self.heading << 3)
    }
}

/// A non-persistent action on a native single or multiline editor.
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "vm-wire", derive(serde::Serialize, serde::Deserialize))]
pub enum FieldCommand {
    Focus = 1,
    Blur = 2,
    SelectAll = 3,
    /// Opt in to the platform's single-line return action. Unlike focus
    /// commands this configuration is restored on a host reconnect.
    EnableSubmit = 4,
    /// Finish a composition and report where the caret is.
    Tell = 5,
    /// Choose what is between two places, counted in UTF-16.
    Select(u32, u32) = 6,
}
impl FieldCommand {
    /// The number that hosts in another language know it by.
    pub const fn code(self) -> u8 {
        match self {
            Self::Focus => 1,
            Self::Blur => 2,
            Self::SelectAll => 3,
            Self::EnableSubmit => 4,
            Self::Tell => 5,
            Self::Select(..) => 6,
        }
    }
}

/// A value that only the adapter of one platform can open, such as a closure
/// over a view type of that platform. Everything between a declaration and
/// the adapter passes it on unopened. Two hooks are equal when they are the
/// same allocation.
#[derive(Clone)]
pub struct Hook(Rc<dyn Any>);

impl Hook {
    pub fn new<T: 'static>(value: T) -> Self {
        Self(Rc::new(value))
    }

    #[doc(hidden)]
    pub fn from_shared<T: 'static>(value: Rc<T>) -> Self {
        Self(value)
    }
    #[doc(hidden)]
    pub fn shared<T: 'static>(&self) -> Option<Rc<T>> {
        if !self.0.is::<T>() {
            return None;
        }
        self.0.clone().downcast().ok()
    }
    /// `None` when another adapter wrote the hook.
    pub fn get<T: 'static>(&self) -> Option<&T> {
        self.0.downcast_ref()
    }
}

impl fmt::Debug for Hook {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Hook")
    }
}

impl PartialEq for Hook {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

impl Eq for Hook {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct WindowId(u64);
impl WindowId {
    /// A per-process identifier. It contains no addresses or application data.
    pub fn number(self) -> u64 {
        self.0
    }
}

macro_rules! id {
    ($ty:ident) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub struct $ty {
            window: WindowId,
            generation: u64,
        }
        impl $ty {
            pub fn window(self) -> WindowId {
                self.window
            }
            pub fn generation(self) -> u64 {
                self.generation
            }
        }
    };
}
id!(ViewId);
id!(ScopeId);
id!(BindingId);

/// Only allocating a window needs synchronization. Replacements always get
/// new generations, even when a host reuses the same control or memory.
pub struct Ids {
    window: WindowId,
    last: Cell<u64>,
}

impl Default for Ids {
    fn default() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(1);
        // Rust 1.100 has a new name for it, which earlier releases do not know.
        #[allow(deprecated)]
        let window = NEXT
            .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_add(1))
            .expect("window identifier overflow");
        Self {
            window: WindowId(window),
            last: Cell::new(0),
        }
    }
}
impl Ids {
    fn next(&self) -> u64 {
        let last = self
            .last
            .get()
            .checked_add(1)
            .expect("view generation overflow");
        self.last.set(last);
        last
    }
    pub fn window(&self) -> WindowId {
        self.window
    }
    pub fn view(&self) -> ViewId {
        ViewId {
            window: self.window,
            generation: self.next(),
        }
    }
    pub fn scope(&self) -> ScopeId {
        ScopeId {
            window: self.window,
            generation: self.next(),
        }
    }
    pub fn binding(&self) -> BindingId {
        BindingId {
            window: self.window,
            generation: self.next(),
        }
    }
}

/// Install a temporary build or dependency-tracking context. Nested scopes
/// and unwinding restore the caller without borrowing a cell across user code.
pub fn with_context<T: 'static, R>(
    key: &'static LocalKey<RefCell<Option<T>>>,
    value: T,
    run: impl FnOnce() -> R,
) -> R {
    struct Restore<T: 'static>(&'static LocalKey<RefCell<Option<T>>>, Option<T>);
    impl<T: 'static> Drop for Restore<T> {
        fn drop(&mut self) {
            self.0.replace(self.1.take());
        }
    }
    let _restore = Restore(key, key.replace(Some(value)));
    run()
}

/// Value domain for native controls. Also used to validate events at the boundary.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "vm-wire", derive(serde::Serialize, serde::Deserialize))]
pub enum LevelSpec {
    Switch,
    Slider {
        min: u16,
        max: u16,
    },
    Progress {
        max: u16,
    },
    Checkbox,
    Radio,
    /// The label carries the items. See [`ITEM_SEPARATOR`].
    Select {
        count: u16,
    },
    /// Days since 1900-01-01.
    Date,
    /// Minutes since midnight.
    Time,
    /// An activity indicator. It has no value and turns while it is shown.
    Busy {
        large: bool,
    },
}
/// Separates the label of a select from its items, and the items.
pub const ITEM_SEPARATOR: char = '\u{1f}';
/// 1900-01-01 as days since 1970-01-01.
pub const FIRST_DAY: i64 = -25_567;

impl LevelSpec {
    /// A boxless control that shows its label itself.
    pub fn labelled(self) -> bool {
        matches!(self, Self::Checkbox | Self::Radio)
    }
    pub fn bounds(self) -> (u16, u16) {
        match self {
            Self::Switch | Self::Checkbox | Self::Radio => (0, 1),
            Self::Select { count } => (0, count.saturating_sub(1)),
            Self::Date => (0, u16::MAX),
            Self::Time => (0, 1439),
            Self::Slider { min, max } => (min, max),
            Self::Progress { max } => (0, max),
            Self::Busy { .. } => (0, 0),
        }
    }
    pub fn clamp(self, value: u16) -> u16 {
        let (min, max) = self.bounds();
        value.clamp(min, max)
    }
    pub fn interactive(self) -> bool {
        !matches!(self, Self::Progress { .. } | Self::Busy { .. })
    }
}

/// The height of a native sheet, including its title and grabber.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "vm-wire", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum SheetHeight {
    /// Follow the measured content as it changes.
    Content,
    /// Logical points or dp. The result cannot exceed the available space.
    Points(u16),
    /// Percentage of the available height, clamped to 1..=100.
    Percent(u8),
}

impl From<u16> for SheetHeight {
    fn from(value: u16) -> Self {
        Self::Points(value)
    }
}

impl SheetHeight {
    #[doc(hidden)]
    pub fn resolve(self, available: u16, content: u16) -> u16 {
        let requested = match self {
            Self::Content => content,
            Self::Points(value) => value,
            Self::Percent(value) => {
                ((u32::from(available) * u32::from(value.clamp(1, 100)) + 50) / 100) as u16
            }
        };
        requested.max(1).min(available)
    }
}

// Keep Hidden and System in this order. Postcard encoded the original
// Option<bool> as None, Some(0) or Some(1).
#[doc(hidden)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "vm-wire", derive(serde::Serialize, serde::Deserialize))]
pub enum SheetGrabber {
    Hidden,
    System,
    Floating { tint: u32 },
}

#[doc(hidden)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "vm-wire", derive(serde::Serialize, serde::Deserialize))]
pub struct SheetOptions {
    pub height: Option<SheetHeight>,
    pub max_height: Option<SheetHeight>,
    pub background: Option<u32>,
    pub radius: Option<u16>,
    pub grabber: Option<SheetGrabber>,
    pub max_width: Option<u16>,
}

/// A transient destination. Adaptive uses a sheet on mobile and a modal on desktop.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
#[cfg_attr(feature = "vm-wire", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum PresentationStyle {
    #[default]
    Adaptive,
    Modal,
    Sheet,
    // Append only. Unconfigured presentations keep their original wire form.
    #[doc(hidden)]
    ConfiguredSheet(SheetOptions),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "vm-wire", derive(serde::Serialize, serde::Deserialize))]
pub struct PresentationSpec {
    pub style: PresentationStyle,
    /// Controls user-initiated dismissal. Explicit completion is always allowed.
    pub dismissible: bool,
}
impl Default for PresentationSpec {
    fn default() -> Self {
        Self {
            style: PresentationStyle::Adaptive,
            dismissible: true,
        }
    }
}
impl PresentationSpec {
    pub fn flags(self) -> u16 {
        let style = match self.style {
            PresentationStyle::Adaptive => 0,
            PresentationStyle::Modal => 1,
            PresentationStyle::Sheet | PresentationStyle::ConfiguredSheet(_) => 2,
        };
        style | (u16::from(self.dismissible) << 2)
    }

    #[doc(hidden)]
    pub fn sheet_options(self) -> Option<SheetOptions> {
        if let PresentationStyle::ConfiguredSheet(options) = self.style {
            Some(options)
        } else {
            None
        }
    }
}

/// Presentation of an existing page in an independent navigation stack.
/// The ids are native host keys local to the current window.
#[doc(hidden)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PageState {
    /// The tab owning this retained page, even when another tab is visible.
    pub tab_index: usize,
    pub container: ViewId,
    /// The native window or dialog owning this page's back input.
    pub presentation: Option<ViewId>,
    /// At most one visible detail per window or dialog receives native back.
    pub system_back: bool,
    pub previous: Option<ViewId>,
    pub title: Rc<str>,
    pub dismissible: bool,
    pub visible: bool,
    /// A detail that takes the whole window, above the tab bar.
    pub covers: bool,
}

/// One setting of a browser element. Only the web host applies it.
#[doc(hidden)]
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "vm-wire", derive(serde::Serialize, serde::Deserialize))]
pub enum WebProperty {
    Class(String),
    Toggle(String, bool),
    Attribute(String, String),
    Css(String, String),
}

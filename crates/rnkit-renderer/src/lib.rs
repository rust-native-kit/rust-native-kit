//! Synchronous host mutations. Send input back to the runtime by ViewId.
use rnkit_core::ViewId;
pub use rnkit_core::{
    Accessibility, FIRST_DAY, FieldCommand, Hook, ITEM_SEPARATOR, LevelSpec, PageState,
    PresentationSpec, PresentationStyle, SheetGrabber, SheetHeight, SheetOptions, VisitKind,
};
pub use rnkit_layout::Axis;
pub use rnkit_layout::{
    ContentLayout, Layout, Point, Position, ScrollSpec, ScrollTarget, WindowSource,
};
pub use rnkit_style::{Color, Decoration, GradientDirection, LinearGradient, Paint};
pub use rnkit_style::{Font, FontWeight, TextAlign, TextStyle};

#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "vm-wire", derive(serde::Serialize, serde::Deserialize))]
pub enum Kind {
    Presentation(PresentationSpec),
    Stack(Axis),
    Level(LevelSpec),
    Overlay,
    Scroll(ScrollSpec),
    Text,
    Button,
    /// Native button with state-dependent colors. Only observed states need input reports.
    StyledButton {
        observe: bool,
    },
    Pressable {
        observe: bool,
    },
    TextField(std::rc::Rc<str>),
    TextArea(std::rc::Rc<str>),
    /// A single line that shows dots instead of its letters.
    SecretField(std::rc::Rc<str>),
    /// A view that the platform adapter makes from the closure inside.
    Native(#[cfg_attr(feature = "vm-wire", serde(with = "crate::opaque"))] Hook),
}

/// A one-use handoff inside a single renderer. Dropping an unconsumed hook
/// still drops the control and runs its cleanup. No OS object is serialized.
#[doc(hidden)]
pub struct NativeMount<T>(std::cell::Cell<Option<T>>);

impl<T: 'static> NativeMount<T> {
    pub fn store(control: T) -> Hook {
        Hook::new(Self(std::cell::Cell::new(Some(control))))
    }
    pub fn take(hook: &Hook) -> Option<T> {
        let mount = hook.get::<Self>()?;
        Some(mount.0.take().expect("native leaf already attached"))
    }
}

/// Controls are created parent first, in child order. Hosts initialize buttons
/// enabled and receive their initial title and enabled flag before display.
/// Removal is child first. Scope boundaries are invisible to the host.
pub trait Renderer {
    /// Runtime-provided type of a mounted native view when directly accessible.
    #[cfg(debug_assertions)]
    fn native_class(&self, _id: ViewId) -> Option<String> {
        None
    }
    /// Runs once after an explicit host close has unmounted the UI.
    /// A temporary unmount or root replacement keeps this scope alive.
    fn host_closed(&mut self) {}
    /// A timer is requested only when a timeline is played.
    fn animation_clock(&self) -> Option<AnimationClock> {
        None
    }
    /// Provides a lazy native subscription. No platform observers run for
    /// declarations that never consult their environment.
    fn window_source(&self) -> Option<WindowSource> {
        None
    }
    /// The destination and its children have been mounted. Native adapters
    /// start the transition here, after sizing and initial property writes.
    fn show_presentation(&mut self, _id: ViewId) {}
    fn create(&mut self, id: ViewId, parent: Option<ViewId>, kind: Kind, layout: Layout);
    /// AppKit can keep a transformed view's logical size and native hit testing
    /// by adding a presentation container. Most renderers need no extra view.
    fn create_motion(&mut self, id: ViewId, parent: Option<ViewId>, kind: Kind, layout: Layout) {
        self.create(id, parent, kind, layout)
    }
    /// Lends the platform object of a view to a closure that the adapter of
    /// this platform wrote: after the first properties of the view, before
    /// its children. A host without platform objects only records the call.
    ///
    /// The hooks of a view are numbered from zero in the order they were
    /// declared. A later call with the same `slot` replaces what a host
    /// would apply to a new platform object.
    fn configure(&mut self, id: ViewId, slot: usize, hook: &Hook);
    /// Finish the layout of a tree that just replaced another one. Until then
    /// a platform may animate the new views from their unfinished positions.
    fn settle(&mut self) {}
    /// Finish work that needs the complete set of native siblings after a
    /// batch of edits. Also called for incremental VM updates.
    fn finish_updates(&mut self) {}
    /// Run an ephemeral operation without restoring it after a reconnect.
    /// Immediate renderers receive a reserved, non-persistent hook slot.
    fn perform(&mut self, id: ViewId, hook: &Hook) {
        self.configure(id, usize::MAX, hook)
    }
    /// Translate one overlay child relative to its measured position.
    fn set_translation(&mut self, id: ViewId, value: Point);
    /// Execute on the native viewport after pending content writes.
    fn scroll_to(&mut self, id: ViewId, target: ScrollTarget);
    fn set_paint(&mut self, id: ViewId, paint: Paint);
    fn set_text(&mut self, id: ViewId, value: &str);
    /// Remember what a control already displays, without asking the OS to
    /// replace its text. Snapshot and test renderers keep a second copy.
    fn received_text(&mut self, _id: ViewId, _value: &str) {}
    fn set_level(&mut self, id: ViewId, value: u16);
    fn received_level(&mut self, _id: ViewId, _value: u16) {}
    fn set_enabled(&mut self, id: ViewId, enabled: bool);
    /// Remove a registered native leaf for immediate reattachment to this
    /// renderer with an identical layout. On success the one-use hook owns
    /// the mount and its cleanup. On failure the leaf must remain intact
    /// for normal removal. Deferred renderers can always decline.
    fn take_native(&mut self, _id: ViewId) -> Option<Hook> {
        None
    }
    fn remove(&mut self, id: ViewId);
}

pub mod commands;

/// One visit in a container of pages, sent before the pages change. A platform
/// plays its own transition without a description. Never part of a snapshot.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PageSwitch {
    pub kind: VisitKind,
    /// The view that leaves. The next page can already be in the container.
    pub from: ViewId,
    pub transition: Transition,
}

pub use rnkit_animation::{
    Alarm, Animation, AnimationClock, Curve, Motion, MotionProbe, MotionReader, PageMotion,
    PagePose, Property as MotionProperty, Transition,
};

// Keep all enum discriminants aligned across serialization and deserialization.
// Only the bridge's named, typed cases may cross this boundary.
#[cfg(feature = "vm-wire")]
mod opaque {
    use super::Hook;
    pub fn serialize<S: serde::Serializer>(_: &Hook, _: S) -> Result<S::Ok, S::Error> {
        Err(serde::ser::Error::custom(
            "native hook cannot leave its runtime",
        ))
    }
    pub fn deserialize<'de, D: serde::Deserializer<'de>>(_: D) -> Result<Hook, D::Error> {
        Err(serde::de::Error::custom("invalid native hook"))
    }
}

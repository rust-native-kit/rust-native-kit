//! Scene HUD definitions are usable offline. The default runtime feature adds
//! safe-area layout, pointer capture, keyboard/gamepad focus and touch pads.
mod feel;
mod rich;
mod widget;
pub use feel::Feel;
pub use rich::{RichText, reveal, rich_text};
pub use widget::{Arrangement, InvalidWidget, TextAlign, Widget, WidgetKind};

#[cfg(feature = "runtime")]
mod controls;
#[cfg(feature = "runtime")]
pub use controls::*;
#[cfg(feature = "runtime")]
mod tree;
#[cfg(feature = "runtime")]
pub use tree::{
    UiCommand, UiDrag, UiDrop, UiEvent, UiEventKind, UiSource, WidgetError, WidgetId, WidgetNode,
    WidgetTree, WidgetView,
};

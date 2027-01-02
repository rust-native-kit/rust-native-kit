//! The taps of an iPhone.
use objc2::{MainThreadMarker, MainThreadOnly, rc::Retained};
use objc2_ui_kit::{
    UIImpactFeedbackGenerator as Impact, UIImpactFeedbackStyle as Style,
    UINotificationFeedbackGenerator as Notice, UINotificationFeedbackType as Kind,
    UISelectionFeedbackGenerator as Selection,
};
use std::cell::OnceCell;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tap {
    Select,
    Light,
    Medium,
    Heavy,
    Success,
    Warning,
    Failure,
}
/// Kept, because a new one is late for its first tap.
struct Taps {
    select: Retained<Selection>,
    light: Retained<Impact>,
    medium: Retained<Impact>,
    heavy: Retained<Impact>,
    notice: Retained<Notice>,
}
impl Taps {
    fn new(main: MainThreadMarker) -> Self {
        // The one that takes a view needs iOS 17.5.
        #[allow(deprecated)]
        let impact = |style| Impact::initWithStyle(Impact::alloc(main), style);
        Self {
            select: Selection::new(main),
            light: impact(Style::Light),
            medium: impact(Style::Medium),
            heavy: impact(Style::Heavy),
            notice: Notice::new(main),
        }
    }
}
/// Play a tap. Does nothing away from the main thread, and the phone stays
/// still if its owner turned this off.
pub fn feel(tap: Tap) {
    thread_local!(static TAPS: OnceCell<Taps> = const { OnceCell::new() });
    let Some(main) = MainThreadMarker::new() else {
        return;
    };
    TAPS.with(|taps| {
        let taps = taps.get_or_init(|| Taps::new(main));
        match tap {
            Tap::Select => taps.select.selectionChanged(),
            Tap::Light => taps.light.impactOccurred(),
            Tap::Medium => taps.medium.impactOccurred(),
            Tap::Heavy => taps.heavy.impactOccurred(),
            Tap::Success => taps.notice.notificationOccurred(Kind::Success),
            Tap::Warning => taps.notice.notificationOccurred(Kind::Warning),
            Tap::Failure => taps.notice.notificationOccurred(Kind::Error),
        }
    });
}

/// Tactile feedback for an accepted button press or a changed selection.
/// Call from a UI activation handler. Unsupported hosts ignore the request.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Haptic {
    Selection,
    Light,
}

impl Haptic {
    pub fn play(self) {
        #[cfg(target_os = "ios")]
        rnkit_ios::press_feedback(self == Self::Selection);

        #[cfg(target_os = "android")]
        {
            use rnkit_android::sdk::android::view::HapticFeedbackConstants as Feedback;
            rnkit_android::request_click_feedback(match self {
                Self::Selection => Feedback::CLOCK_TICK,
                Self::Light => Feedback::VIRTUAL_KEY,
            });
        }
    }
}

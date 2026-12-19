/// The bar of the system at the top of a phone, with the clock, the signal
/// and the battery. A desktop and a browser have none and ignore this.
///
/// ```ignore
/// // A dark picture fills the screen: show the clock in light letters.
/// StatusBar::new().light().apply();
/// // Leave the choice to the system again.
/// StatusBar::new().apply();
/// ```
///
/// The bar keeps what was applied last, on every screen. Call it from a
/// handler, from `on_appear` or from an effect.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct StatusBar {
    light: Option<bool>,
    hidden: bool,
}

impl StatusBar {
    /// Letters that follow the light or dark appearance, and a visible bar.
    pub fn new() -> Self {
        Self::default()
    }
    /// Light letters, for a dark screen behind the bar.
    pub fn light(mut self) -> Self {
        self.light = Some(true);
        self
    }
    /// Dark letters, for a light screen behind the bar.
    pub fn dark(mut self) -> Self {
        self.light = Some(false);
        self
    }
    /// No bar, for a picture or a video on the whole screen.
    pub fn hidden(mut self) -> Self {
        self.hidden = true;
        self
    }
    pub fn apply(self) {
        // The device channel reaches the phone from a development guest too.
        rnkit_platform::device::request(
            rnkit_platform::device::Request::StatusBar {
                light: self.light,
                hidden: self.hidden,
            },
            |_| {},
        );
    }
}

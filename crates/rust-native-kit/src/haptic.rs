/// Tactile feedback for an accepted button press or a changed selection.
/// Call from a UI activation handler. Unsupported hosts ignore the request.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum Haptic {
    Selection,
    Light,
}

impl Haptic {
    pub fn play(self) {
        // The device channel reaches the phone from a development guest too.
        let selection = self == Self::Selection;
        rnkit_platform::device::request(
            rnkit_platform::device::Request::Haptic { selection },
            |_| {},
        );
    }
}

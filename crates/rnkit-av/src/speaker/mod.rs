//! Samples that are made while they are heard.
use crate::AvError;
use std::time::Duration;

#[cfg(target_os = "android")]
#[path = "android.rs"]
mod target;
#[cfg(any(target_os = "macos", target_os = "ios"))]
#[path = "apple.rs"]
mod target;
#[cfg(not(any(target_os = "macos", target_os = "ios", target_os = "android")))]
mod target {
    use super::Fill;
    use crate::AvError;
    pub(super) enum Speaker {}
    impl Speaker {
        pub fn open(_: u32, _: u16, _: Fill) -> Result<Self, AvError> {
            Err(AvError::Unsupported)
        }
        pub fn play(&self) -> Result<(), AvError> {
            match *self {}
        }
        pub fn pause(&self) {
            match *self {}
        }
    }
}

type Fill = Box<dyn FnMut(&mut [f32], Duration) + Send>;

/// Plays samples that the app makes as they are needed, such as those of a
/// codec or a synthesizer of its own. Any thread may use it. It is silent until
/// [`play`](Self::play) and ends when it is dropped.
pub struct Speaker(target::Speaker);
impl Speaker {
    /// Play so many samples a second, from 8,000 to 192,000, in one channel or
    /// in two.
    ///
    /// `fill` runs on a thread for sound and writes every sample it is given:
    /// from -1 to 1, left and right in turn. It must not wait for long, or the
    /// sound breaks. The time it gets is how long it takes until the first of
    /// these samples is heard, which is what a picture has to wait for.
    pub fn open(
        rate: u32,
        channels: u16,
        fill: impl FnMut(&mut [f32], Duration) + Send + 'static,
    ) -> Result<Self, AvError> {
        if !(8_000..=192_000).contains(&rate) || !(1..=2).contains(&channels) {
            return Err(AvError::Unsupported);
        }
        target::Speaker::open(rate, channels, Box::new(fill)).map(Self)
    }
    /// Begin, or go on after [`pause`](Self::pause) or after a call. On iOS it
    /// is heard even when the phone is set not to ring, and it does not end what
    /// a microphone hears.
    pub fn play(&self) -> Result<(), AvError> {
        self.0.play()
    }
    /// Hold it. What the device has already is heard after that.
    pub fn pause(&self) {
        self.0.pause();
    }
}

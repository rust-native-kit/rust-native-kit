#![doc = include_str!("../README.md")]
use rust_native::device::{self, Answer, Permission};
use std::{
    cell::RefCell,
    fmt,
    future::poll_fn,
    path::Path,
    rc::Rc,
    task::{Poll, Waker},
};

#[cfg(target_os = "android")]
#[path = "android.rs"]
mod target;
#[cfg(any(target_os = "macos", target_os = "ios"))]
#[path = "apple.rs"]
mod target;
#[cfg(not(any(target_os = "macos", target_os = "ios", target_os = "android")))]
#[path = "none.rs"]
mod target;

mod speaker;
pub use speaker::Speaker;

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum AvError {
    /// The person did not allow the microphone.
    Denied,
    /// This device cannot do it: it has no such package, no microphone or speaker, or no
    /// codec for films of this size.
    Unsupported,
    /// What the system said.
    Failed(String),
}
impl fmt::Display for AvError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Denied => f.write_str("the microphone is not allowed"),
            Self::Unsupported => f.write_str("this device cannot do it"),
            Self::Failed(why) => f.write_str(why),
        }
    }
}
impl std::error::Error for AvError {}

// ----- the microphone

/// Something that hears: the device itself or a headset.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AudioInput {
    pub id: String,
    /// What the system calls it. Empty for the microphone of an Android device,
    /// which has no name of its own.
    pub name: String,
}

/// Ask the person for the microphone when needed. Name it under
/// `[package.metadata.rnkit.permissions]`.
pub async fn allow_microphone() -> Result<(), AvError> {
    type Slot = Rc<RefCell<(Option<Answer<()>>, Option<Waker>)>>;
    let slot = Slot::default();
    let filled = slot.clone();
    device::allow(Permission::Microphone, move |answer| {
        let waker = {
            let mut slot = filled.borrow_mut();
            slot.0 = Some(answer);
            slot.1.take()
        };
        if let Some(waker) = waker {
            waker.wake();
        }
    });
    let answer = poll_fn(|context| {
        let mut slot = slot.borrow_mut();
        match slot.0.take() {
            Some(answer) => Poll::Ready(answer),
            None => {
                slot.1 = Some(context.waker().clone());
                Poll::Pending
            }
        }
    });
    match answer.await {
        Answer::Ok(()) => Ok(()),
        Answer::Unsupported => Err(AvError::Unsupported),
        Answer::Nothing | Answer::Denied => Err(AvError::Denied),
    }
}

/// The microphones to choose from, the usual one first. iOS and Android tell
/// them after [`allow_microphone`]; macOS leaves the choice to its settings.
pub fn audio_inputs() -> Vec<AudioInput> {
    target::inputs()
}

/// Hears from [`open`](Self::open) until [`finish`](Self::finish) and keeps
/// every sample in one channel. Dropping it throws them away. Use it on the UI
/// thread.
pub struct Microphone(target::Microphone);
impl Microphone {
    /// Start to hear with so many samples a second, from 8,000 to 48,000. An
    /// `input` that is gone becomes the usual one.
    pub fn open(input: Option<&str>, rate: u32) -> Result<Self, AvError> {
        if !(8_000..=48_000).contains(&rate) {
            return Err(AvError::Unsupported);
        }
        target::Microphone::open(input, rate).map(Self)
    }
    /// How many samples there are so far. Call it now and then: on iOS it also
    /// goes on after a call has held the microphone.
    pub fn heard(&self) -> usize {
        self.0.heard()
    }
    pub fn finish(self) -> Vec<i16> {
        self.0.finish()
    }
}

// ----- films

/// Samples a second in a film and from [`decode_sound`], for each of the two
/// channels.
pub const FILM_RATE: u32 = 44_100;

/// Writes an MP4 with H.264 pictures and AAC sound, faster or slower than the
/// film is long. Use it on one thread of your own. A film that is not finished
/// goes away with it.
///
/// Give pictures and sounds in the order of their time, and the sounds a little
/// ahead: some encoders take no more of the one before they get the other.
pub struct FilmWriter {
    writer: target::Writer,
    size: [usize; 2],
}
impl FilmWriter {
    /// Both sides of a picture are even numbers of pixels. A file that is
    /// there already must go before.
    pub fn new(path: impl AsRef<Path>, size: [u32; 2], fps: u32) -> Result<Self, AvError> {
        let [width, height] = size;
        if width == 0 || height == 0 || width % 2 + height % 2 > 0 || fps == 0 {
            return Err(AvError::Unsupported);
        }
        Ok(Self {
            writer: target::Writer::new(path.as_ref(), size, fps)?,
            size: size.map(|side| side as usize),
        })
    }
    /// Whether it takes a picture now without a wait.
    pub fn takes_picture(&mut self) -> Result<bool, AvError> {
        self.writer.takes(false)
    }
    /// Whether it takes sounds now without a wait.
    pub fn takes_sound(&mut self) -> Result<bool, AvError> {
        self.writer.takes(true)
    }
    /// A picture that is seen from `at` on, in seconds. Four bytes for a pixel:
    /// red, green, blue and one that is not read.
    pub fn picture(&mut self, rgba: &[u8], at: f64) -> Result<(), AvError> {
        let [width, height] = self.size;
        if rgba.len() != width * height * 4 {
            return Err(AvError::Unsupported);
        }
        self.writer.picture(rgba, at)
    }
    /// What is heard next, left and right in turn.
    pub fn sound(&mut self, samples: &[i16]) -> Result<(), AvError> {
        let samples = &samples[..samples.len() & !1];
        if samples.is_empty() {
            return Ok(());
        }
        self.writer.sound(samples)
    }
    /// No picture comes any more, though sounds may.
    pub fn end_pictures(&mut self) {
        self.writer.end_pictures();
    }
    /// End the film after so many seconds. Call [`end_pictures`](Self::end_pictures)
    /// first. It waits until the file is written.
    pub fn finish(self, seconds: f64) -> Result<(), AvError> {
        self.writer.finish(seconds)
    }
}

/// All samples of a sound file, or of the sound of a film, left and right in
/// turn at [`FILM_RATE`]. It takes a while, so call it on a thread of your own.
pub fn decode_sound(path: impl AsRef<Path>) -> Option<Vec<i16>> {
    target::decode(path.as_ref())
}

#![doc = include_str!("../README.md")]
use rust_native::{
    Native, NativeEvent, NativeProp, SizeExt, State, api, native_view, on_dispose, transient_state,
};
use serde::{Deserialize, Serialize};
use std::{fmt, rc::Rc};

mod recorder;
pub use recorder::{Recorder, RecorderStatus, Recording, recorder};

#[cfg(all(not(rnkit_vm_guest), any(target_os = "macos", target_os = "ios")))]
#[path = "apple.rs"]
mod target;
#[cfg(all(not(rnkit_vm_guest), target_os = "android"))]
#[path = "android.rs"]
mod target;
#[cfg(all(not(rnkit_vm_guest), windows))]
#[path = "windows.rs"]
mod target;
#[cfg(all(target_arch = "wasm32", target_os = "unknown", not(rnkit_vm_guest)))]
#[path = "web.rs"]
mod target;
#[cfg(not(any(
    rnkit_vm_guest,
    target_os = "macos",
    target_os = "ios",
    target_os = "android",
    windows,
    all(target_arch = "wasm32", target_os = "unknown")
)))]
#[path = "none.rs"]
mod target;

/// Where a film or a sound comes from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Media {
    Url(String),
    /// A path on the device.
    File(String),
}
impl Media {
    pub fn url(url: impl Into<String>) -> Self {
        Self::Url(url.into())
    }
    pub fn file(path: impl Into<String>) -> Self {
        Self::File(path.into())
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PlayerState {
    /// Nothing is loaded.
    #[default]
    Idle,
    /// Opening, or waiting for more of the file.
    Loading,
    Playing,
    Paused,
    Ended,
    Failed,
}

/// What a player does right now. Times are in seconds.
#[derive(Debug, Default, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlayerStatus {
    pub state: PlayerState,
    pub position: f64,
    /// None before the file is open, and for a live stream.
    pub duration: Option<f64>,
    /// How far the file has arrived.
    pub buffered: f64,
    pub error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub enum MediaError {
    /// The person did not allow the microphone.
    Denied,
    /// This system or this browser cannot record, or Cargo.toml does not
    /// name the microphone under the permissions.
    Unsupported,
    /// `start` ran twice, or `stop` came without a recording.
    NotReady,
    Failed(String),
}
impl fmt::Display for MediaError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Denied => f.write_str("the microphone is not allowed"),
            Self::Unsupported => f.write_str("recording is not supported"),
            Self::NotReady => f.write_str("the recorder is not ready"),
            Self::Failed(message) => f.write_str(message),
        }
    }
}
impl std::error::Error for MediaError {}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(crate) enum Order {
    Load(Media),
    Play,
    Pause,
    Seek(f64),
    Volume(f32),
    Rate(f32),
    Repeat(bool),
}

/// Counted in the app and not in the screen, whose memory starts again with
/// every hot reload.
#[api]
pub(crate) fn next_id() -> u64 {
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(1);
    NEXT.fetch_add(1, Ordering::Relaxed)
}
#[api]
fn open_player(id: u64, report: NativeEvent<PlayerStatus>) {
    target::open(id, report)
}
#[api]
fn order(id: u64, order: Order) {
    target::order(id, order)
}
#[api]
fn close_player(id: u64) {
    target::close(id)
}
#[native_view(version = 1)]
fn video_view(look: NativeProp<Look>, id: u64) -> Native {
    target::video(look, id)
}

/// Plays one film or sound at a time. Copy it into handlers. It belongs to
/// the screen or component that made it and stops with it.
#[derive(Clone, Copy)]
pub struct Player {
    id: u64,
    status: State<PlayerStatus>,
}

/// Create a player for the current screen or component.
#[track_caller]
pub fn player() -> Player {
    let id = next_id();
    let status = transient_state(PlayerStatus::default);
    open_player(id, NativeEvent::new(move |now| status.set(now)));
    on_dispose(move || close_player(id));
    Player { id, status }
}
impl Player {
    /// Open a file without playing it.
    pub fn load(self, media: Media) {
        order(self.id, Order::Load(media));
    }
    /// Play from here, or from the start after the end.
    pub fn play(self) {
        order(self.id, Order::Play);
    }
    pub fn pause(self) {
        order(self.id, Order::Pause);
    }
    pub fn toggle(self) {
        if rust_native::untracked(|| self.is_playing()) {
            self.pause();
        } else {
            self.play();
        }
    }
    /// Go to a time in seconds.
    pub fn seek(self, seconds: f64) {
        if seconds.is_finite() {
            order(self.id, Order::Seek(seconds.max(0.)));
        }
    }
    /// From 0 to 1. iPhones leave the volume of the device to its buttons.
    pub fn volume(self, volume: f32) {
        if volume.is_finite() {
            order(self.id, Order::Volume(volume.clamp(0., 1.)));
        }
    }
    /// 1 is the normal speed. The pitch of a voice stays.
    pub fn rate(self, rate: f32) {
        if rate.is_finite() {
            order(self.id, Order::Rate(rate.clamp(0.25, 4.)));
        }
    }
    /// Start again at the end.
    pub fn repeat(self, on: bool) {
        order(self.id, Order::Repeat(on));
    }
    /// Reading it in a view keeps the view up to date: about four times a
    /// second while it plays, and at every other change.
    pub fn status(self) -> PlayerStatus {
        self.status.get()
    }
    pub fn state(self) -> PlayerState {
        self.status.with(|status| status.state)
    }
    pub fn is_playing(self) -> bool {
        self.state() == PlayerState::Playing
    }
}

/// How a picture sits in a frame of another shape.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum VideoFit {
    /// All of the picture, with space around it.
    #[default]
    Contain,
    /// No space, with the edges cut off.
    Cover,
    /// Stretched.
    Fill,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Look {
    pub controls: bool,
    pub fit: VideoFit,
}

/// The picture of a player before it is placed.
#[must_use]
pub struct Video {
    player: Player,
    controls: Rc<dyn Fn() -> bool>,
    fit: Rc<dyn Fn() -> VideoFit>,
}

/// Show the picture of `player`, with the controls of the system. Show one
/// player in one place at a time.
pub fn video(player: Player) -> Video {
    Video {
        player,
        controls: Rc::new(|| true),
        fit: Rc::new(VideoFit::default),
    }
}
impl Video {
    /// Turn the controls of the system off to draw your own.
    pub fn controls(self, on: bool) -> Self {
        self.bind_controls(move || on)
    }
    pub fn bind_controls(mut self, on: impl Fn() -> bool + 'static) -> Self {
        self.controls = Rc::new(on);
        self
    }
    pub fn fit(self, fit: VideoFit) -> Self {
        self.bind_fit(move || fit)
    }
    pub fn bind_fit(mut self, fit: impl Fn() -> VideoFit + 'static) -> Self {
        self.fit = Rc::new(fit);
        self
    }
    /// The native view. Give it a size, such as
    /// `.fill_width().aspect_ratio(16, 9)`.
    pub fn view(self) -> Native {
        let Self {
            player,
            controls,
            fit,
        } = self;
        let look = NativeProp::new(format!("video-{}", player.id), move || Look {
            controls: controls(),
            fit: fit(),
        });
        video_view(look, player.id).min_height(1)
    }
}

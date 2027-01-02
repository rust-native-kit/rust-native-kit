#![doc = include_str!("../README.md")]
use rust_native::prelude::*;
use serde::{Deserialize, Serialize};

#[cfg(all(
    not(rnkit_vm_guest),
    any(target_os = "ios", target_os = "macos", target_os = "android")
))]
mod bridge;
#[cfg(not(rnkit_vm_guest))]
#[cfg_attr(any(target_os = "ios", target_os = "macos"), path = "apple.rs")]
#[cfg_attr(target_os = "android", path = "android.rs")]
#[cfg_attr(
    not(any(target_os = "ios", target_os = "macos", target_os = "android")),
    path = "other.rs"
)]
mod platform;

/// The name of a leaderboard or an achievement. Apple lets you choose it.
/// Google Play makes one up, so give both.
#[must_use]
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Id {
    apple: String,
    google: Option<String>,
}
impl Id {
    pub fn new(apple: impl Into<String>) -> Self {
        Self {
            apple: apple.into(),
            google: None,
        }
    }
    /// The identifier that the Play Console shows, such as `CgkI…`.
    pub fn google(mut self, id: impl Into<String>) -> Self {
        self.google = Some(id.into());
        self
    }
    /// What the platform that runs this calls it.
    #[cfg_attr(
        not(any(target_os = "ios", target_os = "macos", target_os = "android")),
        allow(dead_code)
    )]
    fn here(&self) -> Result<String, ScoresError> {
        if cfg!(target_os = "android") {
            self.google.clone().ok_or(ScoresError::Unknown)
        } else {
            Ok(self.apple.clone())
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Player {
    /// The same in every session of this game.
    pub id: String,
    pub name: String,
}
/// One line of a leaderboard.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entry {
    /// Begins with one.
    pub rank: u64,
    pub name: String,
    pub score: i64,
    /// The score as the store writes it, such as `1:02.5`.
    pub text: String,
    /// The person who plays here.
    pub me: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum ScoresError {
    /// No such service on this platform, in this build or on this device.
    Unsupported,
    /// Nobody is signed in. Call [`sign_in`] first. Play goes on without it.
    SignedOut,
    Network,
    /// The service does not know this leaderboard or achievement.
    Unknown,
    Failed(String),
}
impl std::fmt::Display for ScoresError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Unsupported => f.write_str("no leaderboards are available here"),
            Self::SignedOut => f.write_str("nobody is signed in"),
            Self::Network => f.write_str("the service cannot be reached"),
            Self::Unknown => f.write_str("the service does not have this leaderboard"),
            Self::Failed(why) => write!(f, "the service refused ({why})"),
        }
    }
}
impl std::error::Error for ScoresError {}

/// Sign in to Game Center or Google Play Games. Call it once when the game
/// starts. The system shows a sheet when it needs one.
#[api]
pub async fn sign_in() -> Result<Player, ScoresError> {
    platform::sign_in().await
}
/// Send a score. The service keeps the best one.
#[api]
pub async fn submit(board: Id, score: i64) -> Result<(), ScoresError> {
    platform::submit(board, score).await
}
/// The best scores of all time, at most 25. Your own line is in it when it is
/// among them.
#[api]
pub async fn top(board: Id, count: u8) -> Result<Vec<Entry>, ScoresError> {
    platform::top(board, count.clamp(1, 25)).await
}
/// Progress of an achievement in percent. It never goes back, and 100 unlocks
/// it. On Google Play, one with less than 100 has to be made with 100 steps.
#[api]
pub async fn achieve(achievement: Id, percent: u8) -> Result<(), ScoresError> {
    platform::achieve(achievement, percent.min(100)).await
}
/// Open the page of a leaderboard that the system draws.
#[api]
pub async fn show_board(board: Id) -> Result<(), ScoresError> {
    platform::show(Some(board)).await
}
/// Open the page of the achievements that the system draws.
#[api]
pub async fn show_achievements() -> Result<(), ScoresError> {
    platform::show(None).await
}

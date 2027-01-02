//! What happened while nobody played.
use serde::{Deserialize, Serialize};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// Put it into the save file. Plants grow and coins collect while the game is
/// closed.
///
/// ```
/// # use rnkit_game_save::Away;
/// # use std::time::Duration;
/// let mut away = Away::new(Duration::from_secs(8 * 3600));
/// away.leave_at(1_000);
/// // Two hours later, one coin for every ten seconds.
/// let time = away.return_at(1_000 + 7_200);
/// assert_eq!(time.as_secs() / 10, 720);
/// // Once only.
/// assert_eq!(away.return_at(1_000 + 7_200), Duration::ZERO);
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Away {
    /// Seconds since 1970, when the game was seen last.
    last: Option<u64>,
    /// No more than this counts, however long it was.
    pub longest: Duration,
}
impl Away {
    pub fn new(longest: Duration) -> Self {
        Self {
            last: None,
            longest,
        }
    }
    fn now() -> u64 {
        let now = SystemTime::now().duration_since(UNIX_EPOCH);
        now.map_or(0, |time| time.as_secs())
    }
    /// Call when the game is saved or goes to the background.
    pub fn leave(&mut self) {
        self.leave_at(Self::now());
    }
    /// The time since the last [`Away::leave`]. Counts once.
    pub fn come_back(&mut self) -> Duration {
        self.return_at(Self::now())
    }
    /// A clock that was set back does not take anything away, and setting it
    /// forward again gives nothing for the same hours twice.
    pub fn leave_at(&mut self, seconds: u64) {
        self.last = Some(self.last.map_or(seconds, |last| last.max(seconds)));
    }
    pub fn return_at(&mut self, seconds: u64) -> Duration {
        let Some(last) = self.last else {
            self.last = Some(seconds);
            return Duration::ZERO;
        };
        self.last = Some(last.max(seconds));
        Duration::from_secs(seconds.saturating_sub(last)).min(self.longest)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_changed_clock_gives_no_time_twice() {
        let mut away = Away::new(Duration::from_secs(100));
        assert_eq!(away.return_at(50), Duration::ZERO, "the first start");
        assert_eq!(away.return_at(80).as_secs(), 30);
        assert_eq!(away.return_at(10_000).as_secs(), 100, "the longest");
        away.leave_at(20);
        assert_eq!(away.return_at(20), Duration::ZERO);
        assert_eq!(away.return_at(10_000), Duration::ZERO);
        assert_eq!(away.return_at(10_007).as_secs(), 7);
    }
}

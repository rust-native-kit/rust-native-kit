//! How many pictures a second a phone is asked for.
use bevy::prelude::Resource;
use std::time::Duration;

/// The refresh rate that a standalone game on an iPhone or iPad asks for. 60
/// without it. A warm phone gets 60 for a while, whatever is asked, because
/// the system would slow the game down much more.
///
/// `app.insert_resource(DisplayRate::new(120));`
#[derive(Resource, Clone, Copy, Debug, PartialEq)]
pub struct DisplayRate {
    /// Pictures per second while the phone is cool.
    pub fps: u32,
    /// How long it has been cool again, or None if it is not resting.
    resting: Option<Duration>,
}
impl Default for DisplayRate {
    fn default() -> Self {
        Self::new(60)
    }
}
impl DisplayRate {
    /// The highest rate on a hot phone.
    pub const WARM: u32 = 60;
    /// Time to cool down before the full rate is tried again.
    const REST: Duration = Duration::from_secs(60);

    pub const fn new(fps: u32) -> Self {
        Self { fps, resting: None }
    }
    /// What is asked for right now.
    pub fn current(&self) -> u32 {
        match self.resting {
            Some(_) => self.fps.clamp(1, Self::WARM),
            None => self.fps.max(1),
        }
    }
    /// Tell it the state of the phone. Returns what has changed, so that an
    /// unchanged resource is not marked as changed.
    #[cfg_attr(not(any(test, target_os = "ios")), allow(dead_code))]
    pub(crate) fn after(self, time: Duration, hot: bool) -> Self {
        let resting = match (hot, self.resting) {
            (true, _) => Some(Duration::ZERO),
            (false, Some(cool)) if cool + time < Self::REST => Some(cool + time),
            (false, _) => None,
        };
        Self { resting, ..self }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hot_phone_rests_for_a_minute_after_it_has_cooled() {
        let second = Duration::from_secs(1);
        let mut rate = DisplayRate::new(120);
        assert_eq!(rate.current(), 120);
        rate = rate.after(second, true);
        assert_eq!(rate.current(), 60);
        for _ in 0..59 {
            rate = rate.after(second, false);
            assert_eq!(rate.current(), 60);
        }
        // Hot again begins a new rest.
        rate = rate.after(second, true);
        for _ in 0..59 {
            rate = rate.after(second, false);
        }
        assert_eq!(rate.current(), 60);
        assert_eq!(rate.after(second, false).current(), 120);
        // A slower game is never sped up.
        assert_eq!(DisplayRate::new(30).after(second, true).current(), 30);
        assert_eq!(DisplayRate::default().current(), 60);
    }
}

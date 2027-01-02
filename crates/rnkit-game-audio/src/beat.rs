//! The beat of a song, for games that are played with the music.

/// How a press was compared with the note it belongs to.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Hit {
    /// Seconds, negative if it was early.
    Perfect(f32),
    Good(f32),
    Miss,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Beat {
    pub per_minute: f64,
    /// Seconds of the song before its first beat.
    pub first: f64,
}
impl Beat {
    pub fn new(per_minute: f64, first: f64) -> Self {
        Self { per_minute, first }
    }
    /// The beat at a time of the song, with its part: 3.5 is between two.
    pub fn at(self, seconds: f64) -> f64 {
        (seconds - self.first) * self.per_minute / 60.
    }
    pub fn seconds(self, beat: f64) -> f64 {
        self.first + beat * 60. / self.per_minute
    }
}

/// The time of the song that is heard now.
///
/// The sound card reports its progress in steps, and a game clock runs away
/// from it over minutes. This goes evenly and stays with the sound.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SongClock {
    now: f64,
    /// Seconds between mixing and hearing. Let the player set it.
    pub delay: f64,
}
impl SongClock {
    pub fn new(delay: f64) -> Self {
        Self { now: 0., delay }
    }
    /// Once per picture or tick, with the seconds of the song that were mixed.
    pub fn step(&mut self, mixed: f64, dt: f64) -> f64 {
        self.now += dt;
        let off = mixed - self.now;
        // A seek or a pause is followed at once.
        self.now += if off.abs() > 0.15 {
            off
        } else {
            off * (1. - (-dt * 4.).exp())
        };
        self.heard()
    }
    pub fn heard(&self) -> f64 {
        self.now - self.delay
    }
}

/// Notes of one lane, in the order of time.
#[derive(Clone, Debug, PartialEq)]
pub struct Lane {
    notes: Vec<f64>,
    next: usize,
    pub perfect: f64,
    pub good: f64,
}
impl Lane {
    /// Times in seconds of the song.
    pub fn new(mut notes: Vec<f64>) -> Self {
        notes.retain(|note| note.is_finite());
        notes.sort_by(f64::total_cmp);
        Self {
            notes,
            next: 0,
            perfect: 0.045,
            good: 0.11,
        }
    }
    /// A press. None if no note is near, which most games do not punish.
    pub fn press(&mut self, seconds: f64) -> Option<Hit> {
        let off = seconds - self.notes.get(self.next)?;
        if off < -self.good {
            return None;
        }
        self.next += 1;
        Some(if off.abs() <= self.perfect {
            Hit::Perfect(off as f32)
        } else if off <= self.good {
            Hit::Good(off as f32)
        } else {
            Hit::Miss
        })
    }
    /// How many notes went by since the last call without a press.
    pub fn missed(&mut self, seconds: f64) -> usize {
        let old = self.next;
        while self
            .notes
            .get(self.next)
            .is_some_and(|note| seconds - note > self.good)
        {
            self.next += 1;
        }
        self.next - old
    }
    /// Notes to draw until `ahead` seconds from now, as the time that is left.
    pub fn coming(&self, seconds: f64, ahead: f64) -> impl Iterator<Item = f64> + '_ {
        let left = self.notes[self.next..]
            .iter()
            .map(move |note| note - seconds);
        left.take_while(move |left| *left <= ahead)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn presses_are_judged_by_the_time_of_the_song() {
        let beat = Beat::new(120., 1.);
        assert_eq!((beat.at(2.25), beat.seconds(4.)), (2.5, 3.));
        let mut lane = Lane::new((0..5).map(|i| beat.seconds(f64::from(i))).collect());
        assert_eq!(lane.press(0.5), None);
        assert!(matches!(lane.press(1.02), Some(Hit::Perfect(off)) if off > 0.));
        assert!(matches!(lane.press(1.42), Some(Hit::Good(off)) if off < 0.));
        assert_eq!(lane.missed(2.05), 0);
        assert_eq!(lane.missed(2.7), 2);
        assert_eq!(lane.coming(2.7, 1.).count(), 1);
    }
    #[test]
    fn the_clock_goes_evenly_and_stays_with_the_sound() {
        let (mut clock, dt) = (SongClock::new(0.), 1. / 120.);
        let mut last = 0.;
        for i in 1..120 * 200 {
            // A card that is 0.1% fast and reports every 20 ms.
            let real = f64::from(i) * dt * 1.001;
            let now = clock.step((real / 0.02).floor() * 0.02, dt);
            assert!(now > last && now - last < dt * 1.5);
            last = now;
            assert!((now - real).abs() < 0.03, "{} {real}", now);
        }
        assert_eq!(clock.step(10., dt), 10.);
    }
}

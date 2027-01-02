use std::collections::VecDeque;

/// A value that arrives now and then, shown without jumps.
///
/// It is shown a little in the past, so that there is nearly always a next
/// value to move towards. It never guesses beyond the last one.
///
/// ```
/// use rnkit_game::net::Smooth;
/// let mut other = Smooth::new(0.1);
/// other.push(0.0, 10.0_f32);
/// other.push(0.1, 20.0);
/// other.advance(0.05);
/// let shown = other.sample(|a, b, t| a + (b - a) * t).unwrap();
/// assert!((10.0..=20.0).contains(&shown));
/// ```
pub struct Smooth<T> {
    delay: f64,
    values: VecDeque<(f64, T)>,
    /// Our own clock, and how far it is ahead of the times that arrive when a
    /// message takes no longer than it has to.
    now: f64,
    ahead: f64,
    shown: f64,
    heard: f64,
}

impl<T> Smooth<T> {
    const KEPT: usize = 64;
    /// A difference that is better jumped over than walked.
    const JUMP: f64 = 1.;

    /// Seconds in the past. Two or three times the distance between updates
    /// also hides one that is lost: 0.1 for 20 to 30 updates in a second.
    pub fn new(delay: f32) -> Self {
        Self {
            delay: f64::from(delay).max(0.),
            values: VecDeque::new(),
            now: 0.,
            ahead: 0.,
            shown: 0.,
            heard: 0.,
        }
    }
    /// A value and its time in seconds, on the clock of whoever sent it. The
    /// clock may start anywhere. With numbered steps, divide by their rate.
    /// Returns false for a value that is older than the last one.
    pub fn push(&mut self, time: f64, value: T) -> bool {
        if !time.is_finite() || self.values.back().is_some_and(|(last, _)| time <= *last) {
            return false;
        }
        let ahead = self.now - time;
        let gap = self
            .values
            .back()
            .is_some_and(|(last, _)| time - last > Self::JUMP);
        if self.values.is_empty() || gap {
            // Do not draw a way through a time of which nothing is known.
            self.values.clear();
            self.ahead = ahead;
            self.shown = time - self.delay;
        } else if ahead < self.ahead {
            self.ahead = ahead;
        } else {
            // The way became longer, or the clocks run a little differently.
            self.ahead += (ahead - self.ahead) * 0.02;
        }
        if self.values.len() == Self::KEPT {
            self.values.pop_front();
        }
        self.values.push_back((time, value));
        self.heard = self.now;
        true
    }
    /// Let time pass, once for each step or picture.
    pub fn advance(&mut self, seconds: f32) {
        let step = f64::from(seconds).max(0.);
        self.now += step;
        let Some((last, _)) = self.values.back() else {
            return;
        };
        let wanted = self.now - self.ahead - self.delay;
        let behind = wanted - self.shown;
        self.shown = if behind.abs() > Self::JUMP {
            wanted
        } else {
            // Catch up or wait without anybody noticing, and never go back.
            self.shown + step * (1. + (behind - step) * 2.).clamp(0.5, 1.5)
        }
        .min(*last);
        while self
            .values
            .get(1)
            .is_some_and(|(time, _)| *time <= self.shown)
        {
            self.values.pop_front();
        }
    }
    /// Mix the values before and after the moment that is shown. The number
    /// goes from 0 to 1. None before the first value.
    pub fn sample<R>(&self, mix: impl FnOnce(&T, &T, f32) -> R) -> Option<R> {
        let (from, a) = self.values.front()?;
        let Some((to, b)) = self.values.get(1) else {
            return Some(mix(a, a, 0.));
        };
        let part = ((self.shown - from) / (to - from)).clamp(0., 1.);
        Some(mix(a, b, part as f32))
    }
    /// The newest value, which is not shown yet.
    pub fn latest(&self) -> Option<&T> {
        self.values.back().map(|(_, value)| value)
    }
    /// Seconds since something arrived.
    pub fn silent(&self) -> f32 {
        (self.now - self.heard) as f32
    }
    /// Forget everything. The next value is shown at once, as after a teleport.
    pub fn clear(&mut self) {
        self.values.clear();
        self.heard = self.now;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Somebody walks one unit in a second. Play 20 seconds at 60 Hz.
    fn watch(rate: f64, trip: impl Fn(u64) -> Option<f64>) -> (Vec<f64>, Vec<f64>) {
        let mut other = Smooth::new(0.1);
        let mut way: Vec<(f64, f64)> = (0..(20. * rate) as u64)
            .filter_map(|i| {
                let sent = i as f64 / rate;
                Some((sent + trip(i)?, sent))
            })
            .collect();
        way.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut way = way.into_iter().peekable();
        let (mut steps, mut late) = (Vec::new(), Vec::new());
        let mut last = None;
        for tick in 0..1200 {
            let now = f64::from(tick) / 60.;
            while let Some((_, sent)) = way.next_if(|(at, _)| *at <= now) {
                // Their clock started long before ours.
                other.push(5000. + sent, sent);
            }
            other.advance(1. / 60.);
            if let Some(place) = other.sample(|a, b, t| a + (b - a) * f64::from(t)) {
                if tick > 120 {
                    steps.push(place - last.unwrap_or(place));
                    late.push(now - place);
                }
                last = Some(place);
            }
        }
        (steps, late)
    }
    #[test]
    fn a_steady_connection_looks_like_the_real_thing() {
        let (steps, late) = watch(20., |_| Some(0.05));
        for step in &steps[1..] {
            assert!((step - 1. / 60.).abs() < 0.002, "{step}");
        }
        assert!(late.iter().all(|late| (0.12..0.19).contains(late)));
    }
    #[test]
    fn lost_late_and_swapped_messages_never_pull_anybody_back() {
        let trip = |i: u64| {
            let noise = (i * 7919 % 97) as f64 / 97.;
            (!i.is_multiple_of(11)).then_some(0.04 + noise * 0.05)
        };
        let (steps, late) = watch(30., trip);
        for step in &steps[1..] {
            assert!((0. ..0.03).contains(step), "{step}");
        }
        let still = steps[1..].iter().filter(|step| **step < 0.004).count();
        assert!(still < steps.len() / 50, "{still} of {}", steps.len());
        assert!(late.iter().all(|late| *late < 0.3));
    }
    #[test]
    fn a_long_silence_ends_with_a_jump_and_old_values_are_refused() {
        let mut other = Smooth::new(0.1);
        assert!(other.sample(|a: &f32, _, _| *a).is_none());
        assert!(other.push(1., 1_f32) && !other.push(1., 2.) && !other.push(f64::NAN, 3.));
        for _ in 0..180 {
            other.advance(1. / 60.);
        }
        assert!((other.silent() - 3.).abs() < 0.01);
        assert_eq!(other.sample(|a, b, t| a + (b - a) * t), Some(1.));
        assert!(other.push(4., 9.));
        assert_eq!(other.sample(|a, b, t| a + (b - a) * t), Some(9.));
        assert_eq!((other.silent(), other.latest()), (0., Some(&9.)));
        other.clear();
        assert!(other.push(0., 4.), "another clock after a new start");
    }
}

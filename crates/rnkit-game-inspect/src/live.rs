//! Bounded collection and named values for a running game. No renderer,
//! timeline UI or second simulation clock is required.
use crate::{Frame, Profile, Trace};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, VecDeque};

/// Most recent named project values at the time a snapshot was requested.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Counters(BTreeMap<String, u64>);
impl Counters {
    pub const LIMIT: usize = 32;
    fn valid_name(name: &str) -> bool {
        !name.trim().is_empty() && name.len() <= 64 && !name.chars().any(char::is_control)
    }
    pub(crate) fn valid(&self) -> bool {
        self.0.len() <= Self::LIMIT && self.0.keys().all(|k| Self::valid_name(k))
    }
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
    /// Update in place. Invalid names and new names beyond Self::LIMIT return false.
    pub fn set(&mut self, name: &str, value: u64) -> bool {
        if let Some(old) = self.0.get_mut(name) {
            *old = value;
        } else if Self::valid_name(name) && self.0.len() < Self::LIMIT {
            self.0.insert(name.into(), value);
        } else {
            return false;
        }
        true
    }
    pub fn get(&self, name: &str) -> Option<u64> {
        self.0.get(name).copied()
    }
    pub fn iter(&self) -> impl ExactSizeIterator<Item = (&str, u64)> {
        self.0.iter().map(|(k, v)| (k.as_str(), *v))
    }
}

/// Sliding frame history. Storage is reserved once and never grows in record.
/// Snapshot creation is explicit. Use at UI cadence or after a pause.
pub struct FrameWindow {
    frames: VecDeque<Frame>,
    limit: usize,
    next: u64,
    discontinuity: bool,
}
impl Default for FrameWindow {
    fn default() -> Self {
        Self::new(240)
    }
}
impl FrameWindow {
    pub const MAX: usize = 4096;
    pub fn new(capacity: usize) -> Self {
        let limit = capacity.clamp(1, Self::MAX);
        Self {
            frames: VecDeque::with_capacity(limit),
            limit,
            next: 0,
            discontinuity: true,
        }
    }
    pub fn capacity(&self) -> usize {
        self.limit
    }
    pub fn len(&self) -> usize {
        self.frames.len()
    }
    pub fn is_empty(&self) -> bool {
        self.frames.is_empty()
    }
    pub fn latest(&self) -> Option<Frame> {
        self.frames.back().copied()
    }

    /// Mark the interval across a pause or detached surface as unobserved.
    /// Genuine long frames remain in the distribution.
    pub fn interrupt(&mut self) {
        self.discontinuity = true;
    }
    pub fn clear(&mut self) {
        self.frames.clear();
        self.interrupt();
    }
    pub fn record(&mut self, mut frame: Frame) {
        if self.frames.len() == self.limit {
            self.frames.pop_front();
        }
        frame.number = self.next;
        self.next = self.next.saturating_add(1);
        if self.discontinuity {
            frame.interval = 0;
            frame.input_to_tick = None;
            self.discontinuity = false;
        }
        self.frames.push_back(frame);
    }
    pub fn snapshot(&self, mut profile: Profile) -> Trace {
        // Warmup belongs to the start of the run, not each sliding window.
        let removed = self.next.saturating_sub(self.frames.len() as u64);
        profile.warmup = profile
            .warmup
            .saturating_sub(usize::try_from(removed).unwrap_or(usize::MAX));
        let mut trace = Trace::new(profile, self.frames.len());
        trace.frames.extend(self.frames.iter().copied());
        trace
    }
}

impl Trace {
    /// Oldest to newest. Keep short spikes visible when compressing a long
    /// capture to a small graph, and right-align a partially filled graph.
    pub fn interval_peaks<const N: usize>(&self) -> [u64; N] {
        let mut peaks = [0; N];
        let frames = &self.frames[self.profile.warmup.min(self.frames.len())..];
        if N == 0 || frames.is_empty() {
            return peaks;
        }
        for (i, frame) in frames.iter().enumerate() {
            let col = if frames.len() <= N {
                N - frames.len() + i
            } else {
                i * N / frames.len()
            };
            peaks[col] = peaks[col].max(frame.interval);
        }
        peaks
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn profile() -> Profile {
        Profile {
            target_hz: 60,
            ..Default::default()
        }
    }
    #[test]
    fn wrap_pause_and_clear_do_not_bias_cadence_or_replay_warmup() {
        let mut frames = FrameWindow::new(4);
        for tick in 1..=6 {
            frames.record(Frame {
                tick,
                interval: 10_000,
                steps: 1,
                ..Default::default()
            });
        }
        frames.interrupt();
        frames.record(Frame {
            tick: 7,
            interval: 5_000_000,
            input_to_tick: Some(4_000_000),
            steps: 1,
            ..Default::default()
        });
        frames.record(Frame {
            tick: 8,
            interval: 60_000,
            steps: 2,
            dropped: 1_000,
            ..Default::default()
        });
        let snap = frames.snapshot(Profile {
            warmup: 3,
            ..profile()
        });
        assert_eq!(snap.profile.warmup, 0);
        assert_eq!(
            snap.frames.iter().map(|f| f.number).collect::<Vec<_>>(),
            [4, 5, 6, 7]
        );
        let s = snap.summary();
        assert_eq!(
            (
                s.interval.samples,
                s.interval.max,
                s.stalls,
                s.late,
                s.dropped_us
            ),
            (3, 60_000, 1, 1, 1_000)
        );
        assert_eq!((s.input_to_tick.samples, s.hz, s.tick_hz), (0, 37.5, 50.));
        assert_eq!(snap.interval_peaks::<2>(), [10_000, 60_000]);
        assert_eq!(snap.interval_peaks::<5>(), [0, 10_000, 10_000, 0, 60_000]);
        assert!(snap.interval_peaks::<0>().is_empty());
        frames.clear();
        assert_eq!(frames.capacity(), 4);
        frames.record(Frame {
            interval: 7_000_000,
            ..Default::default()
        });
        assert_eq!(frames.latest().unwrap().interval, 0);
        assert_eq!(snap.frames.len(), 4);
    }
    #[test]
    fn counters_are_bounded_and_old_traces_stay_readable() {
        let mut t = Trace::new(profile(), 20);
        let old = serde_json::to_value(&t).unwrap();
        assert!(old.get("counters").is_none());
        assert!(
            serde_json::from_value::<Trace>(old)
                .unwrap()
                .counters
                .is_empty()
        );
        assert!(!t.counters.set(" ", 1));
        assert!(!t.counters.set("a\nb", 1));
        for i in 0..Counters::LIMIT {
            assert!(t.counters.set(&i.to_string(), i as u64));
        }
        assert!(!t.counters.set("extra", 0));
        assert!(t.counters.set("1", 77));
        assert_eq!(t.summary().counters.get("1"), Some(77));
        assert_eq!(FrameWindow::new(usize::MAX).capacity(), FrameWindow::MAX);
    }
}

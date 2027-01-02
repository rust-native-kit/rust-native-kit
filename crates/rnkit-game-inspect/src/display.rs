//! OS-reported onscreen presentation, indexed by the originating main update.
//! Durations in a summary use microseconds like the rest of the profiler.
use super::Stats;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PresentationSource {
    MetalDrawable,
    VulkanGoogle,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DisplayFrame {
    /// The frame had no observable surface texture.
    Unavailable,
    /// The renderer registered for timing, but had not called it when we saved.
    Pending,
    /// The OS explicitly reported that this drawable was not shown.
    Skipped,
    /// Nanoseconds since the earliest observed presentation in this capture.
    Presented(u64),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DisplayTrace {
    pub source: PresentationSource,
    pub frames: Vec<DisplayFrame>,
}

/// Long visible gaps relative to a chosen budget. A stall also counts as late.
/// Comparisons use the OS nanoseconds before rounding durations for reporting.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct DisplayCadence {
    pub target_hz: u32,
    pub late: usize,
    pub stalls: usize,
    pub longest_late_run: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct DisplayStats {
    pub source: PresentationSource,
    pub presented: usize,
    pub skipped: usize,
    pub pending: usize,
    pub unavailable: usize,
    /// A non-increasing timestamp makes the aggregate unusable.
    pub invalid: usize,
    /// How many of the final submitted frames still lack an observation.
    pub unresolved_tail: usize,
    /// A run of skipped images before the first or after the last shown one
    /// has no enclosing pair of timestamps and cannot be charged to a gap.
    pub skipped_boundary: bool,
    /// Main update numbers for the two images bounding the longest gap.
    pub longest_gap: Option<[usize; 2]>,
    /// No counts when the trace lacks a target or has incomplete observations.
    pub cadence: Option<DisplayCadence>,
    /// Time between successive displayed images, including skipped updates.
    pub interval: Stats,
    pub hz: Option<f64>,
}
impl DisplayStats {
    /// Budget checks must never substitute main-update frequency. A few
    /// outstanding images at the very end of a pipelined capture are normal.
    pub fn verified_hz(&self) -> Option<f64> {
        let lost = self.pending + self.unavailable;
        if self.invalid != 0 || self.skipped_boundary || lost > self.unresolved_tail || lost > 4 {
            return None;
        }
        self.hz
    }
}
impl DisplayTrace {
    pub fn summary(&self, warmup: usize) -> DisplayStats {
        self.summary_with_target(warmup, 0)
    }
    pub fn summary_with_target(&self, warmup: usize, target_hz: u32) -> DisplayStats {
        let mut cadence = DisplayCadence {
            target_hz,
            late: 0,
            stalls: 0,
            longest_late_run: 0,
        };
        let mut run = 0usize;
        let frames = &self.frames[warmup.min(self.frames.len())..];
        let mut previous_index = None;
        let mut longest_gap = None;
        let mut longest_ns = 0;
        let mut first = None;
        let mut last = None;
        let mut intervals = Vec::with_capacity(frames.len().saturating_sub(1));
        let (
            mut presented,
            mut skipped,
            mut pending,
            mut unavailable,
            mut invalid,
            mut unresolved_tail,
        ) = (0, 0, 0, 0, 0, 0);
        for (offset, &frame) in frames.iter().enumerate() {
            match frame {
                DisplayFrame::Unavailable => {
                    unavailable += 1;
                    unresolved_tail += 1;
                }
                DisplayFrame::Pending => {
                    pending += 1;
                    unresolved_tail += 1;
                }
                DisplayFrame::Skipped => {
                    skipped += 1;
                    unresolved_tail = 0;
                }
                DisplayFrame::Presented(time) => {
                    presented += 1;
                    unresolved_tail = 0;
                    first.get_or_insert(time);
                    if let Some(before) = last {
                        if time <= before {
                            invalid += 1;
                        } else {
                            let ns = time - before;
                            let scaled = u128::from(ns) * u128::from(target_hz);
                            if scaled > 1_500_000_000 {
                                cadence.late += 1;
                                cadence.stalls += usize::from(scaled > 2_000_000_000);
                                run += 1;
                                cadence.longest_late_run = cadence.longest_late_run.max(run);
                            } else {
                                run = 0;
                            }
                            if ns > longest_ns {
                                longest_ns = ns;
                                longest_gap = previous_index.map(|index| [index, warmup + offset]);
                            }
                            intervals.push(ns.saturating_add(500) / 1000);
                        }
                    }
                    previous_index = Some(warmup + offset);
                    last = Some(time);
                }
            }
        }
        let hz = match (first, last) {
            (Some(a), Some(b)) if invalid == 0 && b > a => {
                Some((presented - 1) as f64 * 1e9 / (b - a) as f64)
            }
            _ => None,
        };
        let mut stats = DisplayStats {
            cadence: None,
            skipped_boundary: matches!(frames.first(), Some(DisplayFrame::Skipped))
                || matches!(
                    frames[..frames.len() - unresolved_tail].last(),
                    Some(DisplayFrame::Skipped)
                ),
            longest_gap: if invalid == 0 { longest_gap } else { None },
            source: self.source,
            presented,
            skipped,
            pending,
            unavailable,
            invalid,
            unresolved_tail,
            interval: if invalid == 0 {
                Stats::new(intervals)
            } else {
                Stats::default()
            },
            hz,
        };
        if target_hz > 0 && stats.verified_hz().is_some() {
            stats.cadence = Some(cadence);
        }
        stats
    }
}

#[cfg(test)]
mod tests {
    use super::{DisplayFrame::*, *};
    fn trace(v: Vec<DisplayFrame>) -> DisplayTrace {
        DisplayTrace {
            source: PresentationSource::MetalDrawable,
            frames: v,
        }
    }
    #[test]
    fn independently_counts_only_presented_drawables_after_warmup() {
        let data = trace(vec![
            Presented(0),
            Presented(2_000_000_000),
            Skipped,
            Presented(2_016_666_667),
            Presented(2_025_000_000),
            Pending,
            Unavailable,
        ]);
        let stats = data.summary(1);
        assert_eq!(stats.verified_hz(), Some(80.));
        assert_eq!(stats.interval.samples, 2);
        assert_eq!(stats.longest_gap, Some([1, 3]));
        assert_eq!((stats.interval.p50, stats.interval.p95), (8_333, 16_667));
        assert_eq!(
            (
                stats.presented,
                stats.skipped,
                stats.pending,
                stats.unavailable
            ),
            (3, 1, 1, 1)
        );
        assert!(data.summary(99).hz.is_none());
    }
    #[test]
    fn compare_actual_gaps_in_nanoseconds_and_count_skipped_images_once() {
        let data = trace(vec![
            Presented(0),
            Presented(99_000_000),
            Presented(114_000_000),
            Skipped,
            Presented(129_000_001),
            Presented(149_000_001),
            Presented(159_000_001),
            Presented(179_000_002),
        ]);
        let stats = data.summary_with_target(1, 100);
        assert_eq!(
            stats.cadence,
            Some(DisplayCadence {
                target_hz: 100,
                late: 3,
                stalls: 1,
                longest_late_run: 2,
            })
        );
        assert_eq!(stats.longest_gap, Some([6, 7]));
        assert!(data.summary(1).cadence.is_none());
        assert_eq!(data.summary_with_target(1, 60).cadence.unwrap().late, 0);
    }

    #[test]
    fn invalid_clocks_and_incomplete_observations_cannot_pass_a_budget() {
        for f in [
            vec![Unavailable, Pending, Skipped],
            vec![Skipped, Presented(0), Presented(10_000_000)],
            vec![Presented(0), Presented(10_000_000), Skipped, Pending],
            vec![Presented(0), Presented(0)],
            vec![Presented(20), Presented(10), Presented(30)],
            vec![Presented(0), Pending, Presented(10_000_000)],
            vec![
                Presented(0),
                Presented(10_000_000),
                Pending,
                Pending,
                Pending,
                Pending,
                Pending,
            ],
        ] {
            let stats = trace(f).summary_with_target(0, 120);
            assert!(stats.verified_hz().is_none());
            assert!(stats.cadence.is_none());
        }
    }
}

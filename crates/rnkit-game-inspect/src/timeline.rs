//! Processor, graphics processor and display on one clock. Only recorded when
//! the platform reports real times for all of them. Nothing is estimated.
use crate::Stats;
use serde::{Deserialize, Serialize};

/// Microseconds since the first frame of the recording began.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TimelineFrame {
    /// Rules and drawing commands on the main thread.
    pub main: [u64; 2],
    /// From the start of the render schedule until everything was handed to
    /// the graphics processor.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub render: Option<[u64; 2]>,
    /// First start and last end of the work of this frame. It can hold pauses.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gpu: Option<[u64; 2]>,
    /// When the picture appeared.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shown: Option<u64>,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize)]
pub struct TimelineStats {
    /// Frames with all four parts.
    pub complete: usize,
    /// Time from the start to the end of a frame's graphics work.
    pub gpu: Stats,
    /// The work waited this long after it was handed over.
    pub gpu_wait: Stats,
    /// From reading the input until it was visible.
    pub latency: Stats,
    /// Which part took longest, in frames.
    pub longest_main: usize,
    pub longest_render: usize,
    pub longest_gpu: usize,
}
impl TimelineStats {
    pub fn new(frames: &[TimelineFrame]) -> Self {
        let length = |span: [u64; 2]| span[1].saturating_sub(span[0]);
        let gpu = frames.iter().filter_map(|f| f.gpu);
        let wait = frames
            .iter()
            .filter_map(|f| Some(f.gpu?[0].saturating_sub(f.render?[1])));
        let latency = frames
            .iter()
            .filter_map(|f| Some(f.shown?.saturating_sub(f.main[0])));
        let mut out = Self {
            gpu: Stats::new(gpu.map(length)),
            gpu_wait: Stats::new(wait),
            latency: Stats::new(latency),
            ..Self::default()
        };
        for f in frames {
            let (Some(render), Some(gpu)) = (f.render, f.gpu) else {
                continue;
            };
            out.complete += usize::from(f.shown.is_some());
            let (main, render, gpu) = (length(f.main), length(render), length(gpu));
            if gpu >= main && gpu >= render {
                out.longest_gpu += 1;
            } else if render >= main {
                out.longest_render += 1;
            } else {
                out.longest_main += 1;
            }
        }
        out
    }
}
/// Times that cannot be true mean a broken file.
pub(crate) fn valid(frames: &[TimelineFrame]) -> bool {
    let ordered = |s: [u64; 2]| s[0] <= s[1];
    frames
        .iter()
        .all(|f| ordered(f.main) && f.render.is_none_or(ordered) && f.gpu.is_none_or(ordered))
        && frames.windows(2).all(|w| w[0].main[0] <= w[1].main[0])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_longest_part_and_the_latency_come_from_the_same_frame() {
        let frame = |at: u64, main: u64, render: u64, gpu: u64| TimelineFrame {
            main: [at, at + main],
            render: Some([at + main, at + main + render]),
            gpu: Some([at + main + render + 50, at + main + render + 50 + gpu]),
            shown: Some(at + 20_000),
        };
        let mut frames = vec![
            frame(0, 900, 500, 8_000),
            frame(16_000, 9_000, 500, 300),
            frame(32_000, 100, 700, 300),
        ];
        frames.push(TimelineFrame {
            main: [48_000, 48_100],
            ..Default::default()
        });
        let stats = TimelineStats::new(&frames);
        assert_eq!(
            (stats.longest_gpu, stats.longest_main, stats.longest_render),
            (1, 1, 1)
        );
        assert_eq!((stats.complete, stats.latency.p50), (3, 20_000));
        assert_eq!((stats.gpu_wait.max, stats.gpu.max), (50, 8_000));
        assert!(valid(&frames));
        frames[1].gpu = Some([9, 1]);
        assert!(!valid(&frames));
    }
}

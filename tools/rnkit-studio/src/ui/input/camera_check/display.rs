//! Keep DXGI observations separate from app update and CPU render timing.
//! All samples belong to the probe's temporary WinUI panel.
use super::{micros, summary};
use rnkit_game::windows::PresentationSample;
use std::{collections::BTreeMap, time::Instant};

#[derive(Default)]
pub(super) struct Display {
    last: Option<(u64, u32, u32, Instant)>,
    polls: usize,
    empty: usize,
    repeats: usize,
    segments: usize,
    unobserved: u64,
    errors: BTreeMap<String, usize>,
    pending: Vec<u64>,
    refresh_intervals: Vec<u64>,
    observation_intervals: Vec<u64>,
}

impl Display {
    pub(super) fn observe(&mut self, sample: PresentationSample) {
        self.polls += 1;
        let display = match sample.displayed {
            Ok(frame) if frame.present_count != 0 && frame.present_refresh_count != 0 => frame,
            Ok(_) => {
                self.empty += 1;
                self.last = None;
                return;
            }
            Err(hr) => {
                *self.errors.entry(format!("0x{hr:08x}")).or_default() += 1;
                self.last = None;
                return;
            }
        };
        let id = display.present_count;
        let refresh = display.present_refresh_count;
        if let Ok(submitted) = sample.submitted
            && let Some(count) = submitted.checked_sub(id)
        {
            self.pending.push(count as u64);
        }
        let now = sample.observed_at;
        let next = (sample.generation, id, refresh, now);
        if let Some((epoch, previous, vblank, start)) = self.last
            && sample.generation == epoch
        {
            if id == previous && refresh == vblank {
                self.repeats += 1;
                return;
            }
            if id > previous && refresh > vblank && now > start {
                self.unobserved += (id - previous - 1) as u64;
                self.refresh_intervals.push((refresh - vblank) as u64);
                self.observation_intervals.push(micros(start, now));
                self.last = Some(next);
                return;
            }
        }
        self.segments += 1;
        self.last = Some(next);
    }
    pub(super) fn report(&self) -> serde_json::Value {
        let elapsed = self.observation_intervals.iter().sum::<u64>();
        let changes = self.refresh_intervals.len();
        let observed_hz =
            (elapsed > 0).then(|| (changes as f64 * 100_000_000. / elapsed as f64).round() / 100.);
        serde_json::json!({
            "polls":self.polls,"empty":self.empty,"repeated":self.repeats,"errors":self.errors,
            "segments":self.segments,"distinct":changes+self.segments,"unobserved_ids":self.unobserved,
            "observed_changes_hz":observed_hz,"observation_us":elapsed,
            "refresh_intervals":summary(&self.refresh_intervals),
            "submitted_minus_displayed":summary(&self.pending),
            "one_refresh":self.refresh_intervals.iter().filter(|&&n|n==1).count(),
            "two_refreshes":self.refresh_intervals.iter().filter(|&&n|n==2).count(),
            "longer":self.refresh_intervals.iter().filter(|&&n|n>2).count()
        })
    }
}

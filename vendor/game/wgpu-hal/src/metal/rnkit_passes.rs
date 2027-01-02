//! RNKit: how long the card worked on every pass. Off until someone asks.
use alloc::{string::String, vec::Vec};
use core::sync::atomic::{AtomicBool, Ordering};
use objc2::{rc::Retained, runtime::ProtocolObject};
use objc2_foundation::{ns_string, NSRange};
use objc2_metal::{
    MTLCommandQueue, MTLCounterSampleBuffer, MTLCounterSampleBufferDescriptor, MTLCounterSet,
    MTLDevice, MTLStorageMode,
};
use parking_lot::Mutex;

type Samples = Retained<ProtocolObject<dyn MTLCounterSampleBuffer>>;
/// Metal allows 32 KB in one buffer.
const SAMPLES: usize = 4096;

#[derive(Debug)]
struct Clock {
    samples: Samples,
    /// The name of each pass. It owns two samples.
    passes: Vec<String>,
}
// SAFETY: Metal's sample buffers may be used on any thread. The lock keeps
// reading apart from handing out places.
unsafe impl Send for Clock {}

#[derive(Debug, Default)]
pub(super) struct RnkitPasses {
    on: AtomicBool,
    clock: Mutex<Option<Clock>>,
}
impl RnkitPasses {
    /// The places for the start and the end of a new pass.
    pub(super) fn begin(&self, label: crate::Label) -> Option<(Samples, usize)> {
        if !self.on.load(Ordering::Relaxed) {
            return None;
        }
        let mut clock = self.clock.lock();
        let clock = clock.as_mut()?;
        let first = clock.passes.len() * 2;
        if first + 2 > SAMPLES {
            return None;
        }
        clock.passes.push(label.unwrap_or("").into());
        Some((clock.samples.clone(), first))
    }
    pub(super) fn follow(&self, queue: &ProtocolObject<dyn MTLCommandQueue>, on: bool) -> bool {
        let mut clock = self.clock.lock();
        if on && clock.is_none() {
            let device = queue.device();
            let Some(sets) = device.counterSets() else {
                return false;
            };
            let Some(set) = sets.iter().find(|s| &*s.name() == ns_string!("timestamp")) else {
                return false;
            };
            let descriptor = MTLCounterSampleBufferDescriptor::new();
            descriptor.setStorageMode(MTLStorageMode::Shared);
            // SAFETY: within the 32 KB that Metal allows.
            unsafe { descriptor.setSampleCount(SAMPLES) };
            descriptor.setCounterSet(Some(&set));
            let Ok(samples) = device.newCounterSampleBufferWithDescriptor_error(&descriptor) else {
                return false;
            };
            *clock = Some(Clock {
                samples,
                passes: Vec::new(),
            });
        }
        if !on {
            *clock = None;
        }
        self.on.store(on, Ordering::Relaxed);
        true
    }
    pub(super) fn take(&self) -> Vec<(String, u64, u64)> {
        let mut clock = self.clock.lock();
        let Some(clock) = clock.as_mut() else {
            return Vec::new();
        };
        let count = clock.passes.len() * 2;
        if count == 0 {
            return Vec::new();
        }
        // SAFETY: only places that were handed out.
        let data = unsafe { clock.samples.resolveCounterRange(NSRange::new(0, count)) };
        let bytes = data.map(|d| d.to_vec()).unwrap_or_default();
        let at = |i: usize| {
            let bytes = bytes.get(i * 8..i * 8 + 8)?;
            let time = u64::from_ne_bytes(bytes.try_into().ok()?);
            // Zero and all ones mean that it was never written.
            (time != 0 && time != u64::MAX).then_some(time)
        };
        clock
            .passes
            .drain(..)
            .enumerate()
            .filter_map(|(i, name)| Some((name, at(i * 2)?, at(i * 2 + 1)?)))
            .collect()
    }
}

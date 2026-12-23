//! AVAudioEngine asks for samples on a thread of its own.
use super::Fill;
use crate::AvError;
use block2::RcBlock;
use objc2::{
    AnyThread,
    rc::{Retained, autoreleasepool},
    runtime::{Bool, NSObjectProtocol, ProtocolObject},
};
use objc2_avf_audio::*;
use objc2_core_audio_types::{AudioBufferList, AudioTimeStamp, AudioTimeStampFlags};
use objc2_foundation::{NSNotification, NSNotificationCenter, NSOperationQueue};
use std::{
    ptr::NonNull,
    slice,
    sync::{
        Arc, Mutex, OnceLock,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
    time::Duration,
};

#[repr(C)]
struct Timebase {
    numer: u32,
    denom: u32,
}
unsafe extern "C" {
    fn mach_absolute_time() -> u64;
    fn mach_timebase_info(out: *mut Timebase) -> i32;
}
/// How long until this time of the device.
fn until(host: u64) -> Duration {
    static BASE: OnceLock<Timebase> = OnceLock::new();
    let base = BASE.get_or_init(|| {
        let mut base = Timebase { numer: 1, denom: 1 };
        // SAFETY: It only writes the two numbers.
        unsafe { mach_timebase_info(&mut base) };
        base
    });
    // SAFETY: It only asks.
    let ticks = host.saturating_sub(unsafe { mach_absolute_time() });
    let nanos = u128::from(ticks) * u128::from(base.numer) / u128::from(base.denom.max(1));
    Duration::from_nanos(u64::try_from(nanos).unwrap_or(0))
}

#[derive(Default)]
struct Shared {
    plays: AtomicBool,
    /// Nanoseconds from the engine to the ear.
    way: AtomicU64,
}
pub(super) struct Speaker {
    engine: Retained<AVAudioEngine>,
    shared: Arc<Shared>,
    observer: Retained<ProtocolObject<dyn NSObjectProtocol>>,
}
// SAFETY: AVAudioEngine takes these calls from any thread, and the center does
// so too. Nothing else is done with the objects.
unsafe impl Send for Speaker {}
// SAFETY: As above.
unsafe impl Sync for Speaker {}

fn start(engine: &AVAudioEngine, shared: &Shared) -> Result<(), AvError> {
    // SAFETY: The engine is complete.
    unsafe {
        engine.startAndReturnError().map_err(crate::target::told)?;
        #[allow(unused_mut)]
        let mut way = engine.outputNode().presentationLatency();
        #[cfg(target_os = "ios")]
        {
            way += AVAudioSession::sharedInstance().IOBufferDuration();
        }
        let way = Duration::try_from_secs_f64(way).unwrap_or_default();
        shared.way.store(way.as_nanos() as u64, Ordering::Relaxed);
    }
    Ok(())
}
#[cfg(target_os = "ios")]
fn claim() {
    // SAFETY: Every app has this session. These only say what comes.
    unsafe {
        let session = AVAudioSession::sharedInstance();
        let hears = AVAudioSessionCategoryPlayAndRecord.is_some_and(|k| *k == *session.category());
        if let Some(kind) = AVAudioSessionCategoryPlayback.filter(|_| !hears) {
            let _ = session.setCategory_error(kind);
            let _ = session.setActive_error(true);
        }
    }
}

impl Speaker {
    pub fn open(rate: u32, channels: u16, fill: Fill) -> Result<Self, AvError> {
        let shared = Arc::new(Shared::default());
        let width = usize::from(channels);
        // Only the thread of the engine ever takes it.
        let (fill, way) = (Mutex::new(fill), shared.clone());
        let render = move |_: NonNull<Bool>,
                           time: NonNull<AudioTimeStamp>,
                           frames: u32,
                           into: NonNull<AudioBufferList>| {
            // SAFETY: Both live until this returns. The format says that there
            // is one buffer with room for all channels of these frames.
            let (time, samples) = unsafe {
                let buffer = &(*into.as_ptr()).mBuffers[0];
                let room = buffer.mDataByteSize as usize / size_of::<f32>();
                let count = room.min(frames as usize * width);
                let samples = match NonNull::new(buffer.mData.cast::<f32>()) {
                    Some(data) => slice::from_raw_parts_mut(data.as_ptr(), count),
                    None => &mut [],
                };
                (time.as_ref(), samples)
            };
            let known = time.mFlags.contains(AudioTimeStampFlags::HostTimeValid);
            let first = if known {
                until(time.mHostTime)
            } else {
                Duration::ZERO
            };
            let delay = first + Duration::from_nanos(way.way.load(Ordering::Relaxed));
            match fill.try_lock() {
                Ok(mut fill) => fill(samples, delay),
                Err(_) => samples.fill(0.),
            }
            0
        };
        autoreleasepool(|_| {
            // SAFETY: The block fits the format it is given with, and the nodes
            // belong to this engine before they are connected.
            unsafe {
                let engine = AVAudioEngine::new();
                // Without a device to play on, a connection would end the app.
                if engine.outputNode().outputFormatForBus(0).sampleRate() <= 0. {
                    return Err(AvError::Unsupported);
                }
                let (rate, count) = (f64::from(rate), u32::from(channels));
                let given = AVAudioFormat::initWithCommonFormat_sampleRate_channels_interleaved(
                    AVAudioFormat::alloc(),
                    AVAudioCommonFormat::PCMFormatFloat32,
                    rate,
                    count,
                    true,
                )
                .ok_or(AvError::Unsupported)?;
                let own = AVAudioFormat::initStandardFormatWithSampleRate_channels(
                    AVAudioFormat::alloc(),
                    rate,
                    count,
                )
                .ok_or(AvError::Unsupported)?;
                let block = RcBlock::new(render);
                let node = AVAudioSourceNode::initWithFormat_renderBlock(
                    AVAudioSourceNode::alloc(),
                    &given,
                    RcBlock::as_ptr(&block),
                );
                engine.attachNode(&node);
                engine.connect_to_format(&node, &engine.mainMixerNode(), Some(&own));
                engine.prepare();
                // Headphones came or went, which stops the engine.
                let (again, state) = (engine.clone(), shared.clone());
                let changed = RcBlock::new(move |_: NonNull<NSNotification>| {
                    if state.plays.load(Ordering::Relaxed) {
                        let _ = start(&again, &state);
                    }
                });
                let observer = NSNotificationCenter::defaultCenter()
                    .addObserverForName_object_queue_usingBlock(
                        Some(AVAudioEngineConfigurationChangeNotification),
                        Some(&engine),
                        Some(&NSOperationQueue::mainQueue()),
                        &changed,
                    );
                Ok(Self {
                    engine,
                    shared,
                    observer,
                })
            }
        })
    }
    pub fn play(&self) -> Result<(), AvError> {
        #[cfg(target_os = "ios")]
        claim();
        self.shared.plays.store(true, Ordering::Relaxed);
        start(&self.engine, &self.shared)
    }
    pub fn pause(&self) {
        self.shared.plays.store(false, Ordering::Relaxed);
        // SAFETY: The engine is complete.
        unsafe { self.engine.pause() }
    }
}
impl Drop for Speaker {
    fn drop(&mut self) {
        self.shared.plays.store(false, Ordering::Relaxed);
        // SAFETY: The center gave this observer, and the engine is complete.
        unsafe {
            NSNotificationCenter::defaultCenter().removeObserver(self.observer.as_ref());
            self.engine.stop();
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::{AvError, Speaker};
    use std::{sync::mpsc, time::Duration};

    #[test]
    fn it_asks_for_samples_while_it_plays() {
        let (tell, heard) = mpsc::channel();
        let speaker = Speaker::open(44_100, 2, move |samples, delay| {
            samples.fill(0.);
            let _ = tell.send((samples.len(), delay));
        });
        // A machine without a speaker says so.
        let speaker = match speaker {
            Err(AvError::Unsupported) => return,
            other => other.unwrap(),
        };
        assert!(heard.recv_timeout(Duration::from_millis(100)).is_err());
        speaker.play().unwrap();
        let (count, delay) = heard.recv_timeout(Duration::from_secs(5)).unwrap();
        assert!(count > 0 && count % 2 == 0, "{count}");
        assert!(delay < Duration::from_secs(2), "{delay:?}");
        drop(speaker);
        while heard.try_recv().is_ok() {}
        assert!(heard.recv_timeout(Duration::from_millis(100)).is_err());
    }
}

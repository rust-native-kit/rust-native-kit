//! RNKit: when the graphics processor worked, on the clock of the processor.
//! See vendor/game/README.md.
use alloc::{collections::VecDeque, sync::Arc, vec::Vec};
use core::sync::atomic::{AtomicBool, Ordering};

use ash::{ext, khr, prelude::VkResult, vk};
use parking_lot::{Mutex, MutexGuard};

use super::DeviceShared;

/// The number of the work that is submitted right now.
type Number = Arc<dyn Fn() -> u64 + Send + Sync>;
/// That number with the start and end in nanoseconds of the host clock.
type Completed = Arc<dyn Fn(u64, u64, u64) + Send + Sync>;

/// Submits that can wait for the graphics processor at the same time.
const SLOTS: usize = 64;
/// The clock of `Instant` in the standard library.
const HOST: vk::TimeDomainKHR = if cfg!(windows) {
    vk::TimeDomainKHR::QUERY_PERFORMANCE_COUNTER
} else {
    vk::TimeDomainKHR::CLOCK_MONOTONIC
};

static OBSERVED: AtomicBool = AtomicBool::new(false);
static WATCH: Mutex<Option<Watch>> = Mutex::new(None);

struct Watch {
    queue: vk::Queue,
    number: Number,
    completed: Completed,
    /// Made at the first submit. None inside if the device cannot do it.
    recorder: Option<Option<Recorder>>,
}
struct Slot {
    lists: [vk::CommandBuffer; 2],
    done: vk::Fence,
}
enum Clocks {
    Khr(khr::calibrated_timestamps::Device),
    Ext(ext::calibrated_timestamps::Device),
}
struct Recorder {
    device: Arc<DeviceShared>,
    queue: vk::Queue,
    clocks: Clocks,
    /// The bits of a graphics time that count.
    mask: u64,
    /// Ticks of the host clock in a second.
    speed: u64,
    memory: vk::CommandPool,
    queries: vk::QueryPool,
    slots: Vec<Slot>,
    free: Vec<usize>,
    waiting: VecDeque<(usize, u64)>,
}

/// One submit that is being recorded. It holds the lock, so a stop on another
/// thread comes before the submit or sees it as waiting.
pub(super) struct Pair {
    watch: MutexGuard<'static, Option<Watch>>,
    slot: usize,
    number: u64,
}
impl Pair {
    fn recorder(&mut self) -> Option<&mut Recorder> {
        self.watch.as_mut()?.recorder.as_mut()?.as_mut()
    }
    /// The lists to run before and after the work.
    pub(super) fn lists(&mut self) -> Option<[vk::CommandBuffer; 2]> {
        let slot = self.slot;
        Some(self.recorder()?.slots[slot].lists)
    }
    /// Called after the submit that ran the lists.
    pub(super) fn submitted(mut self) {
        let (slot, number) = (self.slot, self.number);
        let Some(recorder) = self.recorder() else {
            return;
        };
        let (raw, done) = (&recorder.device.raw, recorder.slots[slot].done);
        // SAFETY: the caller owns the queue during its submit. An empty submit
        // signals after all work before it. The fence is not in use.
        if unsafe { raw.queue_submit(recorder.queue, &[], done) }.is_ok() {
            recorder.waiting.push_back((slot, number));
        }
    }
}

/// Follow this queue in place of any other, or stop if it is followed.
pub(super) fn observe(queue: vk::Queue, observer: Option<(Number, Completed)>) {
    let mut watch = WATCH.lock();
    if observer.is_none() && watch.as_ref().is_none_or(|w| w.queue != queue) {
        return;
    }
    OBSERVED.store(observer.is_some(), Ordering::Relaxed);
    if let Some(old) = watch.take() {
        old.stop();
    }
    *watch = observer.map(|(number, completed)| Watch {
        queue,
        number,
        completed,
        recorder: None,
    });
}
/// The queue goes away, and its device after it.
pub(super) fn forget(queue: vk::Queue) {
    if !OBSERVED.load(Ordering::Relaxed) {
        return;
    }
    let mut watch = WATCH.lock();
    if watch.as_ref().is_some_and(|w| w.queue == queue) {
        OBSERVED.store(false, Ordering::Relaxed);
        if let Some(old) = watch.take() {
            old.stop();
        }
    }
}
impl Watch {
    fn stop(self) {
        if let Some(Some(mut recorder)) = self.recorder {
            recorder.collect(&self.completed, true);
        }
    }
}

/// Called before a submit. One relaxed load in a normal frame.
pub(super) fn begin(device: &Arc<DeviceShared>, queue: vk::Queue) -> Option<Pair> {
    if !OBSERVED.load(Ordering::Relaxed) {
        return None;
    }
    let mut guard = WATCH.lock();
    // Other games of this process submit too.
    let watch = guard.as_mut().filter(|w| w.queue == queue)?;
    let recorder = watch
        .recorder
        .get_or_insert_with(|| {
            let recorder = Recorder::new(device, queue);
            if recorder.is_none() {
                log::info!("This Vulkan device reports no graphics times");
            }
            recorder
        })
        .as_mut()?;
    recorder.collect(&watch.completed, false);
    let number = (watch.number)();
    let slot = recorder.free.pop()?;
    Some(Pair {
        watch: guard,
        slot,
        number,
    })
}

fn nanoseconds(ticks: u64, speed: u64) -> u64 {
    (ticks as u128 * 1_000_000_000 / speed.max(1) as u128) as u64
}
#[cfg(windows)]
fn host_speed() -> u64 {
    let mut speed = 0;
    // SAFETY: one plain output. It does not fail on a supported Windows.
    let _ = unsafe { windows::Win32::System::Performance::QueryPerformanceFrequency(&mut speed) };
    speed.max(1) as u64
}
#[cfg(not(windows))]
fn host_speed() -> u64 {
    1_000_000_000
}
/// Nanoseconds of the host clock of the reported times.
#[cfg(unix)]
pub(super) fn host_time() -> u64 {
    let mut time = libc::timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    // SAFETY: one plain output for a clock that always exists.
    unsafe { libc::clock_gettime(libc::CLOCK_MONOTONIC, &mut time) };
    time.tv_sec as u64 * 1_000_000_000 + time.tv_nsec as u64
}

impl Recorder {
    fn new(device: &Arc<DeviceShared>, queue: vk::Queue) -> Option<Self> {
        let (raw, instance) = (&device.raw, &device.instance);
        let has = |name| device.enabled_extensions.contains(&name);
        // SAFETY: the physical device is alive with its device.
        let family = unsafe {
            instance
                .raw
                .get_physical_device_queue_family_properties(device.physical_device)
        };
        let bits = family
            .get(device.family_index as usize)?
            .timestamp_valid_bits;
        if bits == 0 {
            return None;
        }
        // SAFETY: only the functions of an extension that is enabled.
        let (clocks, domains) = unsafe {
            if has(khr::calibrated_timestamps::NAME) {
                use khr::calibrated_timestamps::{Device, Instance};
                let domains = Instance::new(&instance.entry, &instance.raw)
                    .get_physical_device_calibrateable_time_domains(device.physical_device);
                (Clocks::Khr(Device::new(&instance.raw, raw)), domains)
            } else if has(ext::calibrated_timestamps::NAME) {
                use ext::calibrated_timestamps::{Device, Instance};
                let domains = Instance::new(&instance.entry, &instance.raw)
                    .get_physical_device_calibrateable_time_domains(device.physical_device);
                (Clocks::Ext(Device::new(&instance.raw, raw)), domains)
            } else {
                return None;
            }
        };
        let domains = domains.ok()?;
        if ![HOST, vk::TimeDomainKHR::DEVICE]
            .iter()
            .all(|d| domains.contains(d))
        {
            return None;
        }
        // Dropping it frees whatever was made when a later step fails.
        let mut out = Self {
            device: device.clone(),
            queue,
            clocks,
            mask: u64::MAX >> (64 - bits.min(64)),
            speed: host_speed(),
            memory: vk::CommandPool::null(),
            queries: vk::QueryPool::null(),
            slots: Vec::with_capacity(SLOTS),
            free: (0..SLOTS).collect(),
            waiting: VecDeque::with_capacity(SLOTS),
        };
        out.record().ok()?;
        Some(out)
    }
    fn record(&mut self) -> VkResult<()> {
        let raw = &self.device.raw;
        // SAFETY: new objects of this device. The lists are recorded once.
        unsafe {
            let pool = vk::CommandPoolCreateInfo::default()
                .queue_family_index(self.device.family_index);
            self.memory = raw.create_command_pool(&pool, None)?;
            let queries = vk::QueryPoolCreateInfo::default()
                .query_type(vk::QueryType::TIMESTAMP)
                .query_count(SLOTS as u32 * 2);
            self.queries = raw.create_query_pool(&queries, None)?;
            let lists = raw.allocate_command_buffers(
                &vk::CommandBufferAllocateInfo::default()
                    .command_pool(self.memory)
                    .level(vk::CommandBufferLevel::PRIMARY)
                    .command_buffer_count(SLOTS as u32 * 2),
            )?;
            for (i, lists) in lists.chunks_exact(2).enumerate() {
                let first = i as u32 * 2;
                let info = vk::CommandBufferBeginInfo::default();
                raw.begin_command_buffer(lists[0], &info)?;
                raw.cmd_reset_query_pool(lists[0], self.queries, first, 2);
                raw.cmd_write_timestamp(
                    lists[0],
                    vk::PipelineStageFlags::TOP_OF_PIPE,
                    self.queries,
                    first,
                );
                raw.end_command_buffer(lists[0])?;
                raw.begin_command_buffer(lists[1], &info)?;
                raw.cmd_write_timestamp(
                    lists[1],
                    vk::PipelineStageFlags::BOTTOM_OF_PIPE,
                    self.queries,
                    first + 1,
                );
                raw.end_command_buffer(lists[1])?;
                self.slots.push(Slot {
                    lists: [lists[0], lists[1]],
                    done: raw.create_fence(&vk::FenceCreateInfo::default(), None)?,
                });
            }
        }
        Ok(())
    }
    /// Report what the graphics processor has finished. Waits only at a stop.
    fn collect(&mut self, completed: &Completed, wait: bool) {
        let raw = &self.device.raw;
        let mut clocks = None;
        while let Some(&(slot, number)) = self.waiting.front() {
            let done = [self.slots[slot].done];
            // SAFETY: a live fence of this device that was submitted. It is
            // reset after it has passed. The queries are complete by then.
            let times = unsafe {
                if wait && raw.wait_for_fences(&done, true, u64::MAX).is_err() {
                    break;
                }
                if !matches!(raw.get_fence_status(done[0]), Ok(true)) {
                    break;
                }
                self.waiting.pop_front();
                if raw.reset_fences(&done).is_err() {
                    // Never used again.
                    continue;
                }
                let mut times = [0u64; 2];
                raw.get_query_pool_results(
                    self.queries,
                    slot as u32 * 2,
                    &mut times,
                    vk::QueryResultFlags::TYPE_64,
                )
                .map(|()| times)
            };
            self.free.push(slot);
            let clocks = *clocks.get_or_insert_with(|| self.now());
            if let (Some([graphics, host]), Ok(times)) = (clocks, times) {
                let [start, end] = times.map(|time| {
                    // Short counters wrap around.
                    let ago = graphics.wrapping_sub(time) & self.mask;
                    let later = time.wrapping_sub(graphics) & self.mask;
                    let period = self.device.timestamp_period as f64;
                    if ago <= later {
                        host.saturating_sub((ago as f64 * period) as u64)
                    } else {
                        host + (later as f64 * period) as u64
                    }
                });
                completed(number, start, end);
            }
        }
    }
    /// The graphics clock and host nanoseconds at one moment.
    fn now(&self) -> Option<[u64; 2]> {
        let info = [vk::TimeDomainKHR::DEVICE, HOST]
            .map(|d| vk::CalibratedTimestampInfoKHR::default().time_domain(d));
        // SAFETY: both domains are supported by this device.
        let both = unsafe {
            match &self.clocks {
                Clocks::Khr(device) => device.get_calibrated_timestamps(&info),
                Clocks::Ext(device) => device.get_calibrated_timestamps(&info),
            }
        };
        let (times, _) = both.ok()?;
        Some([times[0], nanoseconds(times[1], self.speed)])
    }
}
impl Drop for Recorder {
    fn drop(&mut self) {
        let raw = &self.device.raw;
        // SAFETY: the lists must not run any more. After a lost device the
        // waits return at once. Null handles are ignored.
        unsafe {
            for &(slot, _) in &self.waiting {
                let _ = raw.wait_for_fences(&[self.slots[slot].done], true, u64::MAX);
            }
            for slot in &self.slots {
                raw.destroy_fence(slot.done, None);
            }
            raw.destroy_query_pool(self.queries, None);
            raw.destroy_command_pool(self.memory, None);
        }
    }
}

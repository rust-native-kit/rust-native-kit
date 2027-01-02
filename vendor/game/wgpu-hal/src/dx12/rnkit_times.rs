//! RNKit: when the graphics processor worked, on the clock of the processor.
//! See vendor/game/README.md.
use alloc::{collections::VecDeque, sync::Arc, vec::Vec};
use core::sync::atomic::{AtomicBool, Ordering};

use parking_lot::{Mutex, MutexGuard};
use windows::{
    core::Interface as _,
    Win32::{
        Foundation::HANDLE,
        Graphics::{Direct3D12::*, Dxgi::Common::*},
        System::Performance::{QueryPerformanceCounter, QueryPerformanceFrequency},
    },
};

/// The number of the work that is submitted right now.
type Number = Arc<dyn Fn() -> u64 + Send + Sync>;
/// That number with the start and end in nanoseconds of the host clock.
type Completed = Arc<dyn Fn(u64, u64, u64) + Send + Sync>;

/// Submits that can wait for the graphics processor at the same time.
const SLOTS: usize = 64;

static OBSERVED: AtomicBool = AtomicBool::new(false);
static WATCH: Mutex<Option<Watch>> = Mutex::new(None);

struct Watch {
    queue: ID3D12CommandQueue,
    number: Number,
    completed: Completed,
    /// Made at the first submit. None inside if the device refused.
    recorder: Option<Option<Recorder>>,
}
struct Slot {
    begin: ID3D12CommandList,
    end: ID3D12CommandList,
    // The lists run out of this memory.
    _memory: ID3D12CommandAllocator,
}
struct Waiting {
    slot: usize,
    number: u64,
    fence: ID3D12Fence,
    value: u64,
}
struct Recorder {
    queue: ID3D12CommandQueue,
    slots: Vec<Slot>,
    free: Vec<usize>,
    waiting: VecDeque<Waiting>,
    results: ID3D12Resource,
    _queries: ID3D12QueryHeap,
    /// Ticks per second of the graphics and of the host clock.
    speed: [u64; 2],
}
// SAFETY: D3D12 objects are free threaded. All use is behind WATCH.
unsafe impl Send for Watch {}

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
    pub(super) fn lists(&mut self) -> Option<[ID3D12CommandList; 2]> {
        let slot = self.slot;
        let slot = &self.recorder()?.slots[slot];
        Some([slot.begin.clone(), slot.end.clone()])
    }
    /// Called after the signal of the submit that ran the lists.
    pub(super) fn submitted(mut self, fence: &ID3D12Fence, value: u64) {
        let (slot, number) = (self.slot, self.number);
        if let Some(recorder) = self.recorder() {
            recorder.waiting.push_back(Waiting {
                slot,
                number,
                fence: fence.clone(),
                value,
            });
        }
    }
}

pub(super) fn host_time() -> u64 {
    let (mut ticks, mut speed) = (0, 0);
    // SAFETY: two plain outputs. Neither call fails on a supported Windows.
    unsafe {
        let _ = QueryPerformanceCounter(&mut ticks);
        let _ = QueryPerformanceFrequency(&mut speed);
    }
    nanoseconds(ticks.max(0) as u64, speed.max(1) as u64)
}
fn nanoseconds(ticks: u64, speed: u64) -> u64 {
    (ticks as u128 * 1_000_000_000 / speed.max(1) as u128) as u64
}

/// Follow this queue in place of any other, or stop if it is followed.
pub(super) fn observe(queue: &ID3D12CommandQueue, observer: Option<(Number, Completed)>) {
    let mut watch = WATCH.lock();
    if observer.is_none() && watch.as_ref().is_none_or(|w| w.queue != *queue) {
        return;
    }
    OBSERVED.store(observer.is_some(), Ordering::Relaxed);
    if let Some(Some(recorder)) = watch.take().and_then(|old| {
        let completed = old.completed;
        old.recorder.map(|r| r.map(|r| (r, completed)))
    }) {
        // The lists must outlive their execution.
        let (mut recorder, completed) = recorder;
        if let Some(last) = recorder.waiting.back() {
            // SAFETY: without an event the call returns after the fence. A
            // removed device completes all its fences.
            let _ = unsafe { last.fence.SetEventOnCompletion(last.value, HANDLE::default()) };
        }
        recorder.collect(&completed);
    }
    *watch = observer.map(|(number, completed)| Watch {
        queue: queue.clone(),
        number,
        completed,
        recorder: None,
    });
}

/// Called before a submit. One relaxed load in a normal frame.
pub(super) fn begin(queue: &ID3D12CommandQueue) -> Option<Pair> {
    if !OBSERVED.load(Ordering::Relaxed) {
        return None;
    }
    let mut guard = WATCH.lock();
    // Other games of this process submit too.
    let watch = guard.as_mut().filter(|w| w.queue == *queue)?;
    let recorder = watch
        .recorder
        .get_or_insert_with(|| {
            Recorder::new(queue)
                .inspect_err(|e| log::warn!("No graphics times: {e}"))
                .ok()
        })
        .as_mut()?;
    recorder.collect(&watch.completed);
    let number = (watch.number)();
    let slot = recorder.free.pop()?;
    Some(Pair {
        watch: guard,
        slot,
        number,
    })
}

impl Recorder {
    fn new(queue: &ID3D12CommandQueue) -> windows::core::Result<Self> {
        let count = SLOTS as u32 * 2;
        // SAFETY: every description lives through its call. The lists are
        // closed once and never recorded again.
        unsafe {
            let mut device = None;
            queue.GetDevice::<ID3D12Device>(&mut device)?;
            let device = device.ok_or_else(windows::core::Error::empty)?;
            let mut queries = None;
            device.CreateQueryHeap(
                &D3D12_QUERY_HEAP_DESC {
                    Type: D3D12_QUERY_HEAP_TYPE_TIMESTAMP,
                    Count: count,
                    NodeMask: 0,
                },
                &mut queries,
            )?;
            let queries: ID3D12QueryHeap = queries.ok_or_else(windows::core::Error::empty)?;
            let mut results = None;
            device.CreateCommittedResource(
                &D3D12_HEAP_PROPERTIES {
                    Type: D3D12_HEAP_TYPE_READBACK,
                    ..Default::default()
                },
                D3D12_HEAP_FLAG_NONE,
                &D3D12_RESOURCE_DESC {
                    Dimension: D3D12_RESOURCE_DIMENSION_BUFFER,
                    Width: count as u64 * 8,
                    Height: 1,
                    DepthOrArraySize: 1,
                    MipLevels: 1,
                    SampleDesc: DXGI_SAMPLE_DESC {
                        Count: 1,
                        Quality: 0,
                    },
                    Layout: D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
                    ..Default::default()
                },
                D3D12_RESOURCE_STATE_COPY_DEST,
                None,
                &mut results,
            )?;
            let results: ID3D12Resource = results.ok_or_else(windows::core::Error::empty)?;
            let list = |memory: &ID3D12CommandAllocator| {
                device.CreateCommandList::<_, _, ID3D12GraphicsCommandList>(
                    0,
                    D3D12_COMMAND_LIST_TYPE_DIRECT,
                    memory,
                    None,
                )
            };
            let mut slots = Vec::with_capacity(SLOTS);
            for slot in 0..SLOTS as u32 {
                let memory: ID3D12CommandAllocator =
                    device.CreateCommandAllocator(D3D12_COMMAND_LIST_TYPE_DIRECT)?;
                let begin = list(&memory)?;
                begin.EndQuery(&queries, D3D12_QUERY_TYPE_TIMESTAMP, slot * 2);
                begin.Close()?;
                let end = list(&memory)?;
                end.EndQuery(&queries, D3D12_QUERY_TYPE_TIMESTAMP, slot * 2 + 1);
                end.ResolveQueryData(
                    &queries,
                    D3D12_QUERY_TYPE_TIMESTAMP,
                    slot * 2,
                    2,
                    &results,
                    slot as u64 * 16,
                );
                end.Close()?;
                slots.push(Slot {
                    begin: begin.cast()?,
                    end: end.cast()?,
                    _memory: memory,
                });
            }
            let mut host = 0;
            QueryPerformanceFrequency(&mut host)?;
            Ok(Self {
                speed: [queue.GetTimestampFrequency()?, host.max(1) as u64],
                queue: queue.clone(),
                slots,
                free: (0..SLOTS).collect(),
                waiting: VecDeque::with_capacity(SLOTS),
                results,
                _queries: queries,
            })
        }
    }
    /// Report what the graphics processor has finished. Never waits.
    fn collect(&mut self, completed: &Completed) {
        let mut clocks = None;
        while let Some(first) = self.waiting.front() {
            // SAFETY: reads a counter of a live fence.
            if unsafe { first.fence.GetCompletedValue() } < first.value {
                break;
            }
            let Some(done) = self.waiting.pop_front() else {
                break;
            };
            self.free.push(done.slot);
            let clocks = *clocks.get_or_insert_with(|| {
                let (mut graphics, mut host) = (0, 0);
                // SAFETY: both clocks at one moment, as plain outputs.
                unsafe { self.queue.GetClockCalibration(&mut graphics, &mut host) }
                    .ok()
                    .map(|()| [graphics, host])
            });
            if let (Some(clocks), Some(times)) = (clocks, self.read(done.slot)) {
                let [start, end] = times.map(|t| self.host(t, clocks));
                completed(done.number, start, end);
            }
        }
    }
    fn read(&self, slot: usize) -> Option<[u64; 2]> {
        let range = D3D12_RANGE {
            Begin: slot * 16,
            End: slot * 16 + 16,
        };
        let mut data = core::ptr::null_mut();
        // SAFETY: the copy into these sixteen bytes is complete, as its fence
        // has passed. Nothing is written by the processor.
        unsafe {
            self.results.Map(0, Some(&range), Some(&mut data)).ok()?;
            let times = (!data.is_null())
                .then(|| data.cast::<[u64; 2]>().add(slot).read_unaligned());
            self.results.Unmap(0, Some(&D3D12_RANGE { Begin: 0, End: 0 }));
            times
        }
    }
    /// A graphics time as host nanoseconds, from both clocks at one moment.
    fn host(&self, time: u64, [graphics, host]: [u64; 2]) -> u64 {
        let now = nanoseconds(host, self.speed[1]);
        if time <= graphics {
            now.saturating_sub(nanoseconds(graphics - time, self.speed[0]))
        } else {
            now + nanoseconds(time - graphics, self.speed[0])
        }
    }
}

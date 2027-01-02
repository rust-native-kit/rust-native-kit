//! Bounded SFX and streamed music. Offline rendering and the live output
//! use the same mix function. The output feature enables device integration.
#![forbid(unsafe_code)]
mod media;
pub use media::{Clip, MediaInfo, Track, validate};
type Stereo = [f32; 2];
mod effects;
mod mixer;
mod occlusion;
mod reverb;
pub use effects::BusEffects;
pub use mixer::Mixer;
pub use occlusion::Occlusion;
pub use reverb::Reverb;
#[cfg(feature = "output")]
mod device;
#[cfg(feature = "output")]
mod output;
#[cfg(feature = "output")]
pub use bevy_seedling::{
    self as backend, SeedlingPlugins, context, edge, firewheel, node, nodes, platform, pool,
    prelude, sample, spatial,
};
mod beat;
pub use beat::{Beat, Hit, Lane, SongClock};
use crossbeam_queue::ArrayQueue;
#[cfg(feature = "output")]
pub use device::{DevicePolicy, DeviceStatus, GameAudioPlugin};
#[cfg(feature = "output")]
pub use output::{install, prepare_host, prepare_view};
use std::{
    fmt,
    sync::{
        Arc, Weak,
        atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering},
    },
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Bus {
    Music,
    Effects,
    Voice,
    Ambience,
    Ui,
}
impl Bus {
    pub const ALL: [Self; BUSES] = [
        Self::Music,
        Self::Effects,
        Self::Voice,
        Self::Ambience,
        Self::Ui,
    ];
    /// Sounds inside the game world, which a room can echo.
    const fn world(self) -> bool {
        matches!(self, Self::Effects | Self::Voice | Self::Ambience)
    }
}
const BUSES: usize = 5;
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Sound {
    bank: u64,
    index: usize,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Voice {
    bank: u64,
    sequence: u64,
}
#[derive(Clone, Copy, Debug)]
pub struct Play {
    pub sound: Sound,
    pub bus: Bus,
    pub gain: f32,
    pub pan: f32,
    pub speed: f32,
    pub priority: u8,
    pub repeat: bool,
}
impl Sound {
    pub fn on(self, bus: Bus) -> Play {
        Play {
            sound: self,
            bus,
            gain: 1.,
            pan: 0.,
            speed: 1.,
            priority: 64,
            repeat: false,
        }
    }
}
impl Play {
    pub fn gain(mut self, gain: f32) -> Self {
        self.gain = gain;
        self
    }
    pub fn priority(mut self, value: u8) -> Self {
        self.priority = value;
        self
    }
    pub fn speed(mut self, value: f32) -> Self {
        self.speed = value;
        self
    }
    pub fn pan(mut self, value: f32) -> Self {
        self.pan = value;
        self
    }
    pub fn looping(mut self) -> Self {
        self.repeat = true;
        self
    }
    /// Angles are computed from the listener's right axis. Attenuation
    /// smoothly reaches zero at far. Suitable for 2D (z=0) or world space.
    pub fn spatial(mut self, listener: Listener, position: [f32; 3], near: f32, far: f32) -> Self {
        match listener.levels(position, near, far, self.gain) {
            Ok((gain, pan)) => {
                self.gain = gain;
                self.pan = pan;
            }
            Err(_) => self.gain = f32::NAN,
        }
        self
    }
}
impl Listener {
    fn levels(
        self,
        position: [f32; 3],
        near: f32,
        far: f32,
        base_gain: f32,
    ) -> Result<(f32, f32), AudioError> {
        let [x, y, z] = std::array::from_fn(|i| position[i] - self.position[i]);
        let [a, b, c] = self.right;
        let radius = x.hypot(y).hypot(z);
        let length = a.hypot(b).hypot(c);
        if !radius.is_finite()
            || !length.is_finite()
            || length < 1e-6
            || near < 0.
            || !near.is_finite()
            || far <= near
            || !far.is_finite()
            || !(0.0..=4.0).contains(&base_gain)
        {
            return Err(AudioError::InvalidLevel);
        }
        let t = ((radius - near) / (far - near)).clamp(0., 1.);
        let gain = base_gain * (1. - t) * (1. - t) * (1. + 2. * t);
        let pan = if radius < 1e-6 {
            0.
        } else {
            // Normalize before multiplying, including for large world coordinates.
            (a / length * (x / radius) + b / length * (y / radius) + c / length * (z / radius))
                .clamp(-1., 1.)
        };
        Ok((gain, pan))
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Listener {
    pub position: [f32; 3],
    pub right: [f32; 3],
}
impl Default for Listener {
    fn default() -> Self {
        Self {
            position: [0.; 3],
            right: [1., 0., 0.],
        }
    }
}

enum Source {
    Effect(Clip),
    Music(Track),
}
impl Source {
    fn rate(&self) -> u32 {
        match self {
            Self::Effect(x) => x.rate,
            Self::Music(x) => x.rate,
        }
    }
}
struct Item {
    source: Source,
    limit: usize,
}
/// A sound is owned by one bank. A completed bank is immutable for the
/// duration of the mix. This keeps samples alive outside the audio callback.
pub struct SoundBank {
    id: u64,
    items: Vec<Item>,
}
impl Default for SoundBank {
    fn default() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(1);
        Self {
            id: NEXT.fetch_add(1, Ordering::Relaxed),
            items: Vec::new(),
        }
    }
}
impl SoundBank {
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
    pub fn len(&self) -> usize {
        self.items.len()
    }
    fn push(&mut self, source: Source, limit: usize) -> Sound {
        let key = Sound {
            bank: self.id,
            index: self.items.len(),
        };
        self.items.push(Item {
            source,
            limit: limit.clamp(1, 256),
        });
        key
    }
    pub fn add(&mut self, clip: Clip, concurrency: usize) -> Sound {
        self.push(Source::Effect(clip), concurrency)
    }
    pub fn stream(&mut self, track: Track) -> Sound {
        self.push(Source::Music(track), 1)
    }
    pub fn mixer(self, voices: usize) -> (Audio, Mixer) {
        let bank = Arc::new(self);
        let shared = Arc::new(Shared::new(&bank, voices.clamp(1, 256)));
        (Audio(shared.clone()), Mixer::new(shared, bank))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AudioError {
    Offline,
    ForeignSound,
    InvalidLevel,
    InvalidSpeed,
    QueueFull,
    SequenceExhausted,
}
impl fmt::Display for AudioError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Offline => "audio device is offline",
            Self::ForeignSound => "sound or voice belongs to another mixer",
            Self::InvalidLevel => "invalid audio gain or pan",
            Self::InvalidSpeed => "playback speed must be 0.25 to 4.0",
            Self::QueueFull => "audio command queue is full",
            Self::SequenceExhausted => "no more voice identifiers",
        })
    }
}
impl std::error::Error for AudioError {}
#[derive(Clone, Copy)]
enum Command {
    Start(Voice, Play, u32),
    Stop(Voice),
    Move(Voice, f32, f32, u32),
    StopBus(Bus),
}
struct Level {
    gain: AtomicU32,
    mute: AtomicBool,
    pause: AtomicBool,
}
impl Default for Level {
    fn default() -> Self {
        Self {
            gain: AtomicU32::new(1f32.to_bits()),
            mute: AtomicBool::new(false),
            pause: AtomicBool::new(false),
        }
    }
}
impl Level {
    fn get(&self) -> f32 {
        if self.mute.load(Ordering::Relaxed) {
            0.
        } else {
            f32::from_bits(self.gain.load(Ordering::Relaxed))
        }
    }
    fn set(&self, value: f32) -> Result<(), AudioError> {
        if !(0.0..=1.0).contains(&value) {
            return Err(AudioError::InvalidLevel);
        }
        self.gain.store(value.to_bits(), Ordering::Relaxed);
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Statistics {
    pub output_rate: u32,
    pub frames: u64,
    /// Device frames filled while the entire mixer was suspended.
    pub suspended_frames: u64,
    pub active: u32,
    pub peak: u32,
    pub started: u64,
    pub stolen: u64,
    pub rejected: u64,
    pub queue_full: u64,
    pub underruns: u64,
    pub limited: u64,
    pub stream_errors: u32,
}
#[derive(Default)]
struct Counters {
    rate: AtomicU32,
    frames: AtomicU64,
    suspended_frames: AtomicU64,
    active: AtomicU32,
    peak: AtomicU32,
    started: AtomicU64,
    stolen: AtomicU64,
    rejected: AtomicU64,
    queue_full: AtomicU64,
    underruns: AtomicU64,
    limited: AtomicU64,
}
const COMMANDS: usize = 256;

struct Shared {
    online: AtomicBool,
    // Device loss is recoverable. Destruction of the owning world is final,
    // even if a graph worker or a statistics reader still owns sample data.
    closed: AtomicBool,
    managed_by_world: bool,
    // Each ticket stores the full generation. No per-play allocation and
    // no completed-event queue that a sleeping game could forget to drain.
    tickets: Box<[AtomicU64]>,
    // Keeping an Audio handle in a UI callback must not keep the sound
    // bank, decompressed samples or the streaming worker alive.
    bank: Weak<SoundBank>,
    bank_id: u64,
    host_pause: Option<Arc<AtomicBool>>,
    lifecycle_pause: AtomicBool,
    limit: usize,
    queue: ArrayQueue<Command>,
    next: AtomicU64,
    master: Level,
    buses: [Level; BUSES],
    room: Room,
    effects: Effects,
    stats: Counters,
}
/// Settings are independent values. A block that reads a mix of two rooms only
/// moves on towards the newer one in the next block.
struct Room {
    amount: AtomicU32,
    decay: AtomicU32,
    damping: AtomicU32,
    requested: AtomicBool,
    /// Hands the buffers over to the device thread exactly once.
    tank: ArrayQueue<Box<reverb::Tank>>,
}
impl Room {
    fn new() -> Self {
        let bits = |v: f32| AtomicU32::new(v.to_bits());
        Self {
            amount: bits(Reverb::OFF.amount),
            decay: bits(Reverb::OFF.decay),
            damping: bits(Reverb::OFF.damping),
            requested: AtomicBool::new(false),
            tank: ArrayQueue::new(1),
        }
    }
    fn get(&self) -> Reverb {
        let value = |v: &AtomicU32| f32::from_bits(v.load(Ordering::Relaxed));
        Reverb {
            amount: value(&self.amount),
            decay: value(&self.decay),
            damping: value(&self.damping),
        }
    }
}
/// Like a room, each value is independent and moves smoothly.
struct Effects {
    values: [[AtomicU32; 8]; BUSES],
    requested: AtomicBool,
    rack: ArrayQueue<Box<effects::Rack>>,
    echoes: [AtomicBool; BUSES],
    /// Memory of an echo for a bus that wants its first one.
    lines: ArrayQueue<(usize, Box<[Stereo]>)>,
}
impl Effects {
    fn new() -> Self {
        Self {
            values: std::array::from_fn(|_| BusEffects::OFF.to_bits().map(AtomicU32::new)),
            requested: AtomicBool::new(false),
            rack: ArrayQueue::new(1),
            echoes: Default::default(),
            lines: ArrayQueue::new(BUSES),
        }
    }
    fn get(&self, bus: usize) -> BusEffects {
        BusEffects::from_bits(std::array::from_fn(|i| {
            self.values[bus][i].load(Ordering::Relaxed)
        }))
    }
}
impl Shared {
    fn close(&self) {
        self.closed.store(true, Ordering::Release);
    }
    fn closed(&self) -> bool {
        self.closed.load(Ordering::Acquire)
    }
    fn ticket(&self, id: Voice) -> &AtomicU64 {
        &self.tickets[id.sequence as usize & (self.tickets.len() - 1)]
    }
    fn live(&self, id: Voice) -> bool {
        self.ticket(id).load(Ordering::Acquire) == id.sequence
    }
    fn retire(&self, id: Voice) -> bool {
        // A producer can cancel between a render and a natural end. Never
        // release a later request that has already reused the same slot.
        self.ticket(id)
            .compare_exchange(id.sequence, 0, Ordering::AcqRel, Ordering::Relaxed)
            .is_ok()
    }
    fn reserve(&self) -> Result<Voice, AudioError> {
        for _ in 0..self.tickets.len() {
            let sequence = self
                .next
                .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |x| x.checked_add(1))
                .map_err(|_| AudioError::SequenceExhausted)?;
            let id = Voice {
                bank: self.bank_id,
                sequence,
            };
            let slot = self.ticket(id);
            if slot.load(Ordering::Relaxed) == 0
                && slot
                    .compare_exchange(0, sequence, Ordering::AcqRel, Ordering::Relaxed)
                    .is_ok()
            {
                return Ok(id);
            }
        }
        self.stats.queue_full.fetch_add(1, Ordering::Relaxed);
        Err(AudioError::QueueFull)
    }
    fn suspended(&self) -> bool {
        self.closed()
            || self.master.pause.load(Ordering::Relaxed)
            || self.lifecycle_pause.load(Ordering::Acquire)
            || self
                .host_pause
                .as_ref()
                .is_some_and(|flag| flag.load(Ordering::Acquire))
    }
    fn new(bank: &Arc<SoundBank>, limit: usize) -> Self {
        Self {
            online: AtomicBool::new(true),
            closed: AtomicBool::new(false),
            managed_by_world: false,
            bank: Arc::downgrade(bank),
            bank_id: bank.id,
            host_pause: None,
            lifecycle_pause: AtomicBool::new(false),
            limit,
            queue: ArrayQueue::new(COMMANDS),
            // One ticket per active/queued voice plus a command being read.
            tickets: (0..(limit + COMMANDS + 1).next_power_of_two())
                .map(|_| AtomicU64::new(0))
                .collect(),
            next: AtomicU64::new(1),
            master: Level::default(),
            buses: Default::default(),
            room: Room::new(),
            effects: Effects::new(),
            stats: Default::default(),
        }
    }
}
/// Thread-safe control surface. A successful play call means queued.
/// The next audio block may reject an inaudible or lower-priority voice.
#[cfg_attr(feature = "output", derive(bevy::prelude::Resource))]
#[derive(Clone)]
pub struct Audio(Arc<Shared>);
impl Audio {
    fn send(&self, cmd: Command) -> Result<(), AudioError> {
        if self.0.closed() {
            return Err(AudioError::Offline);
        }
        self.0.queue.push(cmd).map_err(|_| {
            self.0.stats.queue_full.fetch_add(1, Ordering::Relaxed);
            AudioError::QueueFull
        })?;
        if self.0.closed() {
            Err(AudioError::Offline)
        } else {
            Ok(())
        }
    }
    fn check(&self, bank: u64) -> Result<(), AudioError> {
        if bank == self.0.bank_id {
            Ok(())
        } else {
            Err(AudioError::ForeignSound)
        }
    }
    /// Check identity without retaining samples, also while the device is offline.
    pub fn owns(&self, sound: Sound) -> bool {
        sound.bank == self.0.bank_id
    }
    pub fn same_mixer(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
    /// Maximum simultaneous voices across all buses, including paused ones.
    /// The mixer still arbitrates between independently submitted requests.
    pub fn voice_limit(&self) -> usize {
        self.0.limit
    }
    /// Per-clip concurrency configured when the bank was built. This is
    /// immutable, so scene loaders can cache it outside the callback.
    pub fn sound_limit(&self, sound: Sound) -> Result<usize, AudioError> {
        self.check(sound.bank)?;
        if self.0.closed() {
            return Err(AudioError::Offline);
        }
        let bank = self.0.bank.upgrade().ok_or(AudioError::Offline)?;
        Ok(bank.items[sound.index].limit)
    }
    pub fn online(&self) -> bool {
        self.0.online.load(Ordering::Acquire) && !self.0.closed()
    }
    /// True after teardown when the graph and in-flight readers have let go
    /// of this bank. An unavailable device may still retain an open bank.
    /// This does not measure OS audio buffers or separately cloned clips.
    pub fn bank_released(&self) -> bool {
        self.0.closed() && self.0.bank.strong_count() == 0
    }
    pub fn play(&self, p: Play) -> Result<Voice, AudioError> {
        self.play_occluded(p, Occlusion::OPEN)
    }
    /// Apply transmission before voice arbitration and deliver the filter
    /// and gain together in a single command.
    pub fn play_occluded(&self, mut p: Play, path: Occlusion) -> Result<Voice, AudioError> {
        self.check(p.sound.bank)?;
        if self.0.closed() || !self.online() && !p.repeat {
            return Err(AudioError::Offline);
        }
        if !(0.0..=4.0).contains(&p.gain) || !(-1.0..=1.0).contains(&p.pan) {
            return Err(AudioError::InvalidLevel);
        }
        if !(0.25..=4.0).contains(&p.speed) {
            return Err(AudioError::InvalidSpeed);
        }
        p.gain = path.apply(p.gain);
        let id = self.0.reserve()?;
        if let Err(error) = self.send(Command::Start(id, p, path.cutoff())) {
            self.0.retire(id);
            return Err(error);
        }
        Ok(id)
    }
    /// True while queued, playing or frozen. Rejection, stealing, end of
    /// playback and closing the bank retire this precise generation.
    pub fn is_live(&self, id: Voice) -> bool {
        id.bank == self.0.bank_id && !self.0.closed() && self.0.live(id)
    }
    /// Cancel an owned voice even if the command queue is full. This also
    /// invalidates a pending start. The processor observes it by the next
    /// block and fades any remaining signal. Use stop for ordered commands.
    pub fn cancel(&self, id: Voice) -> bool {
        id.bank == self.0.bank_id && !self.0.closed() && self.0.retire(id)
    }
    pub fn stop(&self, id: Voice) -> Result<(), AudioError> {
        self.check(id.bank)?;
        self.send(Command::Stop(id))
    }
    pub fn stop_bus(&self, bus: Bus) -> Result<(), AudioError> {
        self.send(Command::StopBus(bus))
    }
    /// Set a clear path, removing any prior obstruction without seeking.
    pub fn position(&self, id: Voice, gain: f32, pan: f32) -> Result<(), AudioError> {
        self.position_occluded(id, gain, pan, Occlusion::OPEN)
    }
    /// Pass gain after distance attenuation, before the obstruction. Never
    /// multiply by a previous frame's transmission.
    pub fn position_occluded(
        &self,
        id: Voice,
        gain: f32,
        pan: f32,
        path: Occlusion,
    ) -> Result<(), AudioError> {
        self.check(id.bank)?;
        if !(0.0..=4.0).contains(&gain) || !(-1.0..=1.0).contains(&pan) {
            return Err(AudioError::InvalidLevel);
        }
        self.send(Command::Move(id, path.apply(gain), pan, path.cutoff()))
    }
    /// Update a moving source or listener without restarting the voice.
    /// Supply the original (unattenuated) gain on every update.
    pub fn spatial(
        &self,
        id: Voice,
        listener: Listener,
        position: [f32; 3],
        near: f32,
        far: f32,
        gain: f32,
    ) -> Result<(), AudioError> {
        let (gain, pan) = listener.levels(position, near, far, gain)?;
        self.position(id, gain, pan)
    }
    /// Gain is linear. Mute does not change the stored gain or stop time.
    pub fn master(&self, gain: f32) -> Result<(), AudioError> {
        self.0.master.set(gain)
    }
    pub fn gain(&self, bus: Bus, value: f32) -> Result<(), AudioError> {
        self.0.buses[bus as usize].set(value)
    }
    /// Place the effects, voices and ambience in a room. The change is
    /// smoothed over about a tenth of a second.
    pub fn set_reverb(&self, room: Reverb) -> Result<(), AudioError> {
        if !room.valid() {
            return Err(AudioError::InvalidLevel);
        }
        let slot = &self.0.room;
        if room.amount > 0. && !slot.requested.swap(true, Ordering::AcqRel) {
            let _ = slot.tank.push(Box::new(reverb::Tank::new()));
        }
        slot.decay.store(room.decay.to_bits(), Ordering::Relaxed);
        slot.damping
            .store(room.damping.to_bits(), Ordering::Relaxed);
        slot.amount.store(room.amount.to_bits(), Ordering::Relaxed);
        Ok(())
    }
    pub fn reverb(&self) -> Reverb {
        self.0.room.get()
    }
    /// Change what a bus sounds like: muffled, thin, with an echo, evened out,
    /// or quieter while another bus plays. All changes are smooth.
    pub fn set_effects(&self, bus: Bus, effects: BusEffects) -> Result<(), AudioError> {
        if !effects.valid() {
            return Err(AudioError::InvalidLevel);
        }
        let (slot, i) = (&self.0.effects, bus as usize);
        if effects.echo > 0. && !slot.echoes[i].swap(true, Ordering::AcqRel) {
            let _ = slot.lines.push((i, effects::Rack::line()));
        }
        if effects != BusEffects::OFF && !slot.requested.swap(true, Ordering::AcqRel) {
            let _ = slot.rack.push(Box::new(effects::Rack::new()));
        }
        for (value, bits) in slot.values[i].iter().zip(effects.to_bits()) {
            value.store(bits, Ordering::Relaxed);
        }
        Ok(())
    }
    pub fn effects(&self, bus: Bus) -> BusEffects {
        self.0.effects.get(bus as usize)
    }
    pub fn mute(&self, bus: Bus, value: bool) {
        self.0.buses[bus as usize]
            .mute
            .store(value, Ordering::Relaxed);
    }
    pub fn pause(&self, bus: Bus, value: bool) {
        self.0.buses[bus as usize]
            .pause
            .store(value, Ordering::Relaxed);
    }
    /// Device suspension bypasses the command queue so even a full queue
    /// cannot prevent it. The playhead freezes at the next audio block.
    pub fn suspend(&self, value: bool) {
        self.0.master.pause.store(value, Ordering::Relaxed);
    }
    /// Host lifecycle is independent of game pause and individual bus pauses.
    /// Resuming a window must not unpause the game's pause menu.
    pub fn set_lifecycle_paused(&self, paused: bool) {
        self.0.lifecycle_pause.store(paused, Ordering::Release);
    }
    /// Whether the next block will freeze all voice cursors.
    pub fn suspended(&self) -> bool {
        self.0.suspended()
    }
    pub fn stats(&self) -> Statistics {
        let s = &self.0.stats;
        let bank = if self.0.closed() {
            None
        } else {
            self.0.bank.upgrade()
        };
        let stream_errors = bank
            .iter()
            .flat_map(|b| &b.items)
            .filter(|i| matches!(&i.source,Source::Music(t) if t.failed()))
            .count() as u32;
        Statistics {
            output_rate: s.rate.load(Ordering::Relaxed),
            frames: s.frames.load(Ordering::Relaxed),
            suspended_frames: s.suspended_frames.load(Ordering::Relaxed),
            active: if bank.is_some() {
                s.active.load(Ordering::Relaxed)
            } else {
                0
            },
            peak: s.peak.load(Ordering::Relaxed),
            started: s.started.load(Ordering::Relaxed),
            stolen: s.stolen.load(Ordering::Relaxed),
            rejected: s.rejected.load(Ordering::Relaxed),
            queue_full: s.queue_full.load(Ordering::Relaxed),
            underruns: s.underruns.load(Ordering::Relaxed),
            limited: s.limited.load(Ordering::Relaxed),
            stream_errors,
        }
    }
}
#[cfg(test)]
mod tests;

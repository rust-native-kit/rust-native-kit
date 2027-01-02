//! No allocation, file I/O, blocking synchronization or ECS calls inside mix.
use super::occlusion::LowPass;
use super::{Arc, BUSES, Command, Ordering, Play, Shared, Source, Stereo, Track, Voice};

#[derive(Clone, Copy, Default)]
struct StreamCursor {
    left: Option<Stereo>,
    right: Option<Stereo>,
}
enum Sample {
    Frame(Stereo),
    Done,
    Starved,
}
#[derive(Clone, Copy)]
struct Playing {
    id: Voice,
    config: Play,
    pos: f64,
    cursor: StreamCursor,
    filter: LowPass,
    level: Stereo,
    last: Stereo,
}
impl Playing {
    fn new(id: Voice, config: Play, cutoff: u32) -> Self {
        Self {
            id,
            config,
            pos: 0.,
            cursor: StreamCursor::default(),
            filter: LowPass::new(cutoff),
            level: [0.; 2],
            last: [0.; 2],
        }
    }
    /// A stable level and an integral 1:1 playhead need no interpolation.
    /// Accumulate contiguous runs so the compiler can vectorize both channels.
    /// The return value is the first frame after a non-looping voice ended.
    fn mix_native(&mut self, pcm: &[Stereo], left: &mut [f32], right: &mut [f32]) -> Option<usize> {
        let mut index = self.pos as usize;
        let mut offset = 0;
        let [l_gain, r_gain] = self.level;
        while offset < left.len() {
            if index >= pcm.len() {
                if !self.config.repeat {
                    break;
                }
                index %= pcm.len();
            }
            let n = (pcm.len() - index).min(left.len() - offset);
            let source = &pcm[index..index + n];
            let l = &mut left[offset..offset + n];
            let r = &mut right[offset..offset + n];
            for ((l, r), frame) in l.iter_mut().zip(r).zip(source) {
                *l += frame[0] * l_gain;
                *r += frame[1] * r_gain;
            }
            index += n;
            offset += n;
        }
        self.pos = index as f64;
        if offset > 0 {
            let last = pcm[index - 1];
            self.last = [last[0] * l_gain, last[1] * r_gain];
        }
        (offset < left.len()).then_some(offset)
    }

    #[inline]
    fn next_clip(&mut self, pcm: &[Stereo], step: f64) -> Option<Stereo> {
        if self.pos >= pcm.len() as f64 {
            if !self.config.repeat {
                return None;
            }
            self.pos %= pcm.len() as f64;
        }
        let index = self.pos as usize;
        let first = pcm[index];
        let next = if index + 1 < pcm.len() {
            pcm[index + 1]
        } else if self.config.repeat {
            pcm[0]
        } else {
            [0.; 2]
        };
        Some(self.interpolate(first, next, (self.pos - index as f64) as f32, step))
    }

    #[inline]
    fn interpolate(&mut self, a: Stereo, b: Stereo, fraction: f32, step: f64) -> Stereo {
        self.pos += step;
        [
            a[0] + (b[0] - a[0]) * fraction,
            a[1] + (b[1] - a[1]) * fraction,
        ]
    }

    /// A moving playhead can still have constant gain for the whole block.
    fn mix_steady(
        &mut self,
        pcm: &[Stereo],
        step: f64,
        left: &mut [f32],
        right: &mut [f32],
    ) -> Option<usize> {
        if step == 1. && self.pos.fract() == 0. {
            return self.mix_native(pcm, left, right);
        }
        let [l_gain, r_gain] = self.level;
        for (i, (l, r)) in left.iter_mut().zip(right).enumerate() {
            let Some([x, y]) = self.next_clip(pcm, step) else {
                return Some(i);
            };
            self.last = [x * l_gain, y * r_gain];
            *l += self.last[0];
            *r += self.last[1];
        }
        None
    }

    fn next(&mut self, source: &Source, step: f64) -> Sample {
        match source {
            Source::Effect(clip) => self
                .next_clip(&clip.pcm, step)
                .map_or(Sample::Done, Sample::Frame),
            Source::Music(track) => {
                let Some((a, b)) = self.advance_track(track) else {
                    return if track.failed() {
                        Sample::Done
                    } else {
                        Sample::Starved
                    };
                };
                Sample::Frame(self.interpolate(a, b, self.pos as f32, step))
            }
        }
    }
    fn advance_track(&mut self, track: &Track) -> Option<(Stereo, Stereo)> {
        if self.cursor.left.is_none() {
            self.cursor.left = track.take();
        }
        self.cursor.left?;
        if self.cursor.right.is_none() {
            self.cursor.right = track.take();
        }
        self.cursor.right?;
        while self.pos >= 1.0 {
            let sample = track.take()?;
            self.cursor.left = self.cursor.right;
            self.cursor.right = Some(sample);
            self.pos -= 1.0;
        }
        Some((self.cursor.left?, self.cursor.right?))
    }
}
#[derive(Clone, Copy, Default)]
struct Slot {
    voice: Option<Playing>,
    tail: Stereo,
    remaining: u32,
    /// Index of the bus the tail belongs to.
    tail_bus: usize,
}
impl Slot {
    fn fade(&mut self, ramp: u32, shared: &Shared) {
        if let Some(v) = self.voice.take() {
            shared.retire(v.id);
            self.tail = v.last;
            self.tail_bus = v.config.bus as usize;
            self.remaining = ramp;
        }
    }
    fn render_tail(&mut self, left: &mut [f32], right: &mut [f32], ramp: u32) {
        if self.remaining == 0 {
            return;
        }
        for (l, r) in left
            .iter_mut()
            .zip(right.iter_mut())
            .take(self.remaining as usize)
        {
            let factor = self.remaining as f32 / ramp as f32;
            *l += self.tail[0] * factor;
            *r += self.tail[1] * factor;
            self.remaining -= 1;
        }
    }
}

/// What stays the same for all voices of a block.
struct Block<'a> {
    shared: &'a Shared,
    bank: &'a super::SoundBank,
    levels: [(f32, bool); BUSES],
    rate: u32,
    ramp: u32,
}
/// Add one voice. False without one, or after its last frame.
fn render_voice(slot: &mut Slot, mix: &Block, left: &mut [f32], right: &mut [f32]) -> bool {
    let (rate, ramp) = (mix.rate, mix.ramp);
    let Some(v) = &mut slot.voice else {
        return false;
    };
    let config = v.config;
    let (gain, frozen) = mix.levels[config.bus as usize];
    if frozen {
        v.level = [0.; 2];
        v.last = [0.; 2];
        return true;
    }
    let gain = gain * config.gain;
    let target = [
        gain * (1. - config.pan.max(0.)).sqrt(),
        gain * (1. + config.pan.min(0.)).sqrt(),
    ];
    let source = &mix.bank.items[config.sound.index].source;
    let step = source.rate() as f64 / rate as f64 * config.speed as f64;
    let filter = v.filter.prepare(rate);
    let end = if filter.is_none()
        && let Source::Effect(clip) = source
        && v.level == target
    {
        v.mix_steady(clip.pcm.as_slice(), step, left, right)
    } else {
        let mut end = None;
        // Interpolate in the first two milliseconds of a changed gain.
        let frames = ramp.min(left.len() as u32) as usize;
        let start = v.level;
        for i in 0..left.len() {
            let sample = match v.next(source, step) {
                Sample::Frame(frame) => frame,
                Sample::Done => {
                    end = Some(i);
                    break;
                }
                Sample::Starved => {
                    mix.shared.stats.underruns.fetch_add(1, Ordering::Relaxed);
                    v.level = [0.; 2];
                    v.last = [0.; 2];
                    break;
                }
            };
            let mut k = 1.;
            if i < frames {
                k = (i + 1) as f32 / frames as f32;
                v.level = [
                    start[0] + (target[0] - start[0]) * k,
                    start[1] + (target[1] - start[1]) * k,
                ];
            }
            let sample = if let Some(initial) = filter {
                v.filter.process(sample, initial, k)
            } else {
                sample
            };
            v.last = [sample[0] * v.level[0], sample[1] * v.level[1]];
            left[i] += v.last[0];
            right[i] += v.last[1];
        }
        end
    };
    if let Some(i) = end {
        slot.fade(ramp, mix.shared);
        slot.render_tail(&mut left[i..], &mut right[i..], ramp);
        false
    } else if let Source::Effect(effect) = source
        && !v.config.repeat
        && v.pos >= effect.pcm.len() as f64
    {
        slot.fade(ramp, mix.shared);
        false
    } else {
        true
    }
}

/// Common real-time and offline mixer. Each voice contributes to two planar
/// buffers. The creation path preallocates one slot per allowed voice.
pub struct Mixer {
    shared: Arc<Shared>,
    bank: Arc<super::SoundBank>,
    slots: Box<[Slot]>,
    rate: u32,
    tank: Option<Box<super::reverb::Tank>>,
    rack: Option<Box<super::effects::Rack>>,
}
impl Drop for Mixer {
    fn drop(&mut self) {
        if !self.shared.managed_by_world {
            self.shared.close();
        }
        for slot in &self.slots {
            if let Some(v) = slot.voice {
                self.shared.retire(v.id);
            }
        }
    }
}
impl Mixer {
    pub(super) fn new(shared: Arc<Shared>, bank: Arc<super::SoundBank>) -> Self {
        let slots = vec![Slot::default(); shared.limit].into_boxed_slice();
        Self {
            shared,
            bank,
            slots,
            rate: 48000,
            tank: None,
            rack: None,
        }
    }
    pub fn contains(&self, id: Voice) -> bool {
        self.slots
            .iter()
            .any(|s| s.voice.is_some_and(|v| v.id == id))
    }
    fn start(&mut self, id: Voice, config: Play, cutoff: u32, ramp: u32) {
        let stats = &self.shared.stats;
        let key = config.sound.index;
        let limit = self.bank.items[key].limit;
        if !self.shared.live(id) {
            return;
        }
        // A silent distant sound must not steal an audible entry.
        if config.gain == 0. && !config.repeat {
            self.shared.retire(id);
            stats.rejected.fetch_add(1, Ordering::Relaxed);
            return;
        }
        let mut count = 0;
        let mut free = None;
        let mut worst = None;
        let mut same = None;
        for (i, slot) in self.slots.iter_mut().enumerate() {
            // A producer may have cancelled the previous owner after the
            // block's initial sweep and just before this Start was queued.
            // Exclude that voice from both the clip and global budgets.
            if slot.voice.is_some_and(|v| !self.shared.live(v.id)) {
                slot.fade(ramp, &self.shared);
            }
            if let Some(old) = slot.voice {
                let score = (
                    old.config.priority,
                    old.config.gain.to_bits(),
                    old.id.sequence,
                    i,
                );
                if worst.is_none_or(|s| score < s) {
                    worst = Some(score);
                }
                if old.config.sound == config.sound {
                    count += 1;
                    if same.is_none_or(|s| score < s) {
                        same = Some(score);
                    }
                }
            } else if free.is_none() {
                free = Some(i);
            }
        }
        let index = if count < limit
            && let Some(index) = free
        {
            index
        } else {
            let Some((priority, amplitude, _, index)) = (if count >= limit { same } else { worst })
            else {
                self.shared.retire(id);
                return;
            };
            if (config.priority, config.gain.to_bits()) < (priority, amplitude) {
                self.shared.retire(id);
                stats.rejected.fetch_add(1, Ordering::Relaxed);
                return;
            }
            stats.stolen.fetch_add(1, Ordering::Relaxed);
            self.slots[index].fade(ramp, &self.shared);
            index
        };
        self.slots[index].voice = Some(Playing::new(id, config, cutoff));
        stats.started.fetch_add(1, Ordering::Relaxed);
    }
    fn commands(&mut self, ramp: u32) {
        // Bound the work even if a producer refills the queue while rendering.
        for _ in 0..self.shared.queue.capacity() {
            let Some(c) = self.shared.queue.pop() else {
                break;
            };
            match c {
                Command::Start(id, p, cutoff) => self.start(id, p, cutoff, ramp),
                Command::Stop(id) => {
                    for slot in &mut self.slots {
                        if slot.voice.is_some_and(|v| v.id == id) {
                            slot.fade(ramp, &self.shared);
                            break;
                        }
                    }
                }
                Command::StopBus(bus) => {
                    for slot in &mut self.slots {
                        if slot.voice.is_some_and(|v| v.config.bus == bus) {
                            slot.fade(ramp, &self.shared);
                        }
                    }
                }
                Command::Move(id, gain, pan, cutoff) => {
                    for slot in &mut self.slots {
                        if let Some(v) = &mut slot.voice
                            && v.id == id
                        {
                            v.config.gain = gain;
                            v.config.pan = pan;
                            v.filter.set(cutoff);
                            break;
                        }
                    }
                }
            }
        }
    }

    /// Render one device block. Invalid rate or channel lengths are silenced.
    pub fn mix(&mut self, rate: u32, left: &mut [f32], right: &mut [f32]) {
        left.fill(0.);
        right.fill(0.);
        if self.shared.closed()
            || !(8000..=384000).contains(&rate)
            || left.len() != right.len()
            || left.is_empty()
        {
            return;
        }
        if rate != self.rate {
            // Keep fractional source positions across a device restart, but
            // clear old tails whose duration was expressed in device samples.
            self.rate = rate;
            for slot in &mut self.slots {
                slot.remaining = 0;
            }
        }
        let ramp = (rate / 500).max(1);
        // Cancelled voices free capacity before new starts compete for it.
        for slot in &mut self.slots {
            if slot.voice.is_some_and(|v| !self.shared.live(v.id)) {
                slot.fade(ramp, &self.shared);
            }
        }
        self.commands(ramp);
        let s = &self.shared;
        s.stats
            .frames
            .fetch_add(left.len() as u64, Ordering::Relaxed);
        s.stats.rate.store(rate, Ordering::Relaxed);
        let paused = s.suspended();
        if paused {
            s.stats
                .suspended_frames
                .fetch_add(left.len() as u64, Ordering::Relaxed);
        }
        let master = s.master.get();
        let levels: [(f32, bool); BUSES] = std::array::from_fn(|i| {
            let bus = &s.buses[i];
            (
                master * bus.get(),
                paused || bus.pause.load(Ordering::Relaxed),
            )
        });
        if self.tank.is_none() {
            self.tank = s.room.tank.pop();
        }
        if self.rack.is_none() {
            self.rack = s.effects.rack.pop();
        }
        if let Some(rack) = &mut self.rack {
            while let Some((bus, line)) = s.effects.lines.pop() {
                rack.give(bus, line);
            }
        }
        let peak = self
            .slots
            .iter()
            .filter(|slot| slot.voice.is_some())
            .count() as u32;
        let block = Block {
            shared: s,
            bank: &self.bank,
            levels,
            rate,
            ramp,
        };
        let world = |bus: usize| super::Bus::ALL[bus].world();
        if let Some(rack) = &mut self.rack {
            let effects = std::array::from_fn(|i| s.effects.get(i));
            for (left, right) in left
                .chunks_mut(super::effects::CHUNK)
                .zip(right.chunks_mut(super::effects::CHUNK))
            {
                let frames = left.len();
                rack.clear(frames);
                for slot in &mut self.slots {
                    if !paused && slot.remaining > 0 {
                        let (l, r) = rack.plane(slot.tail_bus, frames);
                        slot.render_tail(l, r, ramp);
                    }
                    if let Some(v) = slot.voice {
                        let (l, r) = rack.plane(v.config.bus as usize, frames);
                        render_voice(slot, &block, l, r);
                    }
                }
                if paused {
                    // Echoes wait together with the voices.
                    continue;
                }
                rack.process(rate, &effects, frames);
                for room in [true, false] {
                    for bus in (0..BUSES).filter(|bus| world(*bus) == room) {
                        let (l, r) = rack.plane(bus, frames);
                        for (out, v) in left.iter_mut().zip(l) {
                            *out += *v;
                        }
                        for (out, v) in right.iter_mut().zip(r) {
                            *out += *v;
                        }
                    }
                    if room && let Some(tank) = &mut self.tank {
                        tank.process(rate, s.room.get(), left, right);
                    }
                }
            }
        } else {
            // With a room, the sounds of the world are mixed first and the room
            // hears exactly those. Without one there is a single pass.
            let passes = if self.tank.is_some() { 2 } else { 1 };
            for pass in 0..passes {
                let turn = |bus: usize| passes == 1 || (pass == 0) == world(bus);
                for slot in &mut self.slots {
                    if !paused && turn(slot.tail_bus) {
                        slot.render_tail(left, right, ramp);
                    }
                    if slot.voice.is_some_and(|v| turn(v.config.bus as usize)) {
                        render_voice(slot, &block, left, right);
                    }
                }
                if pass == 0
                    && !paused
                    && let Some(tank) = &mut self.tank
                {
                    tank.process(rate, s.room.get(), left, right);
                }
            }
        }
        let active = self
            .slots
            .iter()
            .filter(|slot| slot.voice.is_some())
            .count() as u32;
        s.stats.active.store(active, Ordering::Relaxed);
        s.stats.peak.fetch_max(peak, Ordering::Relaxed);
        let mut limited = 0;
        for sample in left.iter_mut().chain(right.iter_mut()) {
            let a = sample.abs();
            if a > 0.9 {
                // Soft knee, unity gain below the shoulder, asymptote at 1.
                *sample = sample.signum() * (1. - 0.01 / (a - 0.8));
                limited += 1;
            } else if !a.is_finite() {
                *sample = 0.;
                limited += 1;
            }
        }
        if limited > 0 {
            s.stats.limited.fetch_add(limited, Ordering::Relaxed);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Bus, Clip, SoundBank};

    #[test]
    fn cancellation_during_a_block_does_not_block_its_replacement() {
        let mut bank = SoundBank::default();
        let clip = Clip::from_pcm(48000, vec![[0.1; 2]; 128]).unwrap();
        let sound = bank.add(clip, 1);
        let (a, mut mixer) = bank.mixer(1);
        let first = a
            .play(sound.on(Bus::Effects).priority(200).looping())
            .unwrap();
        mixer.mix(48000, &mut [0.; 128], &mut [0.; 128]);
        assert!(mixer.contains(first));
        // Model the producer running after the initial cancellation sweep,
        // before the callback consumes the next Start command.
        assert!(a.cancel(first));
        let replacement = a
            .play(sound.on(Bus::Effects).priority(10).looping())
            .unwrap();
        mixer.commands(96);
        assert!(mixer.contains(replacement));
        assert!(!mixer.contains(first));
        assert_eq!((a.stats().stolen, a.stats().rejected), (0, 0));
    }

    #[test]
    fn native_rate_matches_scalar_with_offsets_wraparound_and_voice_tails() {
        for len in [1usize, 2, 7, 64, 257] {
            let mut bank = SoundBank::default();
            let clip = Clip::from_pcm(
                48000,
                (0..len)
                    .map(|i| [(i % 7) as f32 * 0.1 - 0.3, (i % 5) as f32 * 0.05])
                    .collect(),
            )
            .unwrap();
            let sound = bank.add(clip.clone(), 1);
            let source = Source::Effect(clip.clone());
            for repeat in [false, true] {
                let mut config = sound.on(Bus::Effects);
                config.repeat = repeat;
                let id = Voice {
                    bank: bank.id,
                    sequence: 1,
                };
                for offset in [0, len - 1, len, len + 1] {
                    for frames in [1usize, 7, 32, 128, 1024] {
                        let mut a = Playing::new(id, config, 0);
                        a.pos = offset as f64;
                        a.level = [0.74, 0.21];
                        a.last = [-0.25, 0.1];
                        let mut reference = a;
                        let (mut left, mut right) = (vec![0.3; frames], vec![0.1; frames]);
                        let end = a.mix_native(&clip.pcm, &mut left, &mut right);
                        let mut done = None;
                        for i in 0..frames {
                            match reference.next(&source, 1.) {
                                Sample::Frame(s) => {
                                    reference.last =
                                        [s[0] * reference.level[0], s[1] * reference.level[1]];
                                    assert_eq!(
                                        (left[i], right[i]),
                                        (0.3 + reference.last[0], 0.1 + reference.last[1])
                                    );
                                }
                                Sample::Done => {
                                    done = Some(i);
                                    assert!(left[i..].iter().all(|v| *v == 0.3));
                                    assert!(right[i..].iter().all(|v| *v == 0.1));
                                    break;
                                }
                                Sample::Starved => unreachable!(),
                            }
                        }
                        assert_eq!((end, a.pos, a.last), (done, reference.pos, reference.last));
                    }
                }
            }
        }
    }

    #[test]
    fn rate_changed_loops_match_a_fractional_reference_across_blocks() {
        // Deterministic PCM, including discontinuities at the wrap point.
        let pcm: Vec<_> = (0..73)
            .map(|i| [(i % 13) as f32 / 32., -((i % 7) as f32) / 10.])
            .collect();
        for (sample_rate, device_rate, speed) in [
            (48000, 44100, 1.0),
            (44100, 48000, 0.25),
            (48000, 48000, 1.0),
            (192000, 8000, 4.0),
        ] {
            let mut bank = SoundBank::default();
            let sound = bank.add(Clip::from_pcm(sample_rate, pcm.clone()).unwrap(), 1);
            let (control, mut mixer) = bank.mixer(1);
            control
                .play(sound.on(Bus::Effects).looping().speed(speed))
                .unwrap();
            let step = sample_rate as f64 / device_rate as f64 * speed as f64;
            let mut position = 0.0_f64;
            for block in [256, 17, 1, 73, 513, 128] {
                let (mut left, mut right) = (vec![0.; block], vec![0.; block]);
                mixer.mix(device_rate, &mut left, &mut right);
                for (i, (l, r)) in left.iter().zip(&right).enumerate() {
                    if position >= pcm.len() as f64 {
                        position %= pcm.len() as f64;
                    }
                    let a = position.floor() as usize;
                    let b = (a + 1) % pcm.len();
                    let t = (position - a as f64) as f32;
                    let gain = if block == 256 {
                        let n = (device_rate / 500) as usize;
                        // Gain reaches unity during the initial 2 ms.
                        ((i + 1) as f32 / n as f32).min(1.)
                    } else {
                        1.
                    };
                    let expected = |i: usize| (pcm[a][i] + (pcm[b][i] - pcm[a][i]) * t) * gain;
                    assert_eq!((*l, *r), (expected(0), expected(1)));
                    position += step;
                }
            }
        }
    }

    #[test]
    fn fractional_cursor_survives_a_switch_to_the_native_device_rate() {
        let mut bank = SoundBank::default();
        let clip = Clip::from_pcm(
            48000,
            (0..1024)
                .map(|i| [if i % 2 == 0 { 0. } else { 0.5 }; 2])
                .collect(),
        )
        .unwrap();
        let sound = bank.add(clip, 1);
        let (audio, mut mixer) = bank.mixer(1);
        audio.play(sound.on(Bus::Ui)).unwrap();
        mixer.mix(96000, &mut [0.], &mut [0.]);
        let (mut l, mut r) = ([0.; 128], [0.; 128]);
        mixer.mix(48000, &mut l, &mut r);
        assert!(l.iter().chain(&r).all(|v| *v == 0.25));
    }
}

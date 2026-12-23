//! `AudioTrack` takes the samples from a thread that waits for it.
use super::Fill;
use crate::AvError;
use rnkit_android_sdk::{
    Env, Global, PrimitiveArray, Reference,
    android::media::{
        AudioAttributes, AudioAttributes_Builder, AudioFormat, AudioFormat_Builder, AudioManager,
        AudioTimestamp, AudioTrack,
    },
    attach,
    java::lang::System,
};
use std::{
    sync::{Arc, Condvar, Mutex, MutexGuard},
    thread::{self, JoinHandle},
    time::Duration,
};

/// Frames that are written at a time.
const PIECE: usize = 1024;

#[derive(Default)]
struct State {
    plays: bool,
    over: bool,
}
#[derive(Default)]
struct Shared {
    state: Mutex<State>,
    changed: Condvar,
}
impl Shared {
    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }
    fn change(&self, change: impl FnOnce(&mut State)) {
        change(&mut self.state());
        self.changed.notify_all();
    }
    /// Wait until it plays. False when it is over.
    fn wait(&self) -> bool {
        let state = self
            .changed
            .wait_while(self.state(), |s| !s.plays && !s.over);
        !state.unwrap_or_else(|e| e.into_inner()).over
    }
}

pub(super) struct Speaker {
    track: Global<AudioTrack>,
    shared: Arc<Shared>,
    writer: Option<JoinHandle<()>>,
}

fn track(env: Env<'_>, rate: u32, channels: u16) -> Option<&AudioTrack> {
    let (rate, wide) = (rate as i32, i32::from(channels));
    let kind = AudioFormat::ENCODING_PCM_FLOAT;
    let mask = match channels {
        1 => AudioFormat::CHANNEL_OUT_MONO,
        _ => AudioFormat::CHANNEL_OUT_STEREO,
    };
    let least = AudioTrack::get_min_buffer_size(env, rate, mask, kind);
    let room = least.max(PIECE as i32 * 4 * wide) * 2;
    let use_for = AudioAttributes_Builder::new(env);
    use_for.set_usage(AudioAttributes::USAGE_MEDIA);
    use_for.set_content_type(AudioAttributes::CONTENT_TYPE_MOVIE);
    let format = AudioFormat_Builder::new(env);
    format.set_sample_rate(rate).ok()?;
    format.set_encoding(kind).ok()?;
    format.set_channel_mask(mask);
    let track = AudioTrack::new_audio_attributes_audio_format_int_int_int(
        env,
        use_for.build()?,
        format.build()?,
        room,
        AudioTrack::MODE_STREAM,
        AudioManager::AUDIO_SESSION_ID_GENERATE,
    )
    .ok()?;
    if track.get_state() == AudioTrack::STATE_INITIALIZED {
        return Some(track);
    }
    track.release();
    None
}

/// Write until it is over. The device counts what it played, so what was made
/// is written to the last sample, even after a pause.
fn write(
    env: Env<'_>,
    track: &AudioTrack,
    shared: &Shared,
    rate: u32,
    wide: usize,
    mut fill: Fill,
) {
    let time = AudioTimestamp::new(env);
    let samples = PrimitiveArray::<f32>::new(env, PIECE * wide);
    let mut piece = vec![0.; PIECE * wide];
    let mut written = 0_i64;
    while shared.wait() {
        let (at, ahead) = if track.get_timestamp(time) {
            let age = System::nano_time(env) - time.nano_time();
            (age, written - time.frame_position())
        } else {
            // It counts in 32 bits, though this is only asked at the start.
            (0, written - i64::from(track.get_playback_head_position()))
        };
        let delay = ahead * 1_000_000_000 / i64::from(rate) - at;
        fill(
            &mut piece,
            Duration::from_nanos(u64::try_from(delay).unwrap_or(0)),
        );
        samples.write(0, &piece);
        let mut from = 0;
        while from < piece.len() && shared.wait() {
            let left = (piece.len() - from) as i32;
            let way = AudioTrack::WRITE_BLOCKING;
            let took = track.write_float_array_int_int_int(samples, from as i32, left, way);
            if took <= 0 {
                // It was held, or its device is changing.
                thread::sleep(Duration::from_millis(5));
                continue;
            }
            from += took as usize;
            written += took as i64 / wide as i64;
        }
    }
}

impl Speaker {
    pub fn open(rate: u32, channels: u16, fill: Fill) -> Result<Self, AvError> {
        let track = attach(|env| track(env, rate, channels).map(|track| track.global()));
        let track = track.ok_or(AvError::Unsupported)?;
        let shared = Arc::new(Shared::default());
        let (own, state) = (track.clone(), shared.clone());
        let work = move || {
            // SAFETY: It only changes how soon this thread runs. 0 is itself.
            unsafe { setpriority(PRIO_PROCESS, 0, SOON) };
            attach(|env| write(env, own.get(env), &state, rate, channels.into(), fill));
        };
        let writer = thread::Builder::new()
            .name("rnkit-speaker".into())
            .spawn(work)
            .map_err(|e| AvError::Failed(e.to_string()))?;
        Ok(Self {
            track,
            shared,
            writer: Some(writer),
        })
    }
    pub fn play(&self) -> Result<(), AvError> {
        let begun = attach(|env| self.track.get(env).play().is_ok());
        if !begun {
            return Err(AvError::Failed("the speaker did not start".into()));
        }
        self.shared.change(|state| state.plays = true);
        Ok(())
    }
    pub fn pause(&self) {
        self.shared.change(|state| state.plays = false);
        attach(|env| {
            let _ = self.track.get(env).pause();
        });
    }
}
impl Drop for Speaker {
    fn drop(&mut self) {
        self.shared.change(|state| state.over = true);
        // A write that waits comes back when the track is empty.
        attach(|env| {
            let track = self.track.get(env);
            let _ = track.pause();
            track.flush();
        });
        if let Some(writer) = self.writer.take() {
            let _ = writer.join();
        }
        attach(|env| self.track.get(env).release());
    }
}

unsafe extern "C" {
    fn setpriority(which: i32, who: u32, priority: i32) -> i32;
}
const PRIO_PROCESS: i32 = 0;
/// `Process.THREAD_PRIORITY_URGENT_AUDIO`.
const SOON: i32 = -19;

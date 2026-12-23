//! `AudioRecord` hears, on a thread of its own. The codecs of the device write
//! the films and read the sounds.
use crate::{AudioInput, AvError, FILM_RATE};
use rnkit_android_sdk::{
    PrimitiveArray, Reference,
    android::{
        content::Context,
        media::{
            AudioDeviceInfo, AudioFormat, AudioManager, AudioRecord, MediaRecorder_AudioSource,
        },
    },
    attach,
};
use rust_native::android::with_context;
use std::{
    ffi::{CStr, c_char, c_int, c_void},
    fs::File,
    os::fd::AsRawFd,
    path::{Path, PathBuf},
    ptr::{NonNull, null, null_mut},
    sync::{
        Arc, Mutex, MutexGuard,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

// ----- the microphone

/// Those that people know as a microphone: that of the device, and a headset
/// with a wire, over Bluetooth or over USB.
fn hears(device: &AudioDeviceInfo) -> bool {
    [
        AudioDeviceInfo::TYPE_BUILTIN_MIC,
        AudioDeviceInfo::TYPE_WIRED_HEADSET,
        AudioDeviceInfo::TYPE_BLUETOOTH_SCO,
        AudioDeviceInfo::TYPE_USB_DEVICE,
        AudioDeviceInfo::TYPE_USB_HEADSET,
        AudioDeviceInfo::TYPE_BLE_HEADSET,
    ]
    .contains(&device.get_type())
}
fn devices<T>(context: &Context, read: impl Fn(&AudioDeviceInfo) -> Option<T>) -> Vec<T> {
    let manager = context.get_system_service(Context::AUDIO_SERVICE);
    let manager = manager.and_then(|m| m.as_any().cast::<AudioManager>());
    let all = manager.and_then(|m| m.get_devices(AudioManager::GET_DEVICES_INPUTS));
    let all = all.into_iter().flat_map(|all| all.iter().flatten());
    all.filter(|device| hears(device))
        .filter_map(read)
        .collect()
}
pub(crate) fn inputs() -> Vec<AudioInput> {
    let read = |device: &AudioDeviceInfo| {
        let own = device.get_type() == AudioDeviceInfo::TYPE_BUILTIN_MIC;
        let name = (!own).then(|| device.get_product_name()).flatten();
        let input = AudioInput {
            id: device.get_id().to_string(),
            name: name.map(|name| name.to_string()).unwrap_or_default(),
        };
        Some((!own, input))
    };
    let mut all = with_context(|context| devices(context, read)).unwrap_or_default();
    all.sort_by_key(|(other, _)| *other);
    // A phone has several microphones that work together.
    let mut names = Vec::new();
    let all = all.into_iter().map(|(_, input)| input);
    all.filter(|input| {
        let new = !names.contains(&input.name);
        names.push(input.name.clone());
        new
    })
    .collect()
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|e| e.into_inner())
}
/// Every device has 44,100 samples a second. Lower rates are the mean of some
/// of them, and others are up to the device.
fn full(rate: u32) -> u32 {
    [44_100, 48_000]
        .into_iter()
        .find(|full| full % rate == 0)
        .unwrap_or(rate)
}
/// Makes one sample of so many. What is left over waits for the next piece.
struct Mean {
    of: usize,
    sum: i32,
    count: usize,
}
impl Mean {
    fn add(&mut self, piece: &[i16], to: &mut Vec<i16>) {
        for sample in piece {
            self.sum += i32::from(*sample);
            self.count += 1;
            if self.count == self.of {
                to.push((self.sum / self.of as i32) as i16);
                (self.sum, self.count) = (0, 0);
            }
        }
    }
}

pub(crate) struct Microphone {
    heard: Arc<Mutex<Vec<i16>>>,
    on: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}
impl Microphone {
    pub fn open(input: Option<&str>, rate: u32) -> Result<Self, AvError> {
        let heard = Arc::new(Mutex::new(vec![]));
        let on = Arc::new(AtomicBool::new(true));
        let input = input.and_then(|id| id.parse::<i32>().ok());
        let own = |d: &AudioDeviceInfo| (Some(d.get_id()) == input).then(|| d.global());
        let device = with_context(|context| devices(context, own).pop());
        let device = device.ok_or(AvError::Unsupported)?;
        let (tell, begun) = mpsc::channel();
        let (into, goes) = (heard.clone(), on.clone());
        let listen = move || {
            attach(|env| {
                let full = full(rate);
                let (channels, kind) = (
                    AudioFormat::CHANNEL_IN_MONO,
                    AudioFormat::ENCODING_PCM_16BIT,
                );
                let least = AudioRecord::get_min_buffer_size(env, full as i32, channels, kind);
                // Half a second, so that nothing is lost while the device is busy.
                let room = least.max(full as i32);
                let source = MediaRecorder_AudioSource::MIC;
                let mic = AudioRecord::new(env, source, full as i32, channels, kind, room);
                let mic = mic
                    .ok()
                    .filter(|m| m.get_state() == AudioRecord::STATE_INITIALIZED);
                let Some(mic) = mic else {
                    let _ = tell.send(false);
                    return;
                };
                if let Some(device) = &device {
                    mic.set_preferred_device(device.get(env));
                }
                let fine = mic.start_recording().is_ok()
                    && mic.get_recording_state() == AudioRecord::RECORDSTATE_RECORDING;
                let _ = tell.send(fine);
                let some = PrimitiveArray::<i16>::new(env, 2048);
                let mut piece = [0; 2048];
                let mut mean = Mean {
                    of: (full / rate) as usize,
                    sum: 0,
                    count: 0,
                };
                while fine && goes.load(Ordering::Relaxed) {
                    let n = mic.read_short_array_int_int(some, 0, 2048);
                    if n <= 0 {
                        // Another app may have it now.
                        thread::sleep(Duration::from_millis(20));
                        continue;
                    }
                    let piece = &mut piece[..n as usize];
                    some.read(0, piece);
                    mean.add(piece, &mut lock(&into));
                }
                mic.release();
            });
        };
        let thread = thread::Builder::new()
            .name("rnkit-av".into())
            .spawn(listen)
            .map_err(|e| AvError::Failed(e.to_string()))?;
        let own = Self {
            heard,
            on,
            thread: Some(thread),
        };
        match begun.recv_timeout(Duration::from_secs(3)) {
            Ok(true) => Ok(own),
            _ => Err(AvError::Failed("the microphone did not start".into())),
        }
    }
    pub fn heard(&self) -> usize {
        lock(&self.heard).len()
    }
    pub fn finish(self) -> Vec<i16> {
        std::mem::take(&mut *lock(&self.heard))
    }
}
impl Drop for Microphone {
    fn drop(&mut self) {
        self.on.store(false, Ordering::Relaxed);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

// ----- films

#[repr(C)]
struct AMediaCodec(c_void);
#[repr(C)]
struct AMediaFormat(c_void);
#[repr(C)]
struct AMediaMuxer(c_void);
#[repr(C)]
struct AMediaExtractor(c_void);
/// What a codec gives.
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Info {
    offset: i32,
    size: i32,
    time: i64,
    flags: u32,
}
const SETUP: u32 = 2;
const END: u32 = 4;
const NEW_FORMAT: isize = -2;

#[link(name = "mediandk")]
unsafe extern "C" {
    fn AMediaCodec_createEncoderByType(kind: *const c_char) -> *mut AMediaCodec;
    fn AMediaCodec_createDecoderByType(kind: *const c_char) -> *mut AMediaCodec;
    fn AMediaCodec_delete(codec: *mut AMediaCodec) -> c_int;
    fn AMediaCodec_configure(
        codec: *mut AMediaCodec,
        format: *const AMediaFormat,
        window: *mut c_void,
        crypto: *mut c_void,
        flags: u32,
    ) -> c_int;
    fn AMediaCodec_start(codec: *mut AMediaCodec) -> c_int;
    fn AMediaCodec_stop(codec: *mut AMediaCodec) -> c_int;
    fn AMediaCodec_getInputBuffer(codec: *mut AMediaCodec, at: usize, size: *mut usize) -> *mut u8;
    fn AMediaCodec_getOutputBuffer(codec: *mut AMediaCodec, at: usize, size: *mut usize)
    -> *mut u8;
    fn AMediaCodec_dequeueInputBuffer(codec: *mut AMediaCodec, wait: i64) -> isize;
    fn AMediaCodec_queueInputBuffer(
        codec: *mut AMediaCodec,
        at: usize,
        offset: Offset,
        size: usize,
        time: u64,
        flags: u32,
    ) -> c_int;
    fn AMediaCodec_dequeueOutputBuffer(
        codec: *mut AMediaCodec,
        info: *mut Info,
        wait: i64,
    ) -> isize;
    fn AMediaCodec_getInputFormat(codec: *mut AMediaCodec) -> *mut AMediaFormat;
    fn AMediaCodec_getOutputFormat(codec: *mut AMediaCodec) -> *mut AMediaFormat;
    fn AMediaCodec_releaseOutputBuffer(codec: *mut AMediaCodec, at: usize, show: bool) -> c_int;

    fn AMediaFormat_new() -> *mut AMediaFormat;
    fn AMediaFormat_delete(format: *mut AMediaFormat) -> c_int;
    fn AMediaFormat_getInt32(format: *mut AMediaFormat, name: *const c_char, out: *mut i32)
    -> bool;
    fn AMediaFormat_getString(
        format: *mut AMediaFormat,
        name: *const c_char,
        out: *mut *const c_char,
    ) -> bool;
    fn AMediaFormat_setInt32(format: *mut AMediaFormat, name: *const c_char, value: i32);
    fn AMediaFormat_setString(format: *mut AMediaFormat, name: *const c_char, value: *const c_char);

    fn AMediaMuxer_new(file: c_int, format: c_int) -> *mut AMediaMuxer;
    fn AMediaMuxer_delete(muxer: *mut AMediaMuxer) -> c_int;
    fn AMediaMuxer_addTrack(muxer: *mut AMediaMuxer, format: *const AMediaFormat) -> isize;
    fn AMediaMuxer_start(muxer: *mut AMediaMuxer) -> c_int;
    fn AMediaMuxer_stop(muxer: *mut AMediaMuxer) -> c_int;
    fn AMediaMuxer_writeSampleData(
        muxer: *mut AMediaMuxer,
        track: usize,
        data: *const u8,
        info: *const Info,
    ) -> c_int;

    fn AMediaExtractor_new() -> *mut AMediaExtractor;
    fn AMediaExtractor_delete(from: *mut AMediaExtractor) -> c_int;
    fn AMediaExtractor_setDataSourceFd(
        from: *mut AMediaExtractor,
        file: c_int,
        offset: i64,
        length: i64,
    ) -> c_int;
    fn AMediaExtractor_getTrackCount(from: *mut AMediaExtractor) -> usize;
    fn AMediaExtractor_getTrackFormat(from: *mut AMediaExtractor, at: usize) -> *mut AMediaFormat;
    fn AMediaExtractor_selectTrack(from: *mut AMediaExtractor, at: usize) -> c_int;
    fn AMediaExtractor_readSampleData(
        from: *mut AMediaExtractor,
        to: *mut u8,
        room: usize,
    ) -> isize;
    fn AMediaExtractor_advance(from: *mut AMediaExtractor) -> bool;
    fn AMediaExtractor_getSampleTime(from: *mut AMediaExtractor) -> i64;
}
/// `off_t`, which is as long as a pointer there.
type Offset = isize;
fn lost() -> AvError {
    AvError::Failed("the film could not be written".into())
}

struct Format(NonNull<AMediaFormat>);
impl Format {
    fn new(words: &[(&CStr, &CStr)], numbers: &[(&CStr, i32)]) -> Option<Self> {
        // SAFETY: The names and words are kept by the format itself.
        unsafe {
            let format = NonNull::new(AMediaFormat_new())?;
            for (name, value) in words {
                AMediaFormat_setString(format.as_ptr(), name.as_ptr(), value.as_ptr())
            }
            for (name, value) in numbers {
                AMediaFormat_setInt32(format.as_ptr(), name.as_ptr(), *value)
            }
            Some(Self(format))
        }
    }
    fn number(&self, name: &CStr) -> Option<i32> {
        let mut out = 0;
        // SAFETY: It only asks.
        unsafe { AMediaFormat_getInt32(self.0.as_ptr(), name.as_ptr(), &mut out) }.then_some(out)
    }
    fn kind(&self) -> Option<&CStr> {
        let mut out = null();
        // SAFETY: The words live as long as the format.
        unsafe {
            AMediaFormat_getString(self.0.as_ptr(), c"mime".as_ptr(), &mut out)
                .then(|| CStr::from_ptr(out))
        }
    }
}
impl Drop for Format {
    fn drop(&mut self) {
        // SAFETY: Nothing else holds it.
        unsafe { AMediaFormat_delete(self.0.as_ptr()) };
    }
}

/// An encoder or a decoder that runs.
struct Codec {
    it: NonNull<AMediaCodec>,
    /// A place for more that it gave already.
    room: Option<usize>,
}
impl Codec {
    fn new(kind: &CStr, format: &Format, encodes: bool) -> Option<Self> {
        // SAFETY: It is deleted when any step fails.
        unsafe {
            let it = if encodes {
                AMediaCodec_createEncoderByType(kind.as_ptr())
            } else {
                AMediaCodec_createDecoderByType(kind.as_ptr())
            };
            let codec = Self {
                it: NonNull::new(it)?,
                room: None,
            };
            let format = format.0.as_ptr();
            let ready = AMediaCodec_configure(it, format, null_mut(), null_mut(), encodes.into());
            (ready == 0 && AMediaCodec_start(it) == 0).then_some(codec)
        }
    }
    fn input(&self) -> Option<Format> {
        // SAFETY: The format is ours.
        NonNull::new(unsafe { AMediaCodec_getInputFormat(self.it.as_ptr()) }).map(Format)
    }
    fn output(&self) -> Option<Format> {
        // SAFETY: The format is ours.
        NonNull::new(unsafe { AMediaCodec_getOutputFormat(self.it.as_ptr()) }).map(Format)
    }
    /// Whether it takes more, after so long at most.
    fn takes(&mut self, wait: Duration) -> bool {
        if self.room.is_none() {
            // SAFETY: It only asks for a place.
            let at = unsafe {
                AMediaCodec_dequeueInputBuffer(self.it.as_ptr(), wait.as_micros() as i64)
            };
            self.room = usize::try_from(at).ok();
        }
        self.room.is_some()
    }
    /// Fills the place it gave. The filler tells how many bytes it wrote.
    fn give(
        &mut self,
        time: i64,
        flags: u32,
        fill: impl FnOnce(&mut [u8]) -> Option<usize>,
    ) -> Option<()> {
        let at = self.room.take()?;
        let codec = self.it.as_ptr();
        // SAFETY: The place is ours until it is queued, and as long as it says.
        unsafe {
            let mut size = 0;
            let to = AMediaCodec_getInputBuffer(codec, at, &mut size);
            let to = std::slice::from_raw_parts_mut(NonNull::new(to)?.as_ptr(), size);
            let size = fill(to)?;
            (AMediaCodec_queueInputBuffer(codec, at, 0, size, time as u64, flags) == 0)
                .then_some(())
        }
    }
    /// The next thing that is done, after so long at most.
    fn take<T>(&self, wait: Duration, with: impl FnOnce(&[u8], Info) -> T) -> Given<T> {
        let codec = self.it.as_ptr();
        let mut info = Info::default();
        // SAFETY: The bytes are read before they are given back.
        unsafe {
            let at = AMediaCodec_dequeueOutputBuffer(codec, &mut info, wait.as_micros() as i64);
            let Ok(at) = usize::try_from(at) else {
                return if at == NEW_FORMAT {
                    Given::Format
                } else {
                    Given::Nothing
                };
            };
            let mut size = 0;
            let from = AMediaCodec_getOutputBuffer(codec, at, &mut size);
            let part = info.offset.max(0) as usize..;
            let bytes = if from.is_null() {
                &[]
            } else {
                std::slice::from_raw_parts(from, size)
            };
            let bytes = bytes.get(part).unwrap_or_default();
            let bytes = &bytes[..bytes.len().min(info.size.max(0) as usize)];
            let out = with(bytes, info);
            AMediaCodec_releaseOutputBuffer(codec, at, false);
            Given::Some(out)
        }
    }
}
enum Given<T> {
    Some(T),
    Format,
    Nothing,
}
impl Drop for Codec {
    fn drop(&mut self) {
        // SAFETY: Nothing uses it after this.
        unsafe {
            AMediaCodec_stop(self.it.as_ptr());
            AMediaCodec_delete(self.it.as_ptr());
        }
    }
}

/// Where the planes of a picture are in the memory of the encoder.
#[derive(Clone, Copy)]
struct Planes {
    row: usize,
    lines: usize,
    /// Both colors are in one plane, one after the other.
    mixed: bool,
}
/// Colors of films for screens, as BT.709 has them.
fn planes(rgba: &[u8], [w, h]: [usize; 2], to: &mut [u8], p: Planes) -> Option<usize> {
    let half = if p.mixed { p.row } else { p.row / 2 };
    let first = p.row * p.lines;
    let other = first + half * (p.lines / 2);
    let total = p.row * p.lines * 3 / 2;
    if to.len() < first + half * (h / 2 - 1) + w.min(half) || rgba.len() < w * h * 4 {
        return None;
    }
    for (y, line) in rgba.chunks_exact(w * 4).enumerate().take(h) {
        for (out, c) in to[y * p.row..][..w].iter_mut().zip(line.as_chunks::<4>().0) {
            let [r, g, b, _] = c.map(i32::from);
            *out = ((47 * r + 157 * g + 16 * b + 128 >> 8) + 16) as u8;
        }
    }
    for y in 0..h / 2 {
        let two = &rgba[y * 2 * w * 4..][..w * 8];
        let (a, b) = two.split_at(w * 4);
        for x in 0..w / 2 {
            let sum = |c: usize| {
                let at = x * 8 + c;
                [a[at], a[at + 4], b[at], b[at + 4]]
                    .map(i32::from)
                    .iter()
                    .sum::<i32>()
            };
            let [r, g, b] = [sum(0), sum(1), sum(2)];
            let u = ((-26 * r - 87 * g + 112 * b + 512 >> 10) + 128).clamp(0, 255) as u8;
            let v = ((112 * r - 102 * g - 10 * b + 512 >> 10) + 128).clamp(0, 255) as u8;
            let (u_at, v_at) = if p.mixed {
                let at = first + y * half + x * 2;
                (at, at + 1)
            } else {
                (first + y * half + x, other + y * half + x)
            };
            *to.get_mut(u_at)? = u;
            *to.get_mut(v_at)? = v;
        }
    }
    Some(total.min(to.len()))
}

struct Track {
    codec: Codec,
    /// Its number in the file, when that is known.
    at: Option<usize>,
    over: bool,
}
pub(crate) struct Writer {
    video: Track,
    audio: Track,
    muxer: NonNull<AMediaMuxer>,
    started: bool,
    /// What was done before both tracks were known.
    early: Vec<(bool, Vec<u8>, Info)>,
    planes: Planes,
    size: [usize; 2],
    path: PathBuf,
    /// How many samples there are so far.
    heard: u64,
    done: bool,
    _file: File,
}
const NOW: Duration = Duration::ZERO;
const SOON: Duration = Duration::from_millis(10);
impl Writer {
    pub fn new(path: &Path, [w, h]: [u32; 2], fps: u32) -> Result<Self, AvError> {
        let bits = (f64::from(w * h) * f64::from(fps) * 0.12).round() as i32;
        let encoder = |colors: i32| {
            let format = Format::new(
                &[(c"mime", c"video/avc")],
                &[
                    (c"width", w as i32),
                    (c"height", h as i32),
                    (c"frame-rate", fps as i32),
                    (c"bitrate", bits),
                    (c"i-frame-interval", 2),
                    (c"color-format", colors),
                    (c"color-standard", 1),
                    (c"color-range", 2),
                    (c"color-transfer", 3),
                ],
            )?;
            Codec::new(c"video/avc", &format, true)
        };
        // Both colors in one plane, or each in its own.
        let made = [21, 19].into_iter().find_map(|c| Some((encoder(c)?, c)));
        let (video, colors) = made.ok_or(AvError::Unsupported)?;
        let format = Format::new(
            &[(c"mime", c"audio/mp4a-latm")],
            &[
                (c"sample-rate", FILM_RATE as i32),
                (c"channel-count", 2),
                (c"bitrate", 128_000),
                (c"aac-profile", 2),
                (c"max-input-size", 16_384),
            ],
        );
        let audio = format.and_then(|f| Codec::new(c"audio/mp4a-latm", &f, true));
        let audio = audio.ok_or_else(lost)?;
        let input = video.input();
        let has = |name: &CStr, least: u32| {
            let value = input.as_ref().and_then(|f| f.number(name));
            value.unwrap_or(0).max(least as i32) as usize
        };
        let kind = input.as_ref().and_then(|f| f.number(c"color-format"));
        let planes = Planes {
            row: has(c"stride", w),
            lines: has(c"slice-height", h),
            mixed: kind.filter(|k| [19, 21].contains(k)).unwrap_or(colors) == 21,
        };
        let file = File::options()
            .read(true)
            .write(true)
            .create(true)
            .truncate(true)
            .open(path)
            .map_err(|e| AvError::Failed(e.to_string()))?;
        // SAFETY: The file stays open as long as the muxer lives.
        let muxer =
            NonNull::new(unsafe { AMediaMuxer_new(file.as_raw_fd(), 0) }).ok_or_else(lost)?;
        let track = |codec| Track {
            codec,
            at: None,
            over: false,
        };
        Ok(Self {
            video: track(video),
            audio: track(audio),
            muxer,
            started: false,
            early: vec![],
            planes,
            size: [w as usize, h as usize],
            path: path.into(),
            heard: 0,
            done: false,
            _file: file,
        })
    }
    fn put(&self, sound: bool, bytes: &[u8], info: &Info) -> Result<(), AvError> {
        let track = if sound { &self.audio } else { &self.video };
        let info = Info { offset: 0, ..*info };
        // SAFETY: The bytes are as many as the info says.
        let bad = unsafe {
            let track = track.at.ok_or_else(lost)?;
            AMediaMuxer_writeSampleData(self.muxer.as_ptr(), track, bytes.as_ptr(), &info)
        };
        if bad == 0 { Ok(()) } else { Err(lost()) }
    }
    /// Writes what the encoders have done.
    fn drain(&mut self, sound: bool, wait: Duration) -> Result<(), AvError> {
        loop {
            let track = if sound { &self.audio } else { &self.video };
            if track.over {
                return Ok(());
            }
            match track.codec.take(wait, |bytes, info| (bytes.to_vec(), info)) {
                Given::Nothing => return Ok(()),
                Given::Format => {
                    let format = track.codec.output().ok_or_else(lost)?;
                    // SAFETY: The muxer has not started, since it waits for this.
                    let at =
                        unsafe { AMediaMuxer_addTrack(self.muxer.as_ptr(), format.0.as_ptr()) };
                    let at = usize::try_from(at).map_err(|_| lost())?;
                    let track = if sound {
                        &mut self.audio
                    } else {
                        &mut self.video
                    };
                    track.at.get_or_insert(at);
                    if self.video.at.is_some() && self.audio.at.is_some() && !self.started {
                        // SAFETY: Both tracks are there.
                        if unsafe { AMediaMuxer_start(self.muxer.as_ptr()) } != 0 {
                            return Err(lost());
                        }
                        self.started = true;
                        for (sound, bytes, info) in std::mem::take(&mut self.early) {
                            self.put(sound, &bytes, &info)?
                        }
                    }
                }
                Given::Some((bytes, info)) => {
                    if !bytes.is_empty() && info.flags & SETUP == 0 {
                        if self.started {
                            self.put(sound, &bytes, &info)?
                        } else {
                            self.early.push((sound, bytes, info))
                        }
                    }
                    if info.flags & END != 0 {
                        let track = if sound {
                            &mut self.audio
                        } else {
                            &mut self.video
                        };
                        track.over = true;
                    }
                }
            }
        }
    }
    /// Whether it takes more now, of sounds or of pictures.
    pub fn takes(&mut self, sound: bool) -> Result<bool, AvError> {
        self.drain(false, NOW)?;
        self.drain(true, NOW)?;
        let track = if sound {
            &mut self.audio
        } else {
            &mut self.video
        };
        Ok(track.codec.takes(NOW))
    }
    fn wait(&mut self, sound: bool) -> Result<(), AvError> {
        let since = Instant::now();
        while !self.takes(sound)? {
            if since.elapsed() > Duration::from_secs(20) {
                return Err(lost());
            }
            std::thread::sleep(Duration::from_millis(2));
        }
        Ok(())
    }
    pub fn picture(&mut self, rgba: &[u8], at: f64) -> Result<(), AvError> {
        self.wait(false)?;
        let (size, layout) = (self.size, self.planes);
        let fill = |to: &mut [u8]| planes(rgba, size, to, layout);
        let given = self.video.codec.give(micros(at), 0, fill);
        given.ok_or_else(lost)
    }
    pub fn sound(&mut self, pcm: &[i16]) -> Result<(), AvError> {
        let mut done = 0;
        while done < pcm.len() {
            self.wait(true)?;
            let at = (self.heard + done as u64 / 2) * 1_000_000 / u64::from(FILM_RATE);
            let rest = &pcm[done..];
            let mut some = 0;
            let given = self.audio.codec.give(at as i64, 0, |to| {
                some = rest.len().min(to.len() / 4 * 2);
                for (out, v) in to.as_chunks_mut::<2>().0.iter_mut().zip(&rest[..some]) {
                    *out = v.to_le_bytes()
                }
                Some(some * 2)
            });
            given.filter(|_| some > 0).ok_or_else(lost)?;
            done += some;
        }
        self.heard += pcm.len() as u64 / 2;
        Ok(())
    }
    pub fn end_pictures(&mut self) {
        if self.wait(false).is_ok() {
            self.video.codec.give(0, END, |_| Some(0));
        }
    }
    pub fn finish(mut self, end: f64) -> Result<(), AvError> {
        self.wait(true)?;
        self.audio.codec.give(micros(end), END, |_| Some(0));
        let since = Instant::now();
        while !(self.video.over && self.audio.over) {
            self.drain(false, SOON)?;
            self.drain(true, SOON)?;
            if since.elapsed() > Duration::from_secs(60) {
                return Err(lost());
            }
        }
        if !self.started {
            return Err(lost());
        }
        // It says how long the last picture is seen.
        let last = Info {
            time: micros(end),
            flags: END,
            ..Default::default()
        };
        self.put(false, &[], &last)?;
        // SAFETY: Nothing is written after this.
        self.done = unsafe { AMediaMuxer_stop(self.muxer.as_ptr()) } == 0;
        if self.done { Ok(()) } else { Err(lost()) }
    }
}
fn micros(seconds: f64) -> i64 {
    (seconds * 1e6).round() as i64
}
impl Drop for Writer {
    fn drop(&mut self) {
        // SAFETY: Nothing uses it after this.
        unsafe { AMediaMuxer_delete(self.muxer.as_ptr()) };
        if !self.done {
            let _ = std::fs::remove_file(&self.path);
        }
    }
}

struct Reader(NonNull<AMediaExtractor>);
impl Drop for Reader {
    fn drop(&mut self) {
        // SAFETY: Nothing uses it after this.
        unsafe { AMediaExtractor_delete(self.0.as_ptr()) };
    }
}
pub(crate) fn decode(path: &Path) -> Option<Vec<i16>> {
    let file = File::open(path).ok()?;
    let length = file.metadata().ok()?.len() as i64;
    // SAFETY: The file is open until the reader is gone.
    let reader = unsafe {
        let reader = Reader(NonNull::new(AMediaExtractor_new())?);
        let bad = AMediaExtractor_setDataSourceFd(reader.0.as_ptr(), file.as_raw_fd(), 0, length);
        (bad == 0).then_some(reader)?
    };
    let from = reader.0.as_ptr();
    // SAFETY: Each format is ours.
    let tracks = (0..unsafe { AMediaExtractor_getTrackCount(from) }).filter_map(|n| unsafe {
        let format = Format(NonNull::new(AMediaExtractor_getTrackFormat(from, n))?);
        let kind = format.kind()?.to_owned();
        kind.to_bytes()
            .starts_with(b"audio/")
            .then_some((n, format, kind))
    });
    let (track, format, kind) = { tracks }.next()?;
    // SAFETY: The track is one of them.
    unsafe { AMediaExtractor_selectTrack(from, track) };
    let mut codec = Codec::new(&kind, &format, false)?;
    let mut sound = Sound::of(&format);
    let mut raw: Vec<f32> = vec![];
    let (mut read, mut since) = (false, Instant::now());
    loop {
        if !read && codec.takes(NOW) {
            // SAFETY: It only asks.
            let time = unsafe { AMediaExtractor_getSampleTime(from) };
            read = time < 0;
            let flags = if read { END } else { 0 };
            codec.give(time.max(0), flags, |to| unsafe {
                if read {
                    return Some(0);
                }
                // It writes no more than there is room for.
                let size = AMediaExtractor_readSampleData(from, to.as_mut_ptr(), to.len());
                AMediaExtractor_advance(from);
                Some(usize::try_from(size).unwrap_or(0))
            })?;
            since = Instant::now();
        }
        let wait = if read { SOON } else { Duration::from_millis(1) };
        match codec.take(wait, |bytes, info| {
            sound.add(bytes, &mut raw);
            info.flags & END != 0
        }) {
            Given::Some(true) => break,
            Given::Some(false) => since = Instant::now(),
            Given::Format => sound = Sound::of(&codec.output()?),
            Given::Nothing if since.elapsed() > Duration::from_secs(5) => break,
            Given::Nothing => {}
        }
    }
    (!raw.is_empty()).then(|| sound.even(&raw))
}
/// What the samples of a decoder are.
struct Sound {
    rate: u32,
    ears: usize,
    float: bool,
}
impl Sound {
    fn of(format: &Format) -> Self {
        let of = |name: &CStr| format.number(name).filter(|v| *v > 0);
        Self {
            rate: of(c"sample-rate").map_or(FILM_RATE, |v| v as u32),
            ears: of(c"channel-count").map_or(2, |v| v as usize),
            float: of(c"pcm-encoding") == Some(4),
        }
    }
    /// Keeps the first two channels, or one for both ears.
    fn add(&self, bytes: &[u8], to: &mut Vec<f32>) {
        let mut put = |all: &mut dyn Iterator<Item = f32>| {
            let all: Vec<f32> = all.collect();
            for one in all.chunks_exact(self.ears) {
                to.extend([one[0], one[1.min(self.ears - 1)]])
            }
        };
        if self.float {
            let all = bytes.as_chunks::<4>().0.iter();
            put(&mut all.map(|b| f32::from_le_bytes(*b) * 32_767.))
        } else {
            let all = bytes.as_chunks::<2>().0.iter();
            put(&mut all.map(|b| f32::from(i16::from_le_bytes(*b))))
        }
    }
    /// As many samples a second as a film has.
    fn even(&self, raw: &[f32]) -> Vec<i16> {
        let long = raw.len() / 2;
        let count = (long as u64 * u64::from(FILM_RATE) / u64::from(self.rate)) as usize;
        let step = f64::from(self.rate) / f64::from(FILM_RATE);
        let mut out = Vec::with_capacity(count * 2);
        for n in 0..count {
            let at = n as f64 * step;
            let (low, part) = (at as usize, at.fract() as f32);
            let high = (low + 1).min(long - 1);
            for ear in 0..2 {
                let (a, b) = (raw[low * 2 + ear], raw[high * 2 + ear]);
                out.push((a + (b - a) * part) as i16)
            }
        }
        out
    }
}

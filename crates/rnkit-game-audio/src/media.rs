//! Decode runs only on a loading thread. Streaming owns a bounded PCM ring.
//! The output callback is the sole consumer and never waits for new frames.
use super::Stereo;
use crossbeam_queue::ArrayQueue;
use std::{
    fs::File,
    io::{self, Cursor, Read, Seek, SeekFrom},
    path::Path,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread::{self, JoinHandle},
    time::Duration,
};
use symphonia::core::{
    formats::{TrackType, probe::Hint},
    io::MediaSourceStream,
};

fn bad(msg: impl std::fmt::Display) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, msg.to_string())
}
fn check_rate(rate: u32) -> io::Result<()> {
    if !(8000..=192000).contains(&rate) {
        Err(bad("sample rate must be between 8 and 192 kHz"))
    } else {
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MediaInfo {
    pub rate: u32,
    pub channels: u32,
    pub frames: u64,
}
fn decode(
    bytes: &[u8],
    frames: u64,
    accept: impl FnMut(MediaInfo, &[Stereo]) -> io::Result<bool>,
) -> io::Result<MediaInfo> {
    check_container(&mut Cursor::new(bytes), bytes.len() as u64)?;
    let mss = MediaSourceStream::new(Box::new(Cursor::new(bytes)), Default::default());
    decode_stream(mss, frames, accept)
}
fn decode_stream(
    mss: MediaSourceStream<'_>,
    frames: u64,
    mut accept: impl FnMut(MediaInfo, &[Stereo]) -> io::Result<bool>,
) -> io::Result<MediaInfo> {
    let mut reader = symphonia::default::get_probe()
        .probe(&Hint::new(), mss, Default::default(), Default::default())
        .map_err(bad)?;
    let track = reader
        .default_track(TrackType::Audio)
        .ok_or_else(|| bad("no audio track"))?;
    let params = track
        .codec_params
        .as_ref()
        .and_then(|p| p.audio())
        .ok_or_else(|| bad("missing audio parameters"))?;
    let rate = params
        .sample_rate
        .ok_or_else(|| bad("missing sample rate"))?;
    check_rate(rate)?;
    let count = params
        .channels
        .as_ref()
        .map(|c| c.count())
        .ok_or_else(|| bad("missing channel count"))?;
    if !(1..=2).contains(&count) {
        return Err(bad("only mono and stereo are supported"));
    }
    let mut info = MediaInfo {
        rate,
        channels: count as u32,
        frames: 0,
    };
    let mut decoder = symphonia::default::get_codecs()
        .make_audio_decoder(params, &Default::default())
        .map_err(bad)?;
    let id = track.id;
    let mut tmp = Vec::new();
    let mut out = Vec::new();
    while let Some(packet) = reader.next_packet().map_err(bad)? {
        if packet.track_id != id {
            continue;
        }
        let audio = decoder.decode(&packet).map_err(bad)?;
        if audio.spec().rate() != rate || audio.spec().channels().count() != count {
            return Err(bad("stream format changed mid-track"));
        }
        let n = audio.frames();
        if n == 0 {
            continue;
        }
        if n > 262144 || frames - info.frames < n as u64 {
            return Err(bad("decoded frame budget exceeded"));
        }
        info.frames += n as u64;
        tmp.resize(audio.samples_interleaved(), 0.0f32);
        audio.copy_to_slice_interleaved(&mut tmp);
        out.clear();
        for ch in tmp.chunks_exact(count) {
            let s = [ch[0], ch[count - 1]];
            if !s[0].is_finite() || !s[1].is_finite() {
                return Err(bad("non-finite PCM data"));
            }
            out.push(s);
        }
        if !accept(info, &out)? {
            break;
        }
    }
    if info.frames == 0 {
        return Err(bad("no audio frames"));
    }
    Ok(info)
}
// Validate the container without allocating according to the source length.
// Ogg pages are checked once on the loading thread, skipping packet bodies.
fn check_container(source: &mut (impl Read + Seek), len: u64) -> io::Result<()> {
    let mut header = [0; 27];
    source
        .read_exact(&mut header[..12])
        .map_err(|_| bad("truncated audio header"))?;
    if header.starts_with(b"RIFF") {
        let size = u32::from_le_bytes(header[4..8].try_into().unwrap());
        if &header[8..12] != b"WAVE" || u64::from(size) + 8 > len {
            return Err(bad("truncated WAV file"));
        }
        return Ok(());
    }
    if !header.starts_with(b"OggS") {
        return Err(bad("expected a WAV or Ogg Vorbis file"));
    }
    let mut serial = None;
    let mut ended = false;
    let mut seq = 0u32;
    let mut offset = 0u64;
    let mut segments = [0; 255];
    while offset < len {
        source.seek(SeekFrom::Start(offset))?;
        source
            .read_exact(&mut header)
            .map_err(|_| bad("invalid Ogg page"))?;
        if ended || &header[..5] != b"OggS\x00" {
            return Err(bad("invalid Ogg page"));
        }
        let id = u32::from_le_bytes(header[14..18].try_into().unwrap());
        if *serial.get_or_insert(id) != id
            || u32::from_le_bytes(header[18..22].try_into().unwrap()) != seq
        {
            return Err(bad("expected contiguous pages from a single Ogg stream"));
        }
        let table = &mut segments[..header[26] as usize];
        source
            .read_exact(table)
            .map_err(|_| bad("missing Ogg segment table"))?;
        let extent = 27 + table.len() as u64 + table.iter().map(|n| u64::from(*n)).sum::<u64>();
        if extent > len - offset {
            return Err(bad("truncated Ogg data"));
        }
        offset += extent;
        ended = header[5] & 4 != 0;
        seq = seq.wrapping_add(1);
    }
    if !ended {
        return Err(bad("missing Ogg end marker"));
    }
    Ok(())
}
/// Decode the complete file with bounded temporary storage. Use this for
/// authoring tools, not in the render or audio callback.
pub fn validate(data: &[u8], max_frames: u64) -> io::Result<MediaInfo> {
    decode(data, max_frames, |_, _| Ok(true))
}

/// Immutable PCM. Cloning shares the samples, never a playback cursor or a
/// mixer. Keep one prepared clip on the application side for repeated mounts.
#[derive(Clone)]
pub struct Clip {
    pub(crate) rate: u32,
    // Wrapping the Vec preserves its allocation when adopting caller-owned
    // PCM. Arc<[Stereo]>::from would copy the entire buffer on conversion.
    pub(crate) pcm: Arc<Vec<Stereo>>,
}
impl Clip {
    pub fn from_pcm(rate: u32, mut pcm: Vec<Stereo>) -> io::Result<Self> {
        check_rate(rate)?;
        if pcm.is_empty() || pcm.iter().flatten().any(|s| !s.is_finite()) {
            return Err(bad("invalid or empty PCM"));
        }
        pcm.shrink_to_fit();
        Ok(Self {
            rate,
            pcm: Arc::new(pcm),
        })
    }
    /// The limit is on stereo frames after decoding, including mono inputs.
    pub fn decode(data: &[u8], max_frames: usize) -> io::Result<Self> {
        let mut pcm = Vec::new();
        let info = decode(data, max_frames as u64, |_, frames| {
            pcm.extend_from_slice(frames);
            Ok(true)
        })?;
        Self::from_pcm(info.rate, pcm)
    }
    pub fn rate(&self) -> u32 {
        self.rate
    }
    pub fn frames(&self) -> usize {
        self.pcm.len()
    }
    pub fn bytes(&self) -> usize {
        std::mem::size_of_val(self.pcm.as_slice())
    }
}

struct Buffer {
    pcm: ArrayQueue<Stereo>,
    quit: AtomicBool,
    failed: AtomicBool,
}
/// A looping track has a single playback cursor. It streams from the
/// compressed source. A pause keeps the buffered tail and position intact.
pub struct Track {
    pub(crate) rate: u32,
    inner: Arc<Buffer>,
    worker: Option<JoinHandle<()>>,
}
enum Encoded<T> {
    Memory(T),
    File { source: File, len: u64 },
}
impl<T: AsRef<[u8]>> Encoded<T> {
    fn stream(&mut self) -> io::Result<MediaSourceStream<'_>> {
        Ok(match self {
            Self::Memory(bytes) => {
                MediaSourceStream::new(Box::new(Cursor::new((*bytes).as_ref())), Default::default())
            }
            Self::File { source, len } => {
                if source.metadata()?.len() != *len {
                    return Err(bad("audio file length changed while streaming"));
                }
                source.rewind()?;
                // The worker has exclusive access. A clone shares the open
                // file description, so renaming the file cannot swap tracks.
                MediaSourceStream::new(Box::new(source.try_clone()?), Default::default())
            }
        })
    }
}
impl Track {
    /// Loop an already-loaded asset. The caller supplies the compressed bytes.
    pub fn looping(bytes: impl AsRef<[u8]> + Send + 'static, capacity: usize) -> io::Result<Self> {
        let data = bytes.as_ref();
        check_container(&mut Cursor::new(data), data.len() as u64)?;
        Self::start(Encoded::Memory(bytes), capacity)
    }
    /// Stream from an ordinary local file. Only a bounded PCM ring and decoder
    /// buffers reside in memory. Prepare it on the asset loading thread.
    pub fn looping_file(path: impl AsRef<Path>, capacity: usize) -> io::Result<Self> {
        let path = path.as_ref();
        if !path.metadata()?.is_file() {
            return Err(bad("expected a regular audio file"));
        }
        let mut source = File::open(path)?;
        let len = source.metadata()?.len();
        check_container(&mut source, len)?;
        Self::start(Encoded::<Vec<u8>>::File { source, len }, capacity)
    }
    fn start<T: AsRef<[u8]> + Send + 'static>(
        mut input: Encoded<T>,
        capacity: usize,
    ) -> io::Result<Self> {
        if !(1024..=384000).contains(&capacity) {
            return Err(bad("stream buffer must be 1024 to 384000 frames"));
        }
        let header = decode_stream(input.stream()?, u64::MAX, |_, _| Ok(false))?;
        let rest = Duration::from_micros(
            (capacity as u64 * 1_000_000 / (header.rate as u64 * 16)).clamp(250, 24_000),
        );
        let inner = Arc::new(Buffer {
            pcm: ArrayQueue::new(capacity),
            quit: AtomicBool::new(false),
            failed: AtomicBool::new(false),
        });
        let tx = inner.clone();
        let worker = thread::Builder::new()
            .name("rnkit-audio-decode".into())
            .spawn(move || {
                while !tx.quit.load(Ordering::Acquire) {
                    let result = input.stream().and_then(|mss| {
                        decode_stream(mss, u64::MAX, |info, block| {
                            if info.rate != header.rate || info.channels != header.channels {
                                return Err(bad("stream format changed between loops"));
                            }
                            for &frame in block {
                                while tx.pcm.push(frame).is_err() {
                                    if tx.quit.load(Ordering::Acquire) {
                                        return Ok(false);
                                    }
                                    thread::park_timeout(rest);
                                }
                            }
                            Ok(!tx.quit.load(Ordering::Acquire))
                        })
                    });
                    if result.is_err() {
                        tx.failed.store(true, Ordering::Release);
                        return;
                    }
                }
            })?;
        Ok(Self {
            rate: header.rate,
            inner,
            worker: Some(worker),
        })
    }
    pub fn rate(&self) -> u32 {
        self.rate
    }
    pub fn buffered(&self) -> usize {
        self.inner.pcm.len()
    }
    pub fn failed(&self) -> bool {
        self.inner.failed.load(Ordering::Acquire)
    }
    pub(crate) fn take(&self) -> Option<Stereo> {
        self.inner.pcm.pop()
    }
}
impl Drop for Track {
    fn drop(&mut self) {
        self.inner.quit.store(true, Ordering::Release);
        if let Some(worker) = self.worker.take() {
            worker.thread().unpark();
            let _ = worker.join();
        }
    }
}

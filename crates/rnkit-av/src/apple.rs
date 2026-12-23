//! AVAudioRecorder writes a file with plain samples. AVFoundation writes the
//! films and reads the sounds.
use crate::{AudioInput, AvError, FILM_RATE};
use objc2::{
    AnyThread,
    rc::{Retained, autoreleasepool},
    runtime::AnyObject,
};
use objc2_av_foundation::*;
use objc2_avf_audio::*;
use objc2_core_audio_types::{
    AudioStreamBasicDescription, kAudioFormatFlagIsPacked, kAudioFormatFlagIsSignedInteger,
    kAudioFormatLinearPCM, kAudioFormatMPEG4AAC,
};
use objc2_core_foundation::CFRetained;
use objc2_core_media::*;
use objc2_core_video::*;
use objc2_foundation::{NSDictionary, NSError, NSNumber, NSString, NSURL};
use std::{
    path::{Path, PathBuf},
    ptr::{NonNull, null, null_mut},
    sync::atomic::{AtomicU32, Ordering},
};

// ----- the microphone

/// What the audio session was for before the microphone. macOS has none.
#[cfg(target_os = "ios")]
struct Session {
    kind: Option<Retained<AVAudioSessionCategory>>,
    way: AVAudioSessionCategoryOptions,
}
#[cfg(target_os = "ios")]
impl Session {
    fn shared() -> Retained<AVAudioSession> {
        // SAFETY: Every app has this one.
        unsafe { AVAudioSession::sharedInstance() }
    }
    /// Both ways at once, with sounds from the speaker and not at the ear.
    fn listen() -> Result<Self, AvError> {
        let session = Self::shared();
        // SAFETY: These only say what the app is about to do.
        unsafe {
            let before = Self {
                kind: Some(session.category()),
                way: session.categoryOptions(),
            };
            let kind = AVAudioSessionCategoryPlayAndRecord.ok_or(AvError::Unsupported)?;
            let way = AVAudioSessionCategoryOptions::DefaultToSpeaker
                | AVAudioSessionCategoryOptions::AllowBluetoothHFP;
            session
                .setCategory_withOptions_error(kind, way)
                .map_err(told)?;
            session.setActive_error(true).map_err(told)?;
            Ok(before)
        }
    }
    fn ports() -> Vec<Retained<AVAudioSessionPortDescription>> {
        // SAFETY: It only asks.
        let all = unsafe { Self::shared().availableInputs() };
        all.map(|all| all.to_vec()).unwrap_or_default()
    }
}
#[cfg(target_os = "ios")]
impl Drop for Session {
    fn drop(&mut self) {
        if let Some(kind) = self.kind.take() {
            // SAFETY: Both were in use before.
            let _ = unsafe { Self::shared().setCategory_withOptions_error(&kind, self.way) };
        }
    }
}

#[cfg(target_os = "ios")]
pub(crate) fn inputs() -> Vec<AudioInput> {
    // Headsets are told only to those that are about to record.
    let Ok(_session) = Session::listen() else {
        return Vec::new();
    };
    let ports = Session::ports().into_iter().map(|port| {
        // SAFETY: It only asks.
        let (id, name) = unsafe { (port.UID(), port.portName()) };
        AudioInput {
            id: id.to_string(),
            name: name.to_string(),
        }
    });
    ports.collect()
}
#[cfg(target_os = "macos")]
pub(crate) fn inputs() -> Vec<AudioInput> {
    Vec::new()
}

/// A file among the temporary ones, for as long as it is needed.
struct Temporary(PathBuf);
impl Drop for Temporary {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

pub(crate) struct Microphone {
    recorder: Retained<AVAudioRecorder>,
    rate: u32,
    file: Temporary,
    #[cfg(target_os = "ios")]
    _session: Session,
}
impl Microphone {
    #[cfg_attr(target_os = "macos", allow(unused_variables))]
    pub fn open(input: Option<&str>, rate: u32) -> Result<Self, AvError> {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        #[cfg(target_os = "ios")]
        let session = Session::listen()?;
        // SAFETY: The settings are of the kinds that their keys ask for.
        unsafe {
            #[cfg(target_os = "ios")]
            {
                let mut ports = Session::ports().into_iter();
                let chosen = ports.find(|port| Some(&*port.UID().to_string()) == input);
                let _ = Session::shared().setPreferredInput_error(chosen.as_deref());
            }
            let no = NSNumber::new_bool(false);
            let settings = settings(&[
                (AVFormatIDKey, &whole(kAudioFormatLinearPCM)),
                (AVSampleRateKey, &whole(rate)),
                (AVNumberOfChannelsKey, &whole(1)),
                (AVLinearPCMBitDepthKey, &whole(16)),
                (AVLinearPCMIsFloatKey, &no),
                (AVLinearPCMIsBigEndianKey, &no),
            ]);
            let name = format!(
                "rnkit-heard-{}-{}.wav",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            );
            let file = Temporary(std::env::temp_dir().join(name));
            let url = NSURL::from_file_path(&file.0).ok_or(AvError::Unsupported)?;
            let recorder = AVAudioRecorder::initWithURL_settings_error(
                AVAudioRecorder::alloc(),
                &url,
                &settings,
            )
            .map_err(told)?;
            if !recorder.record() {
                return Err(AvError::Failed("the microphone did not start".into()));
            }
            Ok(Self {
                recorder,
                rate,
                file,
                #[cfg(target_os = "ios")]
                _session: session,
            })
        }
    }
    pub fn heard(&self) -> usize {
        // SAFETY: It is used on the thread that made it.
        unsafe {
            // A call has held it, and is over now.
            if !self.recorder.isRecording() {
                self.recorder.record();
            }
            (self.recorder.currentTime().max(0.) * f64::from(self.rate)) as usize
        }
    }
    pub fn finish(self) -> Vec<i16> {
        // SAFETY: As above. The file is complete after this.
        unsafe { self.recorder.stop() };
        let file = std::fs::read(&self.file.0).ok();
        file.and_then(|file| samples(&file)).unwrap_or_default()
    }
}
impl Drop for Microphone {
    fn drop(&mut self) {
        // SAFETY: As above.
        unsafe { self.recorder.stop() };
    }
}
/// The samples in a WAV file. Other things can stand before them.
fn samples(file: &[u8]) -> Option<Vec<i16>> {
    let mut rest = file.get(12..)?;
    while let Some((head, next)) = rest.split_at_checked(8) {
        let long = u32::from_le_bytes(head[4..].try_into().ok()?) as usize;
        if head.starts_with(b"data") {
            let all = next[..long.min(next.len())].as_chunks::<2>().0;
            return Some(all.iter().map(|v| i16::from_le_bytes(*v)).collect());
        }
        rest = next.get(long + long % 2..)?;
    }
    None
}

// ----- films

type Settings = Retained<NSDictionary<NSString, AnyObject>>;
fn settings(all: &[(Option<&'static NSString>, &AnyObject)]) -> Settings {
    let all = all
        .iter()
        .filter_map(|(key, value)| Some(((*key)?, *value)));
    let (keys, values): (Vec<_>, Vec<_>) = all.unzip();
    NSDictionary::from_slices(&keys, &values)
}
fn whole(v: u32) -> Retained<NSNumber> {
    NSNumber::new_u32(v)
}
pub(crate) fn told(e: Retained<NSError>) -> AvError {
    AvError::Failed(e.localizedDescription().to_string())
}
fn lost() -> AvError {
    AvError::Failed("the film could not be written".into())
}
/// Bytes of a sample for both ears.
const FRAME: u32 = 4;

pub(crate) struct Writer {
    writer: Retained<AVAssetWriter>,
    video: Retained<AVAssetWriterInput>,
    audio: Retained<AVAssetWriterInput>,
    pictures: Retained<AVAssetWriterInputPixelBufferAdaptor>,
    format: CFRetained<CMAudioFormatDescription>,
    size: [usize; 2],
    /// How many samples there are so far.
    heard: i64,
    over: bool,
}
impl Writer {
    pub fn new(path: &Path, [w, h]: [u32; 2], fps: u32) -> Result<Self, AvError> {
        let url = NSURL::from_file_path(path).ok_or_else(lost)?;
        // SAFETY: The settings are of the kinds that their keys ask for, and
        // everything is used on this thread only.
        unsafe {
            let kind = AVFileTypeMPEG4.ok_or_else(lost)?;
            let writer = AVAssetWriter::assetWriterWithURL_fileType_error(&url, kind);
            let writer = writer.map_err(told)?;
            let bits = whole((f64::from(w * h) * f64::from(fps) * 0.12).round() as u32);
            let extra = settings(&[(AVVideoAverageBitRateKey, &bits)]);
            let (wide, high) = (whole(w), whole(h));
            let codec = AVVideoCodecTypeH264.ok_or_else(lost)?;
            let look = settings(&[
                (AVVideoCodecKey, codec),
                (AVVideoWidthKey, &wide),
                (AVVideoHeightKey, &high),
                (AVVideoCompressionPropertiesKey, &extra),
            ]);
            let sound = settings(&[
                (AVFormatIDKey, &whole(kAudioFormatMPEG4AAC)),
                (AVSampleRateKey, &whole(FILM_RATE)),
                (AVNumberOfChannelsKey, &whole(2)),
                (AVEncoderBitRateKey, &whole(128_000)),
            ]);
            let (film, voice) = (
                AVMediaTypeVideo.ok_or_else(lost)?,
                AVMediaTypeAudio.ok_or_else(lost)?,
            );
            for (settings, kind) in [(&look, film), (&sound, voice)] {
                if !writer.canApplyOutputSettings_forMediaType(Some(settings), kind) {
                    return Err(AvError::Unsupported);
                }
            }
            let input = |kind, settings: &Settings| {
                let input = AVAssetWriterInput::initWithMediaType_outputSettings(
                    AVAssetWriterInput::alloc(),
                    kind,
                    Some(settings),
                );
                input.setExpectsMediaDataInRealTime(false);
                writer.addInput(&input);
                input
            };
            let (video, audio) = (input(film, &look), input(voice, &sound));
            let pictures = AVAssetWriterInputPixelBufferAdaptor::assetWriterInputPixelBufferAdaptorWithAssetWriterInput_sourcePixelBufferAttributes(&video, None);
            let mut asbd = AudioStreamBasicDescription {
                mSampleRate: FILM_RATE.into(),
                mFormatID: kAudioFormatLinearPCM,
                mFormatFlags: kAudioFormatFlagIsSignedInteger | kAudioFormatFlagIsPacked,
                mBytesPerPacket: FRAME,
                mFramesPerPacket: 1,
                mBytesPerFrame: FRAME,
                mChannelsPerFrame: 2,
                mBitsPerChannel: 16,
                mReserved: 0,
            };
            let mut format = null();
            CMAudioFormatDescriptionCreate(
                None,
                NonNull::from(&mut asbd),
                0,
                null(),
                0,
                null(),
                None,
                NonNull::from(&mut format),
            );
            let format = NonNull::new(format.cast_mut()).ok_or_else(lost)?;
            let format = CFRetained::from_raw(format);
            if !writer.startWriting() {
                return Err(writer.error().map_or_else(lost, told));
            }
            writer.startSessionAtSourceTime(CMTime::new(0, 600));
            Ok(Self {
                writer,
                video,
                audio,
                pictures,
                format,
                size: [w as usize, h as usize],
                heard: 0,
                over: false,
            })
        }
    }
    fn failed(&self) -> AvError {
        // SAFETY: It only asks.
        unsafe { self.writer.error() }.map_or_else(lost, told)
    }
    /// Whether it takes more now, of sounds or of pictures.
    pub fn takes(&mut self, sound: bool) -> Result<bool, AvError> {
        let input = if sound { &self.audio } else { &self.video };
        // SAFETY: It only asks.
        unsafe {
            if self.writer.status() != AVAssetWriterStatus::Writing {
                return Err(self.failed());
            }
            Ok(input.isReadyForMoreMediaData())
        }
    }
    pub fn end_pictures(&mut self) {
        // SAFETY: No picture is given after this.
        unsafe { self.video.markAsFinished() }
    }
    pub fn picture(&mut self, rgba: &[u8], at: f64) -> Result<(), AvError> {
        let [w, h] = self.size;
        // SAFETY: The buffer is written while it is locked, in lines of its own length.
        autoreleasepool(|_| unsafe {
            let mut buffer = null_mut();
            CVPixelBufferCreate(
                None,
                w,
                h,
                kCVPixelFormatType_32BGRA,
                None,
                NonNull::from(&mut buffer),
            );
            let buffer = CFRetained::from_raw(NonNull::new(buffer).ok_or_else(lost)?);
            CVPixelBufferLockBaseAddress(&buffer, CVPixelBufferLockFlags(0));
            let row = CVPixelBufferGetBytesPerRow(&buffer);
            let to = CVPixelBufferGetBaseAddress(&buffer).cast::<u8>();
            for (y, line) in rgba.chunks_exact(w * 4).enumerate().take(h) {
                let out = std::slice::from_raw_parts_mut(to.add(y * row), w * 4);
                let pairs = out.as_chunks_mut::<4>().0.iter_mut();
                for (out, p) in pairs.zip(line.as_chunks::<4>().0) {
                    *out = [p[2], p[1], p[0], 255];
                }
            }
            CVPixelBufferUnlockBaseAddress(&buffer, CVPixelBufferLockFlags(0));
            let at = CMTime::with_seconds(at, 600 * 100);
            let taken = self
                .pictures
                .appendPixelBuffer_withPresentationTime(&buffer, at);
            if taken { Ok(()) } else { Err(self.failed()) }
        })
    }
    pub fn sound(&mut self, pcm: &[i16]) -> Result<(), AvError> {
        let bytes = size_of_val(pcm);
        // SAFETY: The block has room for all bytes, and the format says what they are.
        autoreleasepool(|_| unsafe {
            let mut block = null_mut();
            CMBlockBuffer::create_with_memory_block(
                None,
                null_mut(),
                bytes,
                None,
                null(),
                0,
                bytes,
                kCMBlockBufferAssureMemoryNowFlag,
                NonNull::from(&mut block),
            );
            let block = CFRetained::from_raw(NonNull::new(block).ok_or_else(lost)?);
            let data = NonNull::from(pcm).cast();
            CMBlockBuffer::replace_data_bytes(data, &block, 0, bytes);
            let mut sample = null_mut();
            CMAudioSampleBufferCreateReadyWithPacketDescriptions(
                None,
                &block,
                &self.format,
                (pcm.len() / 2) as _,
                CMTime::new(self.heard, FILM_RATE as i32),
                null(),
                NonNull::from(&mut sample),
            );
            let sample = CFRetained::from_raw(NonNull::new(sample).ok_or_else(lost)?);
            if !self.audio.appendSampleBuffer(&sample) {
                return Err(self.failed());
            }
            self.heard += (pcm.len() / 2) as i64;
            Ok(())
        })
    }
    pub fn finish(mut self, end: f64) -> Result<(), AvError> {
        self.over = true;
        // SAFETY: Nothing is given after this.
        unsafe {
            self.audio.markAsFinished();
            self.writer
                .endSessionAtSourceTime(CMTime::with_seconds(end, 600 * 100));
            #[expect(deprecated, reason = "this thread has nothing else to do")]
            let written = self.writer.finishWriting();
            if written { Ok(()) } else { Err(self.failed()) }
        }
    }
}
impl Drop for Writer {
    fn drop(&mut self) {
        if !self.over {
            // SAFETY: It removes the file that was begun.
            unsafe { self.writer.cancelWriting() }
        }
    }
}

pub(crate) fn decode(path: &Path) -> Option<Vec<i16>> {
    let url = NSURL::from_file_path(path)?;
    // SAFETY: The settings are of the kinds that their keys ask for.
    autoreleasepool(|_| unsafe {
        let asset = AVURLAsset::URLAssetWithURL_options(&url, None);
        #[expect(deprecated, reason = "this thread has nothing else to do")]
        let tracks = asset.tracksWithMediaType(AVMediaTypeAudio?);
        let track = tracks.firstObject()?;
        let no = NSNumber::new_bool(false);
        let plain = settings(&[
            (AVFormatIDKey, &whole(kAudioFormatLinearPCM)),
            (AVSampleRateKey, &whole(FILM_RATE)),
            (AVNumberOfChannelsKey, &whole(2)),
            (AVLinearPCMBitDepthKey, &whole(16)),
            (AVLinearPCMIsFloatKey, &no),
            (AVLinearPCMIsBigEndianKey, &no),
            (AVLinearPCMIsNonInterleaved, &no),
        ]);
        let reader = AVAssetReader::assetReaderWithAsset_error(&asset).ok()?;
        let output = AVAssetReaderTrackOutput::assetReaderTrackOutputWithTrack_outputSettings(
            &track,
            Some(&plain),
        );
        reader.addOutput(&output);
        if !reader.startReading() {
            return None;
        }
        let mut out: Vec<i16> = vec![];
        while let Some(sample) = output.copyNextSampleBuffer() {
            let Some(block) = sample.data_buffer() else {
                continue;
            };
            let more = block.data_length() / 2;
            let from = out.len();
            out.resize(from + more, 0);
            let to = NonNull::new(out[from..].as_mut_ptr())?.cast();
            block.copy_data_bytes(0, more * 2, to);
        }
        (reader.status() == AVAssetReaderStatus::Completed && !out.is_empty()).then_some(out)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn samples_stand_behind_other_parts_of_the_file() {
        let mut file = b"RIFF....WAVE".to_vec();
        file.extend(b"odd ");
        file.extend(3_u32.to_le_bytes());
        file.extend([9; 4]);
        file.extend(b"data");
        file.extend(100_u32.to_le_bytes());
        file.extend([1, 0, 254, 255]);
        assert_eq!(samples(&file), Some(vec![1, -2]));
        assert_eq!(samples(b"RIFF"), None);
    }

    #[test]
    fn a_film_has_the_sound_that_was_given() {
        let path = std::env::temp_dir().join(format!("rnkit-av-{}.mp4", std::process::id()));
        let file = Temporary(path);
        let _ = std::fs::remove_file(&file.0);
        let mut film = crate::FilmWriter::new(&file.0, [64, 48], 10).unwrap();
        // Half a second of a tone, and the same time in pictures.
        let tone = |n: usize| ((n as f64 * 0.06).sin() * 12_000.) as i16;
        let samples: Vec<i16> = (0..FILM_RATE as usize / 2)
            .flat_map(|n| [tone(n); 2])
            .collect();
        for part in samples.chunks(8192) {
            while !film.takes_sound().unwrap() {
                std::thread::yield_now();
            }
            film.sound(part).unwrap();
        }
        for n in 0..5 {
            while !film.takes_picture().unwrap() {
                std::thread::yield_now();
            }
            film.picture(&vec![n * 40; 64 * 48 * 4], f64::from(n) / 10.)
                .unwrap();
        }
        film.end_pictures();
        film.finish(0.5).unwrap();
        let heard = crate::decode_sound(&file.0).unwrap();
        let seconds = heard.len() as f64 / 2. / f64::from(FILM_RATE);
        assert!((0.45..0.6).contains(&seconds), "{seconds}");
        assert!(heard.iter().any(|v| v.unsigned_abs() > 8_000));
    }
    #[test]
    fn a_film_that_is_not_finished_goes() {
        let path = std::env::temp_dir().join(format!("rnkit-av-left-{}.mp4", std::process::id()));
        let film = crate::FilmWriter::new(&path, [64, 48], 10).unwrap();
        drop(film);
        assert!(!path.exists());
    }
}

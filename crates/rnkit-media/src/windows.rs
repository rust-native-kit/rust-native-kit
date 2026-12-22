//! `Windows.Media.Playback.MediaPlayer` and `MediaCapture`. They report on
//! threads of their own, so every report first returns to the window.
use crate::{
    Look, Media, MediaError, Order, PlayerState, PlayerStatus, RecorderStatus, Recording, VideoFit,
};
use rnkit_windows_sdk::Microsoft::UI::Xaml::{Controls::MediaPlayerElement, Media::Stretch};
use rust_native::{
    Native, NativeEvent, NativeProp,
    dispatch::Subscription,
    windows::{NativeExt, native},
};
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    path::PathBuf,
    rc::Rc,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};
use windows::{
    Foundation::{TypedEventHandler, Uri},
    Media::{
        Capture::{
            LowLagMediaRecording, MediaCapture, MediaCaptureInitializationSettings,
            StreamingCaptureMode,
        },
        Core::MediaSource,
        MediaProperties::{AudioEncodingQuality, MediaEncodingProfile},
        Playback::{MediaPlaybackState, MediaPlayer},
    },
    Storage::{CreationCollisionOption, StorageFolder},
    Win32::{
        Media::Audio::{
            Endpoints::IAudioMeterInformation, IMMDeviceEnumerator, MMDeviceEnumerator, eCapture,
            eConsole,
        },
        System::Com::{CLSCTX_ALL, CoCreateInstance},
    },
};
use windows_core::HSTRING;
use windows_time::TimeSpan;

struct Unit {
    player: MediaPlayer,
    report: NativeEvent<PlayerStatus>,
    last: RefCell<PlayerStatus>,
    error: Arc<Mutex<Option<String>>>,
    ended: Arc<AtomicBool>,
    loaded: Cell<bool>,
    rate: Cell<f64>,
    _changed: Subscription,
}
impl Drop for Unit {
    fn drop(&mut self) {
        let _ = self.player.Close();
    }
}
thread_local! {
    static UNITS: RefCell<HashMap<u64, Rc<Unit>>> = RefCell::default();
    static RECORDS: RefCell<HashMap<u64, Record>> = RefCell::default();
}
fn unit(id: u64) -> Option<Rc<Unit>> {
    UNITS.with_borrow(|all| all.get(&id).cloned())
}

const TICKS: f64 = 10_000_000.;
fn seconds(time: TimeSpan) -> f64 {
    time.duration as f64 / TICKS
}

impl Unit {
    fn read(&self) -> windows_core::Result<PlayerStatus> {
        let error = self.error.lock().unwrap_or_else(|e| e.into_inner()).clone();
        let session = self.player.PlaybackSession()?;
        let duration = seconds(session.NaturalDuration()?);
        let state = match session.PlaybackState()? {
            _ if error.is_some() => PlayerState::Failed,
            _ if !self.loaded.get() => PlayerState::Idle,
            _ if self.ended.load(Ordering::Acquire) => PlayerState::Ended,
            MediaPlaybackState::Playing => PlayerState::Playing,
            MediaPlaybackState::Paused => PlayerState::Paused,
            _ => PlayerState::Loading,
        };
        Ok(PlayerStatus {
            state,
            position: seconds(session.Position()?),
            // A live stream has no length or the longest one there is.
            duration: (duration > 0. && duration < 1e9).then_some(duration),
            buffered: duration.clamp(0., 1e9) * session.BufferingProgress().unwrap_or(0.),
            error,
        })
    }
    fn tell(&self, id: u64) {
        let Ok(now) = self.read() else { return };
        if *self.last.borrow() == now {
            return;
        }
        self.last.replace(now.clone());
        if !self.report.send(now) {
            // The screen went away without saying so, as in a hot reload.
            close(id);
        }
    }
}

fn connect(id: u64, report: NativeEvent<PlayerStatus>) -> windows_core::Result<Unit> {
    let changed = Subscription::new(move || {
        if let Some(unit) = unit(id) {
            unit.tell(id);
        }
    });
    let player = MediaPlayer::new()?;
    let error = Arc::<Mutex<Option<String>>>::default();
    let ended = Arc::<AtomicBool>::default();
    let session = player.PlaybackSession()?;
    let wake = || {
        let waker = changed.waker();
        TypedEventHandler::new(move |_, _| {
            waker.wake_by_ref();
            Ok(())
        })
    };
    session.PlaybackStateChanged(&wake())?;
    session.NaturalDurationChanged(&wake())?;
    session.PositionChanged(&wake())?;
    session.BufferingProgressChanged(&wake())?;
    player.MediaOpened(&{
        let waker = changed.waker();
        TypedEventHandler::new(move |_, _| {
            waker.wake_by_ref();
            Ok(())
        })
    })?;
    let (waker, over) = (changed.waker(), ended.clone());
    player.MediaEnded(&TypedEventHandler::new(move |_, _| {
        over.store(true, Ordering::Release);
        waker.wake_by_ref();
        Ok(())
    }))?;
    let (waker, failed) = (changed.waker(), error.clone());
    player.MediaFailed(
        &TypedEventHandler::new(
            move |_,
                  args: windows_core::Ref<
                '_,
                windows::Media::Playback::MediaPlayerFailedEventArgs,
            >| {
                let text = args.as_ref().map(|args| {
                    let words = args.ErrorMessage().map(|text| text.to_string_lossy());
                    let kind = args.Error().map_or(0, |kind| kind.0);
                    words
                        .ok()
                        .filter(|words| !words.is_empty())
                        .unwrap_or_else(|| format!("media error {kind}"))
                });
                *failed.lock().unwrap_or_else(|e| e.into_inner()) =
                    Some(text.unwrap_or_else(|| "media error".into()));
                waker.wake_by_ref();
                Ok(())
            },
        ),
    )?;
    Ok(Unit {
        player,
        report,
        last: RefCell::default(),
        error,
        ended,
        loaded: Cell::new(false),
        rate: Cell::new(1.),
        _changed: changed,
    })
}
pub(crate) fn open(id: u64, report: NativeEvent<PlayerStatus>) {
    match connect(id, report.clone()) {
        Ok(unit) => drop(UNITS.with_borrow_mut(|all| all.insert(id, Rc::new(unit)))),
        Err(error) => {
            report.send(PlayerStatus {
                state: PlayerState::Failed,
                error: Some(error.message().to_string()),
                ..Default::default()
            });
        }
    }
}

/// `C:\a b.mp4` as an address.
fn file_url(path: &str) -> String {
    let mut url = String::from("file:///");
    for byte in path.replace('\\', "/").trim_start_matches('/').bytes() {
        match byte {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'/' | b':' | b'-' | b'_' | b'.' | b'~' => {
                url.push(byte.into());
            }
            _ => url.push_str(&format!("%{byte:02X}")),
        }
    }
    url
}

fn perform(unit: &Unit, order: Order) -> windows_core::Result<()> {
    let player = &unit.player;
    match order {
        Order::Load(media) => {
            let url = match media {
                Media::Url(url) => url,
                Media::File(path) => file_url(&path),
            };
            player.Pause()?;
            unit.ended.store(false, Ordering::Release);
            *unit.error.lock().unwrap_or_else(|e| e.into_inner()) = None;
            let source = MediaSource::CreateFromUri(&Uri::CreateUri(&HSTRING::from(url))?)?;
            player.SetSource(&source)?;
            unit.loaded.set(true);
        }
        Order::Play => {
            let session = player.PlaybackSession()?;
            if unit.ended.swap(false, Ordering::AcqRel) {
                session.SetPosition(TimeSpan::default())?;
            }
            player.Play()?;
            session.SetPlaybackRate(unit.rate.get())?;
        }
        Order::Pause => player.Pause()?,
        Order::Seek(to) => {
            unit.ended.store(false, Ordering::Release);
            let time = TimeSpan {
                duration: (to * TICKS) as i64,
            };
            player.PlaybackSession()?.SetPosition(time)?;
        }
        Order::Volume(volume) => player.SetVolume(volume.into())?,
        Order::Rate(rate) => {
            unit.rate.set(rate.into());
            player.PlaybackSession()?.SetPlaybackRate(rate.into())?;
        }
        Order::Repeat(on) => player.SetIsLoopingEnabled(on)?,
    }
    Ok(())
}
pub(crate) fn order(id: u64, order: Order) {
    let Some(unit) = unit(id) else { return };
    if let Err(error) = perform(&unit, order) {
        *unit.error.lock().unwrap_or_else(|e| e.into_inner()) = Some(error.message().to_string());
    }
    unit.tell(id);
}
pub(crate) fn close(id: u64) {
    let unit = UNITS.with_borrow_mut(|all| all.remove(&id));
    if let Some(unit) = unit {
        let _ = unit.player.Pause();
    }
}

pub(crate) fn video(look: NativeProp<Look>, id: u64) -> Native {
    native(move || {
        let view = MediaPlayerElement::new()?;
        if let Some(unit) = unit(id) {
            view.SetMediaPlayer(&unit.player)?;
        }
        Ok(view)
    })
    .bind_native(
        move || look.get(),
        |view: &MediaPlayerElement, look| {
            view.SetAreTransportControlsEnabled(look.controls)?;
            view.SetStretch(match look.fit {
                VideoFit::Contain => Stretch::Uniform,
                VideoFit::Cover => Stretch::UniformToFill,
                VideoFit::Fill => Stretch::Fill,
            })
        },
    )
}

struct Record {
    capture: MediaCapture,
    recording: LowLagMediaRecording,
    path: PathBuf,
    since: Instant,
    ends: Arc<AtomicBool>,
    _tick: Subscription,
}
impl Drop for Record {
    fn drop(&mut self) {
        self.ends.store(true, Ordering::Release);
        let _ = self.capture.Close();
    }
}

/// The meter of the microphone that Windows uses by default.
fn meter() -> windows_core::Result<IAudioMeterInformation> {
    // SAFETY: COM runs on the thread of a window, and the interfaces come
    // from the calls that Windows documents for them.
    unsafe {
        let devices: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        devices
            .GetDefaultAudioEndpoint(eCapture, eConsole)?
            .Activate(CLSCTX_ALL, None)
    }
}

async fn prepare(
    name: &str,
) -> windows_core::Result<(MediaCapture, LowLagMediaRecording, PathBuf)> {
    let settings = MediaCaptureInitializationSettings::new()?;
    settings.SetStreamingCaptureMode(StreamingCaptureMode::Audio)?;
    let capture = MediaCapture::new()?;
    capture.InitializeWithSettingsAsync(&settings)?.await?;
    let folder = std::env::temp_dir();
    let place = HSTRING::from(folder.as_os_str());
    let file = StorageFolder::GetFolderFromPathAsync(&place)?
        .await?
        .CreateFileAsync(
            &HSTRING::from(name),
            CreationCollisionOption::ReplaceExisting,
        )?
        .await?;
    let profile = MediaEncodingProfile::CreateM4a(AudioEncodingQuality::High)?;
    let recording = capture
        .PrepareLowLagRecordToStorageFileAsync(&profile, &file)?
        .await?;
    recording.StartAsync()?.await?;
    Ok((capture, recording, folder.join(name)))
}
/// The answer of Windows when the person does not allow the microphone.
const REFUSED: windows_core::HRESULT = windows_core::HRESULT(0x8007_0005_u32 as i32);

pub(crate) async fn record(id: u64, report: NativeEvent<RecorderStatus>) -> Result<(), MediaError> {
    if RECORDS.with_borrow(|all| all.contains_key(&id)) {
        return Err(MediaError::NotReady);
    }
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default();
    let name = format!("recording-{}-{id}.m4a", now.as_millis());
    let (capture, recording, path) = prepare(&name).await.map_err(|error| {
        if error.code() == REFUSED {
            MediaError::Denied
        } else {
            MediaError::Failed(error.message().to_string())
        }
    })?;
    let since = Instant::now();
    let meter = meter().ok();
    let tick = Subscription::new(move || {
        // SAFETY: The meter belongs to this thread.
        let level = meter
            .as_ref()
            .and_then(|meter| unsafe { meter.GetPeakValue() }.ok());
        let alive = report.send(RecorderStatus {
            recording: true,
            level: level.unwrap_or(0.),
            elapsed: since.elapsed().as_secs_f64(),
        });
        if !alive {
            cancel(id);
        }
    });
    let ends = Arc::<AtomicBool>::default();
    let (waker, over) = (tick.waker(), ends.clone());
    std::thread::spawn(move || {
        while !over.load(Ordering::Acquire) {
            std::thread::sleep(Duration::from_millis(100));
            waker.wake_by_ref();
        }
    });
    let record = Record {
        capture,
        recording,
        path,
        since,
        ends,
        _tick: tick,
    };
    RECORDS.with_borrow_mut(|all| all.insert(id, record));
    Ok(())
}
pub(crate) async fn finish(id: u64) -> Result<Recording, MediaError> {
    let record = RECORDS.with_borrow_mut(|all| all.remove(&id));
    let record = record.ok_or(MediaError::NotReady)?;
    let seconds = record.since.elapsed().as_secs_f64();
    let end = async {
        record.recording.StopAsync()?.await?;
        record.recording.FinishAsync()?.await
    };
    end.await
        .map_err(|error: windows_core::Error| MediaError::Failed(error.message().to_string()))?;
    Ok(Recording {
        path: record.path.to_string_lossy().into_owned(),
        seconds,
        mime: "audio/mp4".into(),
    })
}
pub(crate) fn cancel(id: u64) {
    let record = RECORDS.with_borrow_mut(|all| all.remove(&id));
    if let Some(record) = record {
        let path = record.path.clone();
        drop(record);
        let _ = std::fs::remove_file(path);
    }
}

//! `AVPlayer` and `AVAudioRecorder`, on iOS and macOS alike. The picture is
//! an `AVPlayerView` on macOS and an `AVPlayerViewController` on iOS.
use crate::{
    Look, Media, MediaError, Order, PlayerState, PlayerStatus, RecorderStatus, Recording, VideoFit,
};
use block2::RcBlock;
use objc2::{
    AnyThread, DefinedClass, MainThreadMarker, define_class, msg_send,
    rc::Retained,
    runtime::{AnyObject, Bool},
    sel,
};
use objc2_av_foundation::{
    AVLayerVideoGravityResize, AVLayerVideoGravityResizeAspect,
    AVLayerVideoGravityResizeAspectFill, AVPlayer, AVPlayerItem,
    AVPlayerItemDidPlayToEndTimeNotification, AVPlayerItemFailedToPlayToEndTimeErrorKey,
    AVPlayerItemFailedToPlayToEndTimeNotification, AVPlayerItemStatus, AVPlayerTimeControlStatus,
};
use objc2_avf_audio::{AVAudioRecorder, AVFormatIDKey, AVNumberOfChannelsKey, AVSampleRateKey};
use objc2_core_media::{CMTime, CMTimeRange, kCMTimeZero};
use objc2_foundation::{
    NSDictionary, NSError, NSKeyValueObservingOptions, NSNotification, NSNotificationCenter,
    NSNumber, NSObject, NSObjectNSKeyValueObserverRegistration, NSObjectNSThreadPerformAdditions,
    NSObjectProtocol, NSString, NSTimer, NSURL,
};
use rust_native::{Native, NativeEvent, NativeProp};
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    ptr::NonNull,
    rc::Rc,
};

const WATCHED: [&str; 3] = [
    "timeControlStatus",
    "currentItem.status",
    "currentItem.duration",
];

struct Unit {
    player: Retained<AVPlayer>,
    watcher: Retained<Watcher>,
    clock: Retained<AnyObject>,
    report: NativeEvent<PlayerStatus>,
    last: RefCell<PlayerStatus>,
    error: RefCell<Option<String>>,
    ended: Cell<bool>,
    repeat: Cell<bool>,
    rate: Cell<f32>,
}
thread_local! {
    static UNITS: RefCell<HashMap<u64, Rc<Unit>>> = RefCell::default();
    static RECORDS: RefCell<HashMap<u64, Record>> = RefCell::default();
}
fn unit(id: u64) -> Option<Rc<Unit>> {
    UNITS.with_borrow(|all| all.get(&id).cloned())
}

define_class!(
    // SAFETY: NSObject has no requirements for a subclass. AVFoundation may
    // report on any thread, so the object holds only a number and every
    // report moves to the main thread first.
    #[unsafe(super(NSObject))]
    #[name = "RNKitMediaWatcher"]
    #[ivars = u64]
    struct Watcher;

    // SAFETY: NSObject implements the protocol.
    unsafe impl NSObjectProtocol for Watcher {}

    impl Watcher {
        #[unsafe(method(observeValueForKeyPath:ofObject:change:context:))]
        fn observe(
            &self,
            _: Option<&NSString>,
            _: Option<&AnyObject>,
            _: Option<&NSDictionary>,
            _: *mut std::ffi::c_void,
        ) {
            self.refresh_soon();
        }
        #[unsafe(method(refresh))]
        fn refresh(&self) {
            if let Some(unit) = unit(*self.ivars()) {
                unit.tell();
            }
        }
        #[unsafe(method(ended:))]
        fn ended(&self, note: &NSNotification) {
            self.on_main(sel!(endedNow:), Some(note));
        }
        #[unsafe(method(endedNow:))]
        fn ended_now(&self, note: &NSNotification) {
            let Some(unit) = unit(*self.ivars()).filter(|unit| unit.concerns(note)) else {
                return;
            };
            if unit.repeat.get() {
                // SAFETY: The player belongs to the main thread, like this call.
                unsafe {
                    unit.player.seekToTime(kCMTimeZero);
                    unit.player.setRate(unit.rate.get());
                }
            } else {
                unit.ended.set(true);
            }
            unit.tell();
        }
        #[unsafe(method(failed:))]
        fn failed(&self, note: &NSNotification) {
            self.on_main(sel!(failedNow:), Some(note));
        }
        #[unsafe(method(failedNow:))]
        fn failed_now(&self, note: &NSNotification) {
            let Some(unit) = unit(*self.ivars()).filter(|unit| unit.concerns(note)) else {
                return;
            };
            // SAFETY: A constant of AVFoundation.
            let key = unsafe { AVPlayerItemFailedToPlayToEndTimeErrorKey };
            let error = note
                .userInfo()
                .and_then(|info| info.objectForKey(key))
                .and_then(|error| error.downcast::<NSError>().ok());
            unit.error.replace(Some(error.map_or_else(
                || "the playback stopped".into(),
                |error| error.localizedDescription().to_string(),
            )));
            unit.tell();
        }
        #[unsafe(method(left:))]
        fn left(&self, _: &NSNotification) {
            if let Some(unit) = unit(*self.ivars()) {
                // SAFETY: UIKit posts this on the main thread.
                unsafe { unit.player.pause() };
            }
        }
    }
);
impl Watcher {
    fn new(id: u64) -> Retained<Self> {
        let this = Self::alloc().set_ivars(id);
        // SAFETY: The ivar is set and NSObject's init takes no arguments.
        unsafe { msg_send![super(this), init] }
    }
    fn on_main(&self, method: objc2::runtime::Sel, note: Option<&NSNotification>) {
        let note = note.map(|note| {
            let object: &AnyObject = note;
            object
        });
        // SAFETY: The class above has the method, which takes this argument.
        unsafe { self.performSelectorOnMainThread_withObject_waitUntilDone(method, note, false) };
    }
    fn refresh_soon(&self) {
        self.on_main(sel!(refresh), None);
    }
}

fn seconds(time: CMTime) -> Option<f64> {
    // SAFETY: A pure conversion of a plain value.
    let seconds = unsafe { time.seconds() };
    seconds.is_finite().then_some(seconds)
}

impl Unit {
    fn concerns(&self, note: &NSNotification) -> bool {
        // SAFETY: Read on the main thread.
        let item = unsafe { self.player.currentItem() };
        match (item, note.object()) {
            (Some(item), Some(object)) => {
                std::ptr::eq(Retained::as_ptr(&item).cast(), Retained::as_ptr(&object))
            }
            _ => false,
        }
    }
    fn read(&self) -> PlayerStatus {
        // SAFETY: Properties of the player and its item, on the main thread.
        unsafe {
            let Some(item) = self.player.currentItem() else {
                return PlayerStatus {
                    error: self.error.borrow().clone(),
                    state: match *self.error.borrow() {
                        Some(_) => PlayerState::Failed,
                        None => PlayerState::Idle,
                    },
                    ..Default::default()
                };
            };
            let ready = item.status();
            let error = match (ready, &*self.error.borrow()) {
                (AVPlayerItemStatus::Failed, _) => Some(item.error().map_or_else(
                    || "the file did not open".into(),
                    |error| error.localizedDescription().to_string(),
                )),
                (_, error) => error.clone(),
            };
            let state = match self.player.timeControlStatus() {
                _ if error.is_some() => PlayerState::Failed,
                _ if self.ended.get() => PlayerState::Ended,
                AVPlayerTimeControlStatus::Playing => PlayerState::Playing,
                AVPlayerTimeControlStatus::WaitingToPlayAtSpecifiedRate => PlayerState::Loading,
                _ if ready == AVPlayerItemStatus::ReadyToPlay => PlayerState::Paused,
                _ => PlayerState::Loading,
            };
            let buffered = item.loadedTimeRanges().lastObject().and_then(|range| {
                let range: CMTimeRange = msg_send![&range, CMTimeRangeValue];
                Some(seconds(range.start)? + seconds(range.duration)?)
            });
            PlayerStatus {
                state,
                position: seconds(self.player.currentTime()).unwrap_or(0.),
                duration: seconds(item.duration()),
                buffered: buffered.unwrap_or(0.),
                error,
            }
        }
    }
    fn tell(&self) {
        let now = self.read();
        if *self.last.borrow() == now {
            return;
        }
        self.last.replace(now.clone());
        if !self.report.send(now) {
            // The screen went away without saying so, as in a hot reload.
            close(*self.watcher.ivars());
        }
    }
}

pub(crate) fn open(id: u64, report: NativeEvent<PlayerStatus>) {
    // A test runs screens on other threads, where AVPlayer does not work.
    let Some(mtm) = MainThreadMarker::new() else {
        return;
    };
    let watcher = Watcher::new(id);
    let far = watcher.clone();
    let tick = RcBlock::new(move |_: CMTime| far.refresh_soon());
    // SAFETY: Everything runs on the main thread. `close` removes the
    // observers while the player and the watcher still live.
    let (player, clock) = unsafe {
        let player = AVPlayer::new(mtm);
        for path in WATCHED {
            player.addObserver_forKeyPath_options_context(
                &watcher,
                &NSString::from_str(path),
                NSKeyValueObservingOptions::New,
                std::ptr::null_mut(),
            );
        }
        let every = CMTime::with_seconds(0.25, 600);
        let clock = player.addPeriodicTimeObserverForInterval_queue_usingBlock(every, None, &tick);
        let center = NSNotificationCenter::defaultCenter();
        center.addObserver_selector_name_object(
            &watcher,
            sel!(ended:),
            Some(AVPlayerItemDidPlayToEndTimeNotification),
            None,
        );
        center.addObserver_selector_name_object(
            &watcher,
            sel!(failed:),
            Some(AVPlayerItemFailedToPlayToEndTimeNotification),
            None,
        );
        #[cfg(target_os = "ios")]
        center.addObserver_selector_name_object(
            &watcher,
            sel!(left:),
            Some(objc2_foundation::ns_string!(
                "UIApplicationDidEnterBackgroundNotification"
            )),
            None,
        );
        (player, clock)
    };
    let unit = Unit {
        player,
        watcher,
        clock,
        report,
        last: RefCell::default(),
        error: RefCell::default(),
        ended: Cell::new(false),
        repeat: Cell::new(false),
        rate: Cell::new(1.),
    };
    UNITS.with_borrow_mut(|all| all.insert(id, Rc::new(unit)));
}

fn address(media: &Media) -> Option<Retained<NSURL>> {
    match media {
        Media::Url(url) => NSURL::URLWithString(&NSString::from_str(url)),
        Media::File(path) => Some(NSURL::fileURLWithPath(&NSString::from_str(path))),
    }
}

pub(crate) fn order(id: u64, order: Order) {
    let Some(unit) = unit(id) else { return };
    let Some(mtm) = MainThreadMarker::new() else {
        return;
    };
    let player = &unit.player;
    // SAFETY: The player belongs to the main thread, like this call.
    unsafe {
        match order {
            Order::Load(media) => {
                unit.ended.set(false);
                player.pause();
                let url = address(&media);
                unit.error
                    .replace(url.is_none().then(|| "invalid address".into()));
                let item = url.map(|url| AVPlayerItem::playerItemWithURL(&url, mtm));
                player.replaceCurrentItemWithPlayerItem(item.as_deref());
            }
            Order::Play => {
                if unit.ended.replace(false) {
                    player.seekToTime(kCMTimeZero);
                }
                session(false);
                player.setRate(unit.rate.get());
            }
            Order::Pause => player.pause(),
            Order::Seek(to) => {
                unit.ended.set(false);
                let watcher = unit.watcher.clone();
                let done = RcBlock::new(move |_: Bool| watcher.refresh_soon());
                player.seekToTime_toleranceBefore_toleranceAfter_completionHandler(
                    CMTime::with_seconds(to, 600),
                    kCMTimeZero,
                    kCMTimeZero,
                    &done,
                );
            }
            Order::Volume(volume) => player.setVolume(volume),
            Order::Rate(rate) => {
                unit.rate.set(rate);
                // The controls of the system start at this speed.
                if player.respondsToSelector(sel!(setDefaultRate:)) {
                    player.setDefaultRate(rate);
                }
                if player.rate() != 0. {
                    player.setRate(rate);
                }
            }
            Order::Repeat(on) => unit.repeat.set(on),
        }
    }
    unit.tell();
}

pub(crate) fn close(id: u64) {
    let Some(unit) = UNITS.with_borrow_mut(|all| all.remove(&id)) else {
        return;
    };
    // SAFETY: `open` added each of these once, on the main thread.
    unsafe {
        unit.player.pause();
        unit.player.removeTimeObserver(&unit.clock);
        for path in WATCHED {
            unit.player
                .removeObserver_forKeyPath(&unit.watcher, &NSString::from_str(path));
        }
        NSNotificationCenter::defaultCenter().removeObserver(&unit.watcher);
        unit.player.replaceCurrentItemWithPlayerItem(None);
    }
    quiet();
}

/// Sound that goes on with the silent switch, as people expect of a player.
/// macOS has no such session.
#[cfg_attr(target_os = "macos", allow(unused_variables))]
fn session(record: bool) {
    #[cfg(target_os = "ios")]
    // SAFETY: Constants and the shared session of the app.
    unsafe {
        use objc2_avf_audio::{
            AVAudioSession, AVAudioSessionCategoryOptions, AVAudioSessionCategoryPlayAndRecord,
            AVAudioSessionCategoryPlayback,
        };
        let session = AVAudioSession::sharedInstance();
        let recording = record || RECORDS.with_borrow(|all| !all.is_empty());
        let category = if recording {
            AVAudioSessionCategoryPlayAndRecord
        } else {
            AVAudioSessionCategoryPlayback
        };
        if let Some(category) = category {
            let options = if recording {
                AVAudioSessionCategoryOptions::DefaultToSpeaker
            } else {
                AVAudioSessionCategoryOptions::empty()
            };
            let _ = session.setCategory_withOptions_error(category, options);
        }
        let _ = session.setActive_error(true);
    }
}
/// Let the music of another app go on after the last player and recorder.
fn quiet() {
    #[cfg(target_os = "ios")]
    if UNITS.with_borrow(HashMap::is_empty) && RECORDS.with_borrow(HashMap::is_empty) {
        use objc2_avf_audio::{AVAudioSession, AVAudioSessionSetActiveOptions};
        // SAFETY: The shared session of the app.
        unsafe {
            let _ = AVAudioSession::sharedInstance().setActive_withOptions_error(
                false,
                AVAudioSessionSetActiveOptions::NotifyOthersOnDeactivation,
            );
        }
    }
}

fn gravity(fit: VideoFit) -> Option<&'static NSString> {
    // SAFETY: Constants of AVFoundation.
    unsafe {
        match fit {
            VideoFit::Contain => AVLayerVideoGravityResizeAspect,
            VideoFit::Cover => AVLayerVideoGravityResizeAspectFill,
            VideoFit::Fill => AVLayerVideoGravityResize,
        }
    }
}

#[cfg(target_os = "macos")]
pub(crate) fn video(look: NativeProp<Look>, id: u64) -> Native {
    use objc2_av_kit::{AVPlayerView, AVPlayerViewControlsStyle};
    use rust_native::macos::{NativeExt, native_with_cleanup};
    native_with_cleanup(move |mtm| {
        // SAFETY: A new view on the main thread.
        let view = unsafe { AVPlayerView::new(mtm) };
        if let Some(unit) = unit(id) {
            // SAFETY: The view keeps the player.
            unsafe { view.setPlayer(Some(&unit.player)) };
        }
        let shown = view.clone();
        // SAFETY: Called once on the main thread.
        (view, move || unsafe { shown.setPlayer(None) })
    })
    .bind_native(
        move || look.get(),
        // SAFETY: Properties set on the main thread.
        |view: &AVPlayerView, look| unsafe {
            view.setControlsStyle(if look.controls {
                AVPlayerViewControlsStyle::Default
            } else {
                AVPlayerViewControlsStyle::None
            });
            if let Some(gravity) = gravity(look.fit) {
                view.setVideoGravity(gravity);
            }
        },
    )
}

#[cfg(target_os = "ios")]
pub(crate) use picture::video;
#[cfg(target_os = "ios")]
mod picture {
    use super::*;
    use objc2::MainThreadOnly;
    use objc2_ui_kit::{UIResponder, UIView, UIViewController};
    use rnkit_apple_sdk::AVKit::AVPlayerViewController;
    use rust_native::ios::{NativeExt, native_with_cleanup};

    define_class!(
        // SAFETY: UIView allows subclasses. Each override calls the method of
        // the class above.
        #[unsafe(super(UIView, UIResponder, NSObject))]
        #[thread_kind = MainThreadOnly]
        #[name = "RNKitVideoView"]
        #[ivars = Retained<AVPlayerViewController>]
        /// UIKit wants the controller below the one that shows the screen.
        /// Full screen and rotation do not work without that.
        struct Frame;

        impl Frame {
            #[unsafe(method(didMoveToWindow))]
            fn moved(&self) {
                // SAFETY: The method of UIView takes no arguments.
                let _: () = unsafe { msg_send![super(self), didMoveToWindow] };
                let inner = self.ivars();
                if self.window().is_none() {
                    // Full screen takes the picture out for a while.
                    return;
                }
                let mut next = self.nextResponder();
                while let Some(responder) = next {
                    if let Some(parent) = responder.downcast_ref::<UIViewController>() {
                        if inner.parentViewController().as_deref() != Some(parent) {
                            detach(inner);
                            parent.addChildViewController(inner);
                            inner.didMoveToParentViewController(Some(parent));
                        }
                        return;
                    }
                    next = responder.nextResponder();
                }
            }
            #[unsafe(method(layoutSubviews))]
            fn layout(&self) {
                // SAFETY: The method of UIView takes no arguments.
                let _: () = unsafe { msg_send![super(self), layoutSubviews] };
                if let Some(view) = self.ivars().view() {
                    view.setFrame(self.bounds());
                }
            }
        }
    );
    fn detach(controller: &UIViewController) {
        if controller.parentViewController().is_some() {
            controller.willMoveToParentViewController(None);
            controller.removeFromParentViewController();
        }
    }

    pub(crate) fn video(look: NativeProp<Look>, id: u64) -> Native {
        native_with_cleanup(move |mtm| {
            // SAFETY: A new controller on the main thread, which keeps the player.
            let controller: Retained<AVPlayerViewController> =
                unsafe { msg_send![AVPlayerViewController::alloc(mtm), init] };
            if let Some(unit) = unit(id) {
                // SAFETY: As above.
                unsafe { controller.setPlayer(Some(&unit.player)) };
            }
            let frame = Frame::alloc(mtm).set_ivars(controller.clone());
            // SAFETY: The ivars are set and init takes no arguments.
            let frame: Retained<Frame> = unsafe { msg_send![super(frame), init] };
            if let Some(view) = controller.view() {
                frame.addSubview(&view);
            }
            (frame, move || {
                detach(&controller);
                // SAFETY: Called once on the main thread.
                unsafe { controller.setPlayer(None) };
            })
        })
        .bind_native(
            move || look.get(),
            |frame: &Frame, look| {
                let controller = frame.ivars();
                // SAFETY: Properties set on the main thread.
                unsafe {
                    controller.setShowsPlaybackControls(look.controls);
                    if let Some(gravity) = gravity(look.fit) {
                        controller.setVideoGravity(gravity);
                    }
                }
            },
        )
    }
}

struct Record {
    recorder: Retained<AVAudioRecorder>,
    timer: Retained<NSTimer>,
    path: std::path::PathBuf,
}
impl Record {
    fn stop(&self) -> f64 {
        self.timer.invalidate();
        // SAFETY: The recorder belongs to the main thread, like this call.
        unsafe {
            let seconds = self.recorder.currentTime();
            self.recorder.stop();
            seconds
        }
    }
}

pub(crate) async fn record(id: u64, report: NativeEvent<RecorderStatus>) -> Result<(), MediaError> {
    if RECORDS.with_borrow(|all| all.contains_key(&id)) {
        return Err(MediaError::NotReady);
    }
    session(true);
    let started = begin(id, report);
    match started {
        Ok(record) => drop(RECORDS.with_borrow_mut(|all| all.insert(id, record))),
        Err(error) => {
            quiet();
            return Err(error);
        }
    }
    Ok(())
}
fn begin(id: u64, report: NativeEvent<RecorderStatus>) -> Result<Record, MediaError> {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default();
    let path = std::env::temp_dir().join(format!("recording-{}-{id}.m4a", now.as_millis()));
    let url = NSURL::fileURLWithPath(&NSString::from_str(&path.to_string_lossy()));
    // SAFETY: Constants of AVFAudio with the kinds of numbers it documents.
    // The recorder stays on the main thread.
    let recorder = unsafe {
        let keys = [AVFormatIDKey, AVSampleRateKey, AVNumberOfChannelsKey];
        let [Some(format), Some(rate), Some(channels)] = keys else {
            return Err(MediaError::Unsupported);
        };
        // kAudioFormatMPEG4AAC, the four letters "aac ".
        let aac = NSNumber::new_u32(u32::from_be_bytes(*b"aac "));
        let (hertz, one) = (NSNumber::new_f64(44_100.), NSNumber::new_u32(1));
        let values: [&AnyObject; 3] = [&aac, &hertz, &one];
        let settings = NSDictionary::from_slices(&[format, rate, channels], &values);
        let recorder =
            AVAudioRecorder::initWithURL_settings_error(AVAudioRecorder::alloc(), &url, &settings)
                .map_err(|error| MediaError::Failed(error.localizedDescription().to_string()))?;
        recorder.setMeteringEnabled(true);
        if !recorder.record() {
            return Err(MediaError::Failed("the microphone did not start".into()));
        }
        recorder
    };
    let source = recorder.clone();
    let tick = RcBlock::new(move |_: NonNull<NSTimer>| {
        // SAFETY: The timer runs on the main thread, where it was made.
        let (decibels, elapsed) = unsafe {
            source.updateMeters();
            (source.averagePowerForChannel(0), source.currentTime())
        };
        let alive = report.send(RecorderStatus {
            recording: true,
            level: 10_f32.powf(decibels / 20.).clamp(0., 1.),
            elapsed,
        });
        if !alive {
            cancel(id);
        }
    });
    // SAFETY: The block runs on the run loop of this thread only.
    let timer = unsafe { NSTimer::scheduledTimerWithTimeInterval_repeats_block(0.1, true, &tick) };
    Ok(Record {
        recorder,
        timer,
        path,
    })
}
pub(crate) async fn finish(id: u64) -> Result<Recording, MediaError> {
    let record = RECORDS.with_borrow_mut(|all| all.remove(&id));
    let record = record.ok_or(MediaError::NotReady)?;
    let seconds = record.stop();
    if UNITS.with_borrow(HashMap::is_empty) {
        quiet();
    } else {
        session(false);
    }
    Ok(Recording {
        path: record.path.to_string_lossy().into_owned(),
        seconds,
        mime: "audio/mp4".into(),
    })
}
pub(crate) fn cancel(id: u64) {
    if let Some(record) = RECORDS.with_borrow_mut(|all| all.remove(&id)) {
        record.stop();
        let _ = std::fs::remove_file(&record.path);
        quiet();
    }
}

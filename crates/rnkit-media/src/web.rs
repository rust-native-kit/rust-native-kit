//! One media element per player, with or without a place on the page, and
//! the `MediaRecorder` of the browser.
use crate::{
    Look, Media, MediaError, Order, PlayerState, PlayerStatus, RecorderStatus, Recording, VideoFit,
};
use js_sys::Array;
use rust_native::{
    Native, NativeEvent, NativeProp,
    web::{NativeExt, listen, native},
};
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::Rc,
};
use wasm_bindgen::{JsCast, JsValue, closure::Closure};
use wasm_bindgen_futures::{JsFuture, spawn_local};
use web_sys::{
    AnalyserNode, AudioContext, Blob, BlobEvent, BlobPropertyBag, Event, HtmlVideoElement,
    MediaRecorder, MediaStream, MediaStreamConstraints, MediaStreamTrack, Url, Window,
};

struct Unit {
    media: HtmlVideoElement,
    report: NativeEvent<PlayerStatus>,
    last: RefCell<PlayerStatus>,
    error: RefCell<Option<String>>,
    rate: Cell<f64>,
}
thread_local! {
    static UNITS: RefCell<HashMap<u64, Rc<Unit>>> = RefCell::default();
    static RECORDS: RefCell<HashMap<u64, Record>> = RefCell::default();
}
fn unit(id: u64) -> Option<Rc<Unit>> {
    UNITS.with_borrow(|all| all.get(&id).cloned())
}
fn window() -> Option<Window> {
    web_sys::window()
}
fn words(error: &JsValue) -> String {
    let field = |name: &str| {
        js_sys::Reflect::get(error, &name.into())
            .ok()
            .and_then(|text| text.as_string())
    };
    field("message")
        .filter(|text| !text.is_empty())
        .or_else(|| field("name"))
        .unwrap_or_else(|| "the browser refused".into())
}

impl Unit {
    fn read(&self) -> PlayerStatus {
        const HAVE_FUTURE_DATA: u16 = 3;
        let media = &self.media;
        let failed = media.error().map(|error| match error.message() {
            text if text.is_empty() => format!("media error {}", error.code()),
            text => text,
        });
        let state = if failed.is_some() {
            PlayerState::Failed
        } else if media.current_src().is_empty() {
            PlayerState::Idle
        } else if media.ended() {
            PlayerState::Ended
        } else if media.paused() && media.ready_state() > 0 {
            PlayerState::Paused
        } else if media.ready_state() < HAVE_FUTURE_DATA {
            PlayerState::Loading
        } else {
            PlayerState::Playing
        };
        let ranges = media.buffered();
        let last = ranges.length().checked_sub(1);
        PlayerStatus {
            state,
            position: media.current_time(),
            duration: Some(media.duration()).filter(|time| time.is_finite()),
            buffered: last.and_then(|last| ranges.end(last).ok()).unwrap_or(0.),
            error: failed.or_else(|| self.error.borrow().clone()),
        }
    }
    fn tell(&self, id: u64) {
        let now = self.read();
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

pub(crate) fn open(id: u64, report: NativeEvent<PlayerStatus>) {
    let Some(document) = window().and_then(|window| window.document()) else {
        return;
    };
    let Ok(media) = document.create_element("video") else {
        return;
    };
    let media: HtmlVideoElement = media.unchecked_into();
    media.set_preload("metadata");
    // Without it an iPhone opens every film over the whole screen.
    let _ = media.set_attribute("playsinline", "");
    let style = media.style();
    for (name, value) in [("width", "100%"), ("height", "100%"), ("display", "block")] {
        let _ = style.set_property(name, value);
    }
    for kind in [
        "loadstart",
        "loadedmetadata",
        "durationchange",
        "canplay",
        "progress",
        "playing",
        "pause",
        "waiting",
        "timeupdate",
        "seeked",
        "ended",
        "emptied",
        "error",
    ] {
        listen(&media, kind, move |_: Event| {
            if let Some(unit) = unit(id) {
                unit.tell(id);
            }
        });
    }
    let unit = Unit {
        media,
        report,
        last: RefCell::default(),
        error: RefCell::default(),
        rate: Cell::new(1.),
    };
    UNITS.with_borrow_mut(|all| all.insert(id, Rc::new(unit)));
}

pub(crate) fn order(id: u64, order: Order) {
    let Some(unit) = unit(id) else { return };
    let media = &unit.media;
    match order {
        Order::Load(Media::Url(url) | Media::File(url)) => {
            unit.error.take();
            media.set_src(&url);
            media.load();
            // Loading puts the speed back.
            media.set_default_playback_rate(unit.rate.get());
            media.set_playback_rate(unit.rate.get());
        }
        Order::Play => {
            unit.error.take();
            if let Ok(started) = media.play() {
                let unit = unit.clone();
                spawn_local(async move {
                    // Sound before the first press of the person ends here.
                    // A pause or a new file before the start is no error.
                    if let Err(error) = JsFuture::from(started).await {
                        let aborted = js_sys::Reflect::get(&error, &"name".into())
                            .is_ok_and(|name| name == "AbortError");
                        if !aborted {
                            unit.error.replace(Some(words(&error)));
                            unit.tell(id);
                        }
                    }
                });
            }
        }
        Order::Pause => drop(media.pause()),
        Order::Seek(to) => media.set_current_time(to),
        Order::Volume(volume) => media.set_volume(volume.into()),
        Order::Rate(rate) => {
            unit.rate.set(rate.into());
            media.set_default_playback_rate(rate.into());
            media.set_playback_rate(rate.into());
        }
        Order::Repeat(on) => media.set_loop(on),
    }
    unit.tell(id);
}
pub(crate) fn close(id: u64) {
    let Some(unit) = UNITS.with_borrow_mut(|all| all.remove(&id)) else {
        return;
    };
    let _ = unit.media.pause();
    // The browser lets go of the file and the connection.
    let _ = unit.media.remove_attribute("src");
    unit.media.load();
}

pub(crate) fn video(look: NativeProp<Look>, id: u64) -> Native {
    native(move |document| match unit(id) {
        Some(unit) => unit.media.clone(),
        None => document
            .create_element("video")
            .expect("create a video element")
            .unchecked_into(),
    })
    .bind_native(
        move || look.get(),
        |media: &HtmlVideoElement, look| {
            media.set_controls(look.controls);
            let fit = match look.fit {
                VideoFit::Contain => "contain",
                VideoFit::Cover => "cover",
                VideoFit::Fill => "fill",
            };
            let _ = media.style().set_property("object-fit", fit);
        },
    )
}

struct Record {
    recorder: MediaRecorder,
    stream: MediaStream,
    sound: AudioContext,
    clock: i32,
    since: f64,
    parts: Rc<RefCell<Vec<JsValue>>>,
}
impl Drop for Record {
    fn drop(&mut self) {
        if let Some(window) = window() {
            window.clear_interval_with_handle(self.clock);
        }
        // The browser shows its red dot until every track ends.
        for track in self.stream.get_tracks() {
            track.unchecked_into::<MediaStreamTrack>().stop();
        }
        let _ = self.sound.close();
    }
}
fn failed(error: JsValue) -> MediaError {
    MediaError::Failed(words(&error))
}

pub(crate) async fn record(id: u64, report: NativeEvent<RecorderStatus>) -> Result<(), MediaError> {
    if RECORDS.with_borrow(|all| all.contains_key(&id)) {
        return Err(MediaError::NotReady);
    }
    let devices = window()
        .and_then(|window| window.navigator().media_devices().ok())
        .ok_or(MediaError::Unsupported)?;
    let wanted = MediaStreamConstraints::new();
    wanted.set_audio(&JsValue::TRUE);
    let stream = devices
        .get_user_media_with_constraints(&wanted)
        .map_err(|_| MediaError::Unsupported)?;
    let stream: MediaStream = JsFuture::from(stream)
        .await
        .map_err(|_| MediaError::Denied)?
        .unchecked_into();
    let recorder = MediaRecorder::new_with_media_stream(&stream).map_err(failed)?;
    let parts = Rc::<RefCell<Vec<JsValue>>>::default();
    let filled = parts.clone();
    listen(&recorder, "dataavailable", move |event: Event| {
        if let Some(part) = event.unchecked_ref::<BlobEvent>().data() {
            filled.borrow_mut().push(part.into());
        }
    });
    let sound = AudioContext::new().map_err(failed)?;
    let meter: AnalyserNode = sound.create_analyser().map_err(failed)?;
    sound
        .create_media_stream_source(&stream)
        .and_then(|source| source.connect_with_audio_node(&meter))
        .map_err(failed)?;
    recorder.start().map_err(failed)?;
    let since = js_sys::Date::now();
    let samples = RefCell::new(vec![0_f32; meter.fft_size() as usize]);
    let tick = Closure::<dyn Fn()>::new(move || {
        let mut samples = samples.borrow_mut();
        meter.get_float_time_domain_data(&mut samples);
        let power = samples.iter().map(|n| n * n).sum::<f32>() / samples.len() as f32;
        let alive = report.send(RecorderStatus {
            recording: true,
            level: power.sqrt().clamp(0., 1.),
            elapsed: (js_sys::Date::now() - since) / 1000.,
        });
        if !alive {
            cancel(id);
        }
    })
    .into_js_value();
    let clock = window()
        .ok_or(MediaError::Unsupported)?
        .set_interval_with_callback_and_timeout_and_arguments_0(tick.unchecked_ref(), 100)
        .map_err(failed)?;
    let record = Record {
        recorder,
        stream,
        sound,
        clock,
        since,
        parts,
    };
    RECORDS.with_borrow_mut(|all| all.insert(id, record));
    Ok(())
}
pub(crate) async fn finish(id: u64) -> Result<Recording, MediaError> {
    let record = RECORDS.with_borrow_mut(|all| all.remove(&id));
    let record = record.ok_or(MediaError::NotReady)?;
    let seconds = (js_sys::Date::now() - record.since) / 1000.;
    // The last part arrives before the event that ends the recording.
    let ended = js_sys::Promise::new(&mut |done, _| {
        let _ = record
            .recorder
            .add_event_listener_with_callback("stop", &done);
    });
    record.recorder.stop().map_err(failed)?;
    JsFuture::from(ended).await.map_err(failed)?;
    let kind = record.recorder.mime_type();
    let parts: Array = record.parts.borrow().iter().collect();
    let options = BlobPropertyBag::new();
    options.set_type(&kind);
    let blob = Blob::new_with_blob_sequence_and_options(&parts, &options).map_err(failed)?;
    Ok(Recording {
        path: Url::create_object_url_with_blob(&blob).map_err(failed)?,
        seconds,
        mime: kind.split(';').next().unwrap_or_default().into(),
    })
}
pub(crate) fn cancel(id: u64) {
    let record = RECORDS.with_borrow_mut(|all| all.remove(&id));
    if let Some(record) = record {
        let _ = record.recorder.stop();
    }
}

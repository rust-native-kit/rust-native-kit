//! Recording needs the microphone, so it starts with the question of the
//! system.
use crate::{Media, MediaError, next_id};
use rust_native::{
    NativeEvent, State, api,
    device::{self, Answer, Permission, Platform},
    on_dispose, transient_state,
};
use serde::{Deserialize, Serialize};
use std::{
    cell::RefCell,
    future::poll_fn,
    rc::Rc,
    task::{Poll, Waker},
};

/// What a recorder does right now.
#[derive(Debug, Default, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct RecorderStatus {
    pub recording: bool,
    /// How loud it is, from 0 to 1.
    pub level: f32,
    /// In seconds.
    pub elapsed: f64,
}

/// A finished recording. It lies among the temporary files of the app, so
/// move or upload it to keep it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Recording {
    /// A path on the device, or a `blob:` address in the browser.
    pub path: String,
    pub seconds: f64,
    /// `audio/mp4`, except in browsers that only write another kind.
    pub mime: String,
}
impl Recording {
    /// The recording for [`Player::load`](crate::Player::load).
    pub fn media(&self) -> Media {
        if self.path.starts_with("blob:") {
            Media::url(&self.path)
        } else {
            Media::file(&self.path)
        }
    }
}

#[api]
async fn start_recording(id: u64, report: NativeEvent<RecorderStatus>) -> Result<(), MediaError> {
    crate::target::record(id, report).await
}
#[api]
async fn stop_recording(id: u64) -> Result<Recording, MediaError> {
    crate::target::finish(id).await
}
#[api]
fn cancel_recording(id: u64) {
    crate::target::cancel(id)
}

/// Records the microphone into a file. It belongs to the screen or component
/// that made it. A recording that is not finished goes away with it.
#[derive(Clone, Copy)]
pub struct Recorder {
    id: u64,
    status: State<RecorderStatus>,
}

/// Create a recorder for the current screen or component. Name the
/// microphone under `[package.metadata.rnkit.permissions]`.
#[track_caller]
pub fn recorder() -> Recorder {
    let id = next_id();
    on_dispose(move || cancel_recording(id));
    Recorder {
        id,
        status: transient_state(RecorderStatus::default),
    }
}
impl Recorder {
    /// Ask for the microphone when needed, then record.
    pub async fn start(self) -> Result<(), MediaError> {
        let status = self.status;
        let report = NativeEvent::new(move |now: RecorderStatus| {
            // The last report can arrive after `stop`.
            if status.with(|status| status.recording) {
                status.set(now);
            }
        });
        if rust_native::untracked(|| status.with(|status| status.recording)) {
            return Err(MediaError::NotReady);
        }
        microphone().await?;
        start_recording(self.id, report).await?;
        status.set(RecorderStatus {
            recording: true,
            ..Default::default()
        });
        Ok(())
    }
    /// End the recording and get the file.
    pub async fn stop(self) -> Result<Recording, MediaError> {
        self.status.set(RecorderStatus::default());
        stop_recording(self.id).await
    }
    /// End the recording and throw it away.
    pub fn cancel(self) {
        self.status.set(RecorderStatus::default());
        cancel_recording(self.id);
    }
    /// Reading it in a view keeps the view up to date, about ten times a
    /// second.
    pub fn status(self) -> RecorderStatus {
        self.status.get()
    }
}

type Slot = Rc<RefCell<(Option<Answer<()>>, Option<Waker>)>>;
async fn microphone() -> Result<(), MediaError> {
    let slot = Slot::default();
    let filled = slot.clone();
    device::allow(Permission::Microphone, move |answer| {
        let waker = {
            let mut slot = filled.borrow_mut();
            slot.0 = Some(answer);
            slot.1.take()
        };
        if let Some(waker) = waker {
            waker.wake();
        }
    });
    let answer = poll_fn(|context| {
        let mut slot = slot.borrow_mut();
        match slot.0.take() {
            Some(answer) => Poll::Ready(answer),
            None => {
                slot.1 = Some(context.waker().clone());
                Poll::Pending
            }
        }
    })
    .await;
    match answer {
        Answer::Ok(()) => Ok(()),
        // Windows decides when the recording starts.
        Answer::Unsupported if device::platform() == Platform::Windows => Ok(()),
        Answer::Unsupported => Err(MediaError::Unsupported),
        Answer::Nothing | Answer::Denied => Err(MediaError::Denied),
    }
}

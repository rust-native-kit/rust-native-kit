//! What a platform reports, for whoever listens.
use crate::{Event, PushError, Token};
use rust_native::{
    Callback,
    device::{self, Answer, Permission},
};
use std::sync::{Mutex, MutexGuard};
use tokio::sync::oneshot;

type Registered = Result<Token, PushError>;
#[derive(Default)]
struct Hub {
    listeners: Vec<Callback<Event>>,
    waiting: Vec<oneshot::Sender<Registered>>,
}
static HUB: Mutex<Hub> = Mutex::new(Hub {
    listeners: Vec::new(),
    waiting: Vec::new(),
});
fn hub() -> MutexGuard<'static, Hub> {
    HUB.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

pub(crate) async fn allowed() -> Result<(), PushError> {
    // Windows has a switch for each app in its settings and asks nothing.
    if cfg!(windows) {
        return Ok(());
    }
    let (send, answer) = oneshot::channel();
    device::allow(Permission::Notifications, move |answer| {
        let _ = send.send(answer);
    });
    match answer.await {
        Ok(Answer::Ok(())) => Ok(()),
        Ok(Answer::Denied | Answer::Nothing) => Err(PushError::Denied),
        _ => Err(PushError::Unsupported),
    }
}

pub(crate) fn listen(events: Callback<Event>) {
    let mut hub = hub();
    hub.listeners.retain(|one| !one.is_closed());
    hub.listeners.push(events);
}
pub(crate) fn next_token() -> oneshot::Receiver<Registered> {
    let (send, token) = oneshot::channel();
    hub().waiting.push(send);
    token
}
// Linux has no app of the kit, and only runs the tests.
#[cfg_attr(target_os = "linux", allow(dead_code))]
pub(crate) fn registered(result: Registered) {
    let waiting = std::mem::take(&mut hub().waiting);
    for one in waiting {
        let _ = one.send(result.clone());
    }
    if let Ok(token) = result {
        tell(Event::Token(token));
    }
}
#[cfg_attr(target_os = "linux", allow(dead_code))]
pub(crate) fn tell(event: Event) {
    hub().listeners.retain(|one| one.call(event.clone()));
}

/// An event from Kotlin or JavaScript.
#[cfg(any(target_os = "android", target_arch = "wasm32"))]
pub(crate) fn report(text: &str) {
    #[derive(serde::Deserialize)]
    #[serde(rename_all = "lowercase")]
    enum Report {
        Token(Token),
        Message(crate::Message),
        Failed(String),
        Unsupported,
    }
    match serde_json::from_str(text) {
        Ok(Report::Token(token)) => registered(Ok(token)),
        Ok(Report::Message(message)) => tell(Event::Message(message)),
        Ok(Report::Failed(why)) => registered(Err(PushError::Failed(why))),
        Ok(Report::Unsupported) => registered(Err(PushError::Unsupported)),
        Err(error) => eprintln!("rnkit-push: unreadable event ({error})"),
    }
}

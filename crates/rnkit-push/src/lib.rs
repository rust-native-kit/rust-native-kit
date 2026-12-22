#![doc = include_str!("../README.md")]
use rust_native::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[cfg(not(rnkit_vm_guest))]
mod hub;
#[cfg(not(rnkit_vm_guest))]
#[cfg_attr(any(target_os = "ios", target_os = "macos"), path = "apple.rs")]
#[cfg_attr(target_os = "android", path = "android.rs")]
#[cfg_attr(windows, path = "windows.rs")]
#[cfg_attr(target_arch = "wasm32", path = "web.rs")]
#[cfg_attr(
    not(any(
        target_os = "ios",
        target_os = "macos",
        target_os = "android",
        windows,
        target_arch = "wasm32"
    )),
    path = "other.rs"
)]
mod platform;

/// Where a server sends messages for this installation. It serializes with
/// the name of the service, such as `{"service":"apns","token":"…"}`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "service", rename_all = "lowercase")]
#[non_exhaustive]
pub enum Token {
    /// Hexadecimal. `sandbox` builds only hear `api.sandbox.push.apple.com`.
    Apns { token: String, sandbox: bool },
    /// The Firebase installation ID, for `message.fid` of the HTTP v1 API.
    Fcm { fid: String },
    /// The address to post to. It ends after 30 days, so register at each start.
    Wns { channel: String },
    /// A subscription of the browser, for a Web Push library.
    Web {
        endpoint: String,
        p256dh: String,
        auth: String,
    },
}

/// A message that arrived while the app runs.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Message {
    pub title: String,
    pub body: String,
    /// What a tap on it opens.
    pub link: Option<String>,
    /// Every other value of the message, as text.
    pub data: BTreeMap<String, String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub enum Event {
    /// The service gave a token, or replaced the last one.
    Token(Token),
    Message(Message),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub enum PushError {
    /// The person does not want notifications.
    Denied,
    /// This platform or this kind of build has no push service.
    Unsupported,
    /// What the service or the system answered.
    Failed(String),
}
impl std::fmt::Display for PushError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Denied => f.write_str("notifications are not allowed"),
            Self::Unsupported => f.write_str("push is not available here"),
            Self::Failed(why) => write!(f, "push registration failed ({why})"),
        }
    }
}
impl std::error::Error for PushError {}

/// Ask for the permission where the system wants one, and get the token.
/// Call it from a button the first time, and at every start after that.
#[api]
pub async fn register() -> Result<Token, PushError> {
    hub::allowed().await?;
    let token = hub::next_token();
    platform::register()?;
    token.await.unwrap_or(Err(PushError::Unsupported))
}

/// Stop messages to this installation, as after a sign-out.
#[api]
pub fn unregister() {
    platform::unregister();
}

/// Hear new tokens and the messages that arrive while the app runs. It ends
/// with the screen that made the callback.
#[api]
pub fn listen(events: Callback<Event>) {
    hub::listen(events);
    platform::start();
}

/// Whether the system also shows a message while the app is open. It does
/// unless you turn it off, as a chat does for the conversation on the screen.
/// A browser always shows it.
#[api]
pub fn show_while_open(show: bool) {
    platform::start();
    platform::quiet(!show);
}

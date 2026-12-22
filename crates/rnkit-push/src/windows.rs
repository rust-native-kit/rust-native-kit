//! The channel of a packaged app. Windows shows toasts itself, and a toast
//! with `activationType="protocol"` opens its link like any other program.
use crate::{Event, Message, PushError, Token, hub};
use std::sync::{
    Mutex,
    atomic::{AtomicBool, Ordering},
};
use windows::{
    Foundation::TypedEventHandler,
    Networking::PushNotifications::{
        PushNotificationChannel, PushNotificationChannelManager, PushNotificationReceivedEventArgs,
        PushNotificationType,
    },
};
use windows_core::{HSTRING, Result};

static QUIET: AtomicBool = AtomicBool::new(false);
static CHANNEL: Mutex<Option<PushNotificationChannel>> = Mutex::new(None);

pub(crate) fn start() {}
pub(crate) fn quiet(on: bool) {
    QUIET.store(on, Ordering::Relaxed);
}
pub(crate) fn register() -> std::result::Result<(), PushError> {
    let started = || -> Result<()> {
        PushNotificationChannelManager::CreatePushNotificationChannelForApplicationAsync()?.when(
            |channel| {
                hub::registered(channel.and_then(keep).map_err(|error| {
                    // ERROR_NOT_FOUND: the app has no identity, or not one of the store.
                    if error.code().0 as u32 == 0x8007_0490 {
                        PushError::Unsupported
                    } else {
                        PushError::Failed(error.to_string())
                    }
                }));
            },
        )
    };
    started().map_err(|_| PushError::Unsupported)
}
fn keep(channel: PushNotificationChannel) -> Result<Token> {
    channel.PushNotificationReceived(&TypedEventHandler::new(
        |_, args: windows_core::Ref<PushNotificationReceivedEventArgs>| {
            if let Some(args) = args.as_ref() {
                received(args)?;
            }
            Ok(())
        },
    ))?;
    let token = Token::Wns {
        channel: channel.Uri()?.to_string_lossy(),
    };
    *CHANNEL.lock().unwrap_or_else(|e| e.into_inner()) = Some(channel);
    Ok(token)
}
pub(crate) fn unregister() {
    let channel = CHANNEL.lock().unwrap_or_else(|e| e.into_inner()).take();
    if let Some(channel) = channel {
        let _ = channel.Close();
    }
}

fn received(args: &PushNotificationReceivedEventArgs) -> Result<()> {
    let mut message = Message::default();
    match args.NotificationType()? {
        PushNotificationType::Toast => {
            let content = args.ToastNotification()?.Content()?;
            let texts = content.SelectNodes(&HSTRING::from("//text"))?;
            let text = |index| {
                texts
                    .Item(index)
                    .and_then(|node| node.InnerText())
                    .map(|text| text.to_string_lossy())
                    .unwrap_or_default()
            };
            message.title = text(0);
            message.body = text(1);
            message.link = content
                .DocumentElement()?
                .GetAttribute(&HSTRING::from("launch"))
                .ok()
                .map(|link| link.to_string_lossy())
                .filter(|link| !link.is_empty());
            if QUIET.load(Ordering::Relaxed) {
                args.SetCancel(true)?;
            }
        }
        PushNotificationType::Raw => {
            let text = args.RawNotification()?.Content()?.to_string_lossy();
            // The same JSON as a browser gets, or a text of your own.
            message = serde_json::from_str(&text).unwrap_or_else(|_| Message {
                body: text,
                ..Message::default()
            });
        }
        _ => return Ok(()),
    }
    hub::tell(Event::Message(message));
    Ok(())
}

//! APNs. The system answers through the delegate of the application, which
//! belongs to the host, so the two methods are added to its class.
use crate::{Event, Message, PushError, Token, hub};
use block2::DynBlock;
use objc2::{
    AnyThread, DefinedClass, MainThreadMarker, define_class, ffi, msg_send,
    rc::Retained,
    runtime::{AnyClass, AnyObject, Imp, NSObjectProtocol, ProtocolObject, Sel},
    sel,
};
use objc2_foundation::{NSBundle, NSData, NSDictionary, NSError, NSNumber, NSObject, NSString};
use objc2_user_notifications::{
    UNNotification, UNNotificationPresentationOptions, UNNotificationResponse,
    UNUserNotificationCenter, UNUserNotificationCenterDelegate,
};
use std::{cell::Cell, sync::Once, sync::OnceLock};

#[cfg(target_os = "macos")]
use objc2_app_kit::NSApplication as Application;
#[cfg(target_os = "ios")]
use objc2_ui_kit::UIApplication as Application;

type Answer = extern "C-unwind" fn(&AnyObject, Sel, &AnyObject, &AnyObject);
static OLD_TOKEN: OnceLock<Answer> = OnceLock::new();
static OLD_FAILURE: OnceLock<Answer> = OnceLock::new();

extern "C-unwind" fn token(this: &AnyObject, name: Sel, app: &AnyObject, data: &AnyObject) {
    if let Some(data) = data.downcast_ref::<NSData>() {
        let token = data
            .to_vec()
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect();
        let sandbox = sandbox();
        hub::registered(Ok(Token::Apns { token, sandbox }));
    }
    if let Some(old) = OLD_TOKEN.get() {
        old(this, name, app, data);
    }
}
extern "C-unwind" fn failure(this: &AnyObject, name: Sel, app: &AnyObject, error: &AnyObject) {
    let why = error
        .downcast_ref::<NSError>()
        .map(|error| error.localizedDescription().to_string());
    hub::registered(Err(PushError::Failed(why.unwrap_or_default())));
    if let Some(old) = OLD_FAILURE.get() {
        old(this, name, app, error);
    }
}

/// Only an app from the store has no profile inside, and a profile names the
/// server that its tokens belong to.
fn sandbox() -> bool {
    if cfg!(all(target_os = "ios", target_abi = "sim")) {
        return true;
    }
    let file = if cfg!(target_os = "ios") {
        "embedded.mobileprovision"
    } else {
        "Contents/embedded.provisionprofile"
    };
    let path = NSBundle::mainBundle().bundlePath().to_string();
    let Ok(profile) = std::fs::read(std::path::Path::new(&path).join(file)) else {
        return false;
    };
    let text = String::from_utf8_lossy(&profile);
    text.split_once("aps-environment</key>")
        .and_then(|(_, rest)| rest.split_once("</string>"))
        .is_some_and(|(value, _)| value.contains("development"))
}

/// Add a method to the delegate, or stand before the one that it has.
fn answer_with(class: &AnyClass, name: Sel, new: Answer, old: &OnceLock<Answer>) {
    if let Some(method) = class.instance_method(name) {
        // SAFETY: Both methods of the protocol take the application and one
        // object, and return nothing.
        let _ = old.set(unsafe { std::mem::transmute::<Imp, Answer>(method.implementation()) });
    }
    // SAFETY: As above, which is what the type encoding says. The class is
    // registered, and the function lives as long as the program.
    unsafe {
        ffi::class_replaceMethod(
            std::ptr::from_ref(class).cast_mut(),
            name,
            std::mem::transmute::<Answer, Imp>(new),
            c"v@:@@".as_ptr(),
        );
    }
}

/// The center traps in a program without a bundle.
fn bundled() -> bool {
    NSBundle::mainBundle().bundleIdentifier().is_some()
}

pub(crate) fn start() {
    static STARTED: Once = Once::new();
    let Some(main) = MainThreadMarker::new().filter(|_| bundled()) else {
        return;
    };
    STARTED.call_once(|| {
        let app = Application::sharedApplication(main);
        // SAFETY: Both kinds of application have this property.
        let delegate: Option<Retained<AnyObject>> = unsafe { msg_send![&*app, delegate] };
        if let Some(delegate) = delegate {
            let class = delegate.class();
            answer_with(
                class,
                sel!(application:didRegisterForRemoteNotificationsWithDeviceToken:),
                token,
                &OLD_TOKEN,
            );
            answer_with(
                class,
                sel!(application:didFailToRegisterForRemoteNotificationsWithError:),
                failure,
                &OLD_FAILURE,
            );
            // UIKit remembers which methods the delegate had when it was set.
            #[cfg(target_os = "ios")]
            // SAFETY: The same object goes back at once, and is held here.
            unsafe {
                let none: Option<&AnyObject> = None;
                let _: () = msg_send![&*app, setDelegate: none];
                let _: () = msg_send![&*app, setDelegate: &*delegate];
            }
        }
        let center = UNUserNotificationCenter::currentNotificationCenter();
        let messages = Messages::new(center.delegate());
        center.setDelegate(Some(ProtocolObject::from_ref(&*messages)));
        // The center does not hold its delegate.
        std::mem::forget(messages);
    });
}

pub(crate) fn quiet(on: bool) {
    QUIET.set(on);
}
pub(crate) fn register() -> Result<(), PushError> {
    let main = MainThreadMarker::new()
        .filter(|_| bundled())
        .ok_or(PushError::Unsupported)?;
    start();
    Application::sharedApplication(main).registerForRemoteNotifications();
    Ok(())
}
pub(crate) fn unregister() {
    if let Some(main) = MainThreadMarker::new().filter(|_| bundled()) {
        Application::sharedApplication(main).unregisterForRemoteNotifications();
    }
}

thread_local!(static QUIET: Cell<bool> = const { Cell::new(false) });

type Center = ProtocolObject<dyn UNUserNotificationCenterDelegate>;
struct Before(Option<Retained<Center>>);

define_class!(
    // SAFETY: NSObject has no rules for subclasses, and the type has no Drop.
    #[unsafe(super(NSObject))]
    #[name = "RnkitPushMessages"]
    #[ivars = Before]
    struct Messages;

    // SAFETY: NSObjectProtocol has no requirements.
    unsafe impl NSObjectProtocol for Messages {}

    // SAFETY: The signatures are those of the protocol.
    unsafe impl UNUserNotificationCenterDelegate for Messages {
        #[unsafe(method(userNotificationCenter:willPresentNotification:withCompletionHandler:))]
        fn will_present(
            &self,
            center: &UNUserNotificationCenter,
            notification: &UNNotification,
            done: &DynBlock<dyn Fn(UNNotificationPresentationOptions)>,
        ) {
            let request = notification.request();
            // A notification of the device itself has another trigger.
            let pushed = request
                .trigger()
                .is_some_and(|trigger| trigger.class().name() == c"UNPushNotificationTrigger");
            if pushed {
                let content = request.content();
                hub::tell(Event::Message(message(
                    content.title().to_string(),
                    content.body().to_string(),
                    &content.userInfo(),
                )));
                if QUIET.get() {
                    return done.call((UNNotificationPresentationOptions::empty(),));
                }
            }
            let name = sel!(userNotificationCenter:willPresentNotification:withCompletionHandler:);
            match &self.ivars().0 {
                Some(before) if before.respondsToSelector(name) => {
                    before.userNotificationCenter_willPresentNotification_withCompletionHandler(
                        center,
                        notification,
                        done,
                    );
                }
                _ => done.call((UNNotificationPresentationOptions::Banner
                    | UNNotificationPresentationOptions::Sound,)),
            }
        }

        // The kit opens the link of a notification, whoever sent it.
        #[unsafe(method(userNotificationCenter:didReceiveNotificationResponse:withCompletionHandler:))]
        fn did_receive(
            &self,
            center: &UNUserNotificationCenter,
            response: &UNNotificationResponse,
            done: &DynBlock<dyn Fn()>,
        ) {
            let name =
                sel!(userNotificationCenter:didReceiveNotificationResponse:withCompletionHandler:);
            match &self.ivars().0 {
                Some(before) if before.respondsToSelector(name) => {
                    before
                        .userNotificationCenter_didReceiveNotificationResponse_withCompletionHandler(
                            center, response, done,
                        );
                }
                _ => done.call(()),
            }
        }
    }
);
impl Messages {
    fn new(before: Option<Retained<Center>>) -> Retained<Self> {
        let this = Self::alloc().set_ivars(Before(before));
        // SAFETY: NSObject's init takes nothing.
        unsafe { msg_send![super(this), init] }
    }
}

fn message(title: String, body: String, info: &NSDictionary) -> Message {
    let mut message = Message {
        title,
        body,
        ..Message::default()
    };
    let (keys, values) = info.to_vecs();
    for (key, value) in keys.iter().zip(&values) {
        let Some(key) = key.downcast_ref::<NSString>().map(ToString::to_string) else {
            continue;
        };
        let text = if let Some(text) = value.downcast_ref::<NSString>() {
            text.to_string()
        } else if let Some(number) = value.downcast_ref::<NSNumber>() {
            number.stringValue().to_string()
        } else {
            // `aps` is for the system.
            continue;
        };
        if key == "link" {
            message.link = Some(text);
        } else {
            message.data.insert(key, text);
        }
    }
    message
}

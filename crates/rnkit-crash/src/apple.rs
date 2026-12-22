//! MetricKit tells about a crash at the next start of the app.
use crate::{CrashKind, add};
use objc2::{
    AnyThread, define_class, msg_send,
    rc::Retained,
    runtime::{AnyClass, NSObject, NSObjectProtocol, ProtocolObject},
};
use objc2_foundation::NSArray;
use objc2_metric_kit::{MXDiagnosticPayload, MXMetricManager, MXMetricManagerSubscriber};

define_class!(
    // SAFETY: NSObject has no rules for subclasses, and this one has no Drop.
    #[unsafe(super(NSObject))]
    #[name = "RnkitCrashSubscriber"]
    struct Subscriber;

    unsafe impl NSObjectProtocol for Subscriber {}

    unsafe impl MXMetricManagerSubscriber for Subscriber {
        #[unsafe(method(didReceiveDiagnosticPayloads:))]
        fn received(&self, payloads: &NSArray<MXDiagnosticPayload>) {
            for payload in payloads {
                keep(&payload);
            }
        }
    }
);

fn keep(payload: &MXDiagnosticPayload) {
    // SAFETY: MetricKit lends a complete payload for the length of the call.
    let (crashes, hangs, end, json) = unsafe {
        (
            payload.crashDiagnostics().map_or(0, |all| all.count()),
            payload.hangDiagnostics().map_or(0, |all| all.count()),
            payload.timeStampEnd().timeIntervalSince1970(),
            payload.JSONRepresentation().to_vec(),
        )
    };
    let (kind, message) = match (crashes, hangs) {
        (0, 0) => return,
        (0, _) => (CrashKind::Hang, "The app did not answer"),
        _ => (CrashKind::Native, "The system ended the app"),
    };
    // The JSON names the version that crashed, which can be an older one.
    let version = serde_json::from_slice::<serde_json::Value>(&json)
        .ok()
        .and_then(|value| version(&value))
        .unwrap_or_default();
    add(
        kind,
        message.into(),
        String::from_utf8_lossy(&json).into_owned(),
        version,
        (end * 1000.) as u64,
    );
}
fn version(value: &serde_json::Value) -> Option<String> {
    ["crashDiagnostics", "hangDiagnostics"]
        .iter()
        .find_map(|kind| value.get(kind)?.get(0)?.get("diagnosticMetaData"))
        .and_then(|meta| {
            let text = |key: &str| meta.get(key)?.as_str();
            Some(format!(
                "{} ({})",
                text("appVersion")?,
                text("appBuildVersion")?
            ))
        })
}

pub(crate) fn follow() {
    // A host that does not link MetricKit still reports panics.
    if AnyClass::get(c"MXMetricManager").is_none() {
        return;
    }
    // SAFETY: the class has no instance variables to set up. The manager is
    // a shared object, and it needs the subscriber as long as the app runs.
    unsafe {
        let subscriber: Retained<Subscriber> = msg_send![Subscriber::alloc(), init];
        MXMetricManager::sharedManager().addSubscriber(ProtocolObject::from_ref(&*subscriber));
        std::mem::forget(subscriber);
    }
}

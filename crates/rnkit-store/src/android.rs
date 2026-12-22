//! Calls into `android/RnkitStore.kt`, which holds the classes of Google Play.
use crate::StoreError;
pub(crate) use crate::bridge::*;
use rnkit_android_sdk::java::util::function::BiConsumer;
use rnkit_jni::{Any, ClassSlot, Method, attach, bind::handle, string};

static CLASS: ClassSlot = ClassSlot::new(c"dev/rnkit/store/RnkitStore");
fn class() -> &'static ClassSlot {
    &CLASS
}
static SEND: Method = Method::new(
    class,
    c"send",
    c"(Ljava/lang/String;Ljava/lang/String;Ljava/util/function/BiConsumer;)V",
);

/// False in an app that another tool built, which has no such class.
pub(crate) fn send(number: u64, text: &str) -> bool {
    attach(|env| {
        if CLASS.find(env).is_none() {
            return false;
        }
        let reply = BiConsumer::from_fn(env, |_, number, text| {
            if let (Some(number), Some(text)) = (number, text)
                && let Ok(number) = number.to_string().parse()
            {
                received(number, text.to_string());
            }
        });
        let reply: &Any = reply;
        let number = string::new(env, &number.to_string());
        let args = [
            handle(Some(number)),
            handle(Some(string::new(env, text))),
            handle(Some(reply)),
        ];
        // SAFETY: Two strings and a BiConsumer, as the signature says.
        unsafe { SEND.try_static_void(env, &args) }.is_ok()
    })
}
pub(crate) async fn store_key(_: String, _: String) -> Result<String, StoreError> {
    Err(StoreError::Unsupported)
}

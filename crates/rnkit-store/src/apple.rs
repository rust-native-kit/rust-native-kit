//! StoreKit 2 has no Objective-C side, so `apple/Store.swift` calls it.
use crate::StoreError;
pub(crate) use crate::bridge::*;

unsafe extern "C" {
    fn rnkit_store_send(
        number: u64,
        text: *const u8,
        length: usize,
        reply: extern "C" fn(u64, *const u8, usize),
    ) -> bool;
}
extern "C" fn reply(number: u64, text: *const u8, length: usize) {
    // SAFETY: Swift lends the bytes for the duration of the call.
    let text = unsafe { std::slice::from_raw_parts(text, length) };
    received(number, String::from_utf8_lossy(text).into_owned());
}
/// False before iOS 15 and macOS 12.
pub(crate) fn send(number: u64, text: &str) -> bool {
    // SAFETY: Swift copies the text before it returns.
    unsafe { rnkit_store_send(number, text.as_ptr(), text.len(), reply) }
}
pub(crate) async fn store_key(_: String, _: String) -> Result<String, StoreError> {
    Err(StoreError::Unsupported)
}

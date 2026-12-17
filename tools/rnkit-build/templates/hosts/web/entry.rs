#![cfg(all(target_arch = "wasm32", target_os = "unknown"))]

use rust_native::web::{self, WebApp};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn mount(id: &str) -> Result<WebApp, JsValue> {
    web::mount(
        id,
        rust_native::__private::host_entry(option_env!("RNKIT_LIVE_BUILD"), app::app),
    )
}

#![cfg(all(target_arch = "wasm32", target_os = "unknown"))]
use rust_native::web::{self, WebApp};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn mount(id: &str) -> Result<WebApp, JsValue> {
    web::mount(id, counter::home)
}

#[wasm_bindgen]
pub fn mount_grid(id: &str) -> Result<WebApp, JsValue> {
    web::mount(id, counter::calendar_grid)
}

#[wasm_bindgen]
pub fn mount_gallery(id: &str) -> Result<WebApp, JsValue> {
    web::mount(id, counter::gallery)
}

#[wasm_bindgen]
pub fn mount_levels(id: &str) -> Result<WebApp, JsValue> {
    web::mount(id, counter::levels)
}

#[wasm_bindgen]
pub fn mount_notes(id: &str) -> Result<WebApp, JsValue> {
    web::mount(id, counter::notes)
}

#[wasm_bindgen]
pub fn mount_shares(id: &str) -> Result<WebApp, JsValue> {
    web::mount(id, counter::shares)
}

#[wasm_bindgen]
pub fn mount_dialogs(id: &str) -> Result<WebApp, JsValue> {
    web::mount(id, counter::dialogs)
}

#[wasm_bindgen]
pub fn mount_ink(id: &str) -> Result<WebApp, JsValue> {
    web::mount(id, counter::ink)
}

#[wasm_bindgen]
pub fn mount_orbit(id: &str) -> Result<WebApp, JsValue> {
    web::mount(id, counter::orbit)
}

#[wasm_bindgen]
pub fn mount_chapters(id: &str) -> Result<WebApp, JsValue> {
    web::mount(id, counter::chapters)
}

#[wasm_bindgen]
pub fn mount_tints(id: &str) -> Result<WebApp, JsValue> {
    web::mount(id, counter::tints)
}

#[wasm_bindgen]
pub fn mount_adaptive(id: &str) -> Result<WebApp, JsValue> {
    web::mount(id, counter::adaptive)
}

#[wasm_bindgen]
pub fn mount_regions(id: &str) -> Result<WebApp, JsValue> {
    web::mount(id, counter::regions)
}

#[wasm_bindgen]
pub fn mount_motion(id: &str) -> Result<WebApp, JsValue> {
    web::mount(id, counter::motion)
}

#[wasm_bindgen]
pub fn mount_dock(id: &str) -> Result<WebApp, JsValue> {
    web::mount(id, counter::dock)
}

#[wasm_bindgen]
pub fn mount_reveal(id: &str) -> Result<WebApp, JsValue> {
    web::mount(id, counter::reveal)
}

#[wasm_bindgen]
pub fn mount_focus(id: &str) -> Result<WebApp, JsValue> {
    web::mount(id, counter::focus)
}

#[wasm_bindgen]
pub fn mount_profile(id: &str) -> Result<WebApp, JsValue> {
    web::mount(id, counter::profile)
}

#[wasm_bindgen]
pub fn mount_covers(id: &str) -> Result<WebApp, JsValue> {
    web::mount(id, counter::covers)
}

#[wasm_bindgen]
pub fn mount_swatches(id: &str) -> Result<WebApp, JsValue> {
    web::mount(id, counter::swatches)
}

#[wasm_bindgen]
pub fn mount_spacing(id: &str) -> Result<WebApp, JsValue> {
    web::mount(id, counter::spacing)
}

#[wasm_bindgen]
pub fn mount_work(id: &str) -> Result<WebApp, JsValue> {
    web::mount(id, counter::work)
}

#[wasm_bindgen]
pub fn mount_reading(id: &str) -> Result<WebApp, JsValue> {
    web::mount(id, counter::reading)
}

#[wasm_bindgen]
pub fn mount_lookup(id: &str) -> Result<WebApp, JsValue> {
    web::mount(id, counter::lookup)
}

#[wasm_bindgen]
pub fn mount_inbox(id: &str) -> Result<WebApp, JsValue> {
    web::mount(id, counter::inbox)
}

#[wasm_bindgen]
pub fn mount_press(id: &str) -> Result<WebApp, JsValue> {
    web::mount(id, counter::pressing)
}

#[wasm_bindgen]
pub fn mount_scroll(id: &str) -> Result<WebApp, JsValue> {
    web::mount(id, counter::scrolling)
}

#[wasm_bindgen]
pub fn mount_layers(id: &str) -> Result<WebApp, JsValue> {
    web::mount(id, counter::layers)
}

/// The screen with a switch of the platform itself.
#[wasm_bindgen]
pub fn mount_switches(id: &str) -> Result<WebApp, JsValue> {
    web::mount(id, counter::switches)
}

#[wasm_bindgen]
pub fn mount_fields(id: &str) -> Result<WebApp, JsValue> {
    web::mount(id, counter::fields)
}

#[wasm_bindgen]
pub fn mount_photos(id: &str, urls: Vec<String>) -> Result<WebApp, JsValue> {
    web::mount(id, || {
        counter::photos(if urls.is_empty() {
            counter::photo_urls()
        } else {
            urls
        })
    })
}

#[wasm_bindgen]
pub fn mount_cards(id: &str) -> Result<WebApp, JsValue> {
    web::mount(id, counter::cards)
}

#[wasm_bindgen]
pub fn mount_history(id: &str) -> Result<WebApp, JsValue> {
    web::mount(id, counter::history)
}

#[wasm_bindgen]
pub fn mount_routes(id: &str, details: bool, path: bool) -> Result<WebApp, JsValue> {
    use web::{Address, History};
    let mode = if details {
        History::Details
    } else {
        History::SingleEntry
    };
    let address = if path {
        Address::Path
    } else {
        Address::Fragment
    };
    web::mount(id, || {
        counter::links(Box::new(move |tabs| {
            web::bind_history(tabs, mode, address).expect("one address owner per document");
        }))
    })
}

//! Browser HTTP caching and asynchronous ImageBitmap decoding. Only the
//! sampled, device-pixel-sized canvas survives in the shared decoded cache.
use rnkit_image::{Frame, ImageFit, Lease, Pool, Source, freshness};
use std::{
    cell::{OnceCell, RefCell},
    collections::HashMap,
};
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::{JsFuture, spawn_local};
use web_sys::{
    AbortController, Blob, CanvasRenderingContext2d as Context, Document, Element,
    HtmlCanvasElement as Canvas, ImageBitmap, RequestCredentials, RequestInit, Response,
};

thread_local! {
    static POOL:Pool<Canvas>=Pool::default();
    static JOBS: RefCell<HashMap<u64,AbortController>>=RefCell::default();
    static BASE: OnceCell<String> = const { OnceCell::new() };
}

// Save the site's initial directory before a screen can change history.
// Subdirectory deployments must keep using their own assets after navigation.
pub(super) fn capture_base(document: &Document) {
    if let Ok(Some(uri)) = document.base_uri() {
        BASE.with(|base| {
            let _ = base.set(uri);
        });
    }
}

/// Manage the shared decoded thumbnail cache on the current UI thread.
pub fn image_cache() -> rnkit_image::ImageCache {
    POOL.with(Pool::cache)
}

fn context(canvas: &Canvas) -> Result<Context, JsValue> {
    Ok(canvas
        .get_context("2d")?
        .ok_or_else(|| JsValue::from_str("No canvas context"))?
        .dyn_into()?)
}
fn canvas(doc: &Document, w: u32, h: u32) -> Result<Canvas, JsValue> {
    let result = doc.create_element("canvas")?.dyn_into::<Canvas>()?;
    result.set_width(w);
    result.set_height(h);
    Ok(result)
}
pub(super) struct Binding {
    frame: Frame,
    canvas: Canvas,
    /// The element of an icon. Its mask has the shape, and its color fills it.
    shape: Option<Element>,
    lease: Option<Lease>,
    source: String,
    /// The number of the source, for the load that follows a new size.
    watch: u64,
}
impl Binding {
    pub fn new(doc: &Document, frame: &Frame) -> Result<(Element, Self), JsValue> {
        let canvas = canvas(doc, 1, 1)?;
        canvas.set_attribute(
            "style",
            &format!(
                "flex:none;width:{}px;height:{}px",
                frame.width, frame.height
            ),
        )?;
        let shape = if frame.tint {
            let shape = doc.create_element("span")?;
            shape.set_attribute(
                "style",
                &format!(
                    "flex:none;display:block;width:{}px;height:{}px;background:currentColor",
                    frame.width, frame.height
                ),
            )?;
            Some(shape)
        } else {
            None
        };
        let canvas_element: &Element = shape.as_ref().unwrap_or(&canvas);
        if frame.alt.is_empty() {
            canvas_element.set_attribute("aria-hidden", "true")?;
        } else {
            canvas_element.set_attribute("role", "img")?;
            canvas_element.set_attribute("aria-label", &frame.alt)?;
        }
        Ok((
            shape.clone().unwrap_or_else(|| canvas.clone().into()),
            Self {
                frame: frame.clone(),
                canvas,
                shape,
                lease: None,
                source: String::new(),
                watch: 0,
            },
        ))
    }
    pub fn resize(&mut self, width: u16, height: Option<u16>) {
        let height = height.unwrap_or(self.frame.height);
        if (self.frame.width, self.frame.height) == (width, height) {
            return;
        }
        self.frame.width = width;
        self.frame.height = height;
        if !self.source.is_empty() {
            self.load(&Source(self.source.clone(), self.watch), true);
        }
    }
    pub fn set(&mut self, source: &Source) {
        self.source.clone_from(&source.0);
        self.watch = source.1;
        self.load(source, false);
    }
    fn mask(&self, shape: &Element, source: &Source) {
        use web_sys::HtmlElement;
        let css = shape.unchecked_ref::<HtmlElement>().style();
        let url = self.frame.request(source, 1.).and_then(|request| {
            // The browser loads a shape by itself and does not tell.
            rnkit_image::status::settle(request.watch, true);
            BASE.with(|base| web_sys::Url::new_with_base(&request.url, base.get()?).ok())
        });
        let mask = url.map_or_else(
            || "linear-gradient(transparent, transparent)".into(),
            |url| format!("url(\"{}\") center / contain no-repeat", url.href()),
        );
        let _ = css.set_property("mask", &mask);
        let _ = css.set_property("-webkit-mask", &mask);
    }
    fn load(&mut self, source: &Source, keep: bool) {
        self.lease.take();
        if let Some(shape) = &self.shape {
            return self.mask(shape, source);
        }
        let dst = self.canvas.clone();
        // Reset pixels immediately, including for empty or malformed sources.
        if !keep {
            dst.set_width(1);
        }
        let Some(window) = dst.owner_document().and_then(|doc| doc.default_view()) else {
            return;
        };
        let Some(key) = self.frame.request(source, window.device_pixel_ratio()) else {
            let _ = dst.set_attribute("data-image", "empty");
            return;
        };
        let keep = keep
            && dst.width() > 1
            && dst
                .get_attribute("data-image")
                .is_some_and(|s| matches!(s.as_str(), "ready" | "preview"));
        if !keep {
            dst.set_width(key.width);
            dst.set_height(key.height);
        }
        let _ = dst.set_attribute("data-image", if keep { "preview" } else { "loading" });
        self.lease = Some(POOL.with(|pool| {
            if !keep
                && let Some(preview) = pool.resize_preview(&key)
                && context(&dst)
                    .and_then(|ctx| {
                        ctx.draw_image_with_html_canvas_element_and_dw_and_dh(
                            &preview,
                            0.,
                            0.,
                            f64::from(key.width),
                            f64::from(key.height),
                        )
                    })
                    .is_ok()
            {
                let _ = dst.set_attribute("data-image", "preview");
            }
            pool.load(key, start, cancel, move |value| {
                let ok = value.is_some_and(|canvas| {
                    if keep {
                        dst.set_width(canvas.width());
                        dst.set_height(canvas.height());
                    }
                    context(&dst)
                        .and_then(|ctx| {
                            ctx.clear_rect(0., 0., f64::from(dst.width()), f64::from(dst.height()));
                            ctx.draw_image_with_html_canvas_element(canvas, 0., 0.)
                        })
                        .is_ok()
                });
                let _ = dst.set_attribute("data-image", if ok { "ready" } else { "failed" });
            })
        }));
    }
}
fn cancel(job: u64) {
    let old = JOBS.with_borrow_mut(|jobs| jobs.remove(&job));
    if let Some(ctrl) = old {
        ctrl.abort()
    }
}
fn start(job: u64, r: &rnkit_image::Request) {
    let request = r.clone();
    let Ok(controller) = AbortController::new() else {
        POOL.with(|p| p.finish(job, None, 0, 0));
        return;
    };
    JOBS.with_borrow_mut(|jobs| jobs.insert(job, controller.clone()));
    spawn_local(async move {
        let result = load(request, &controller).await;
        if JOBS.with_borrow_mut(|jobs| jobs.remove(&job)).is_none() {
            return;
        }
        POOL.with(|p| match result {
            Ok((canvas, fresh)) => {
                let cost = (canvas.width() * canvas.height() * 4) as usize;
                p.finish(job, Some(canvas), cost, fresh)
            }
            Err(_) => p.finish(job, None, 0, 0),
        });
    });
}
async fn load(
    r: rnkit_image::Request,
    controller: &AbortController,
) -> Result<(Canvas, u64), JsValue> {
    const LIMIT: u64 = 16 << 20;
    let window = web_sys::window().ok_or(JsValue::NULL)?;
    let doc = window.document().ok_or(JsValue::NULL)?;
    let init = RequestInit::new();
    let signal = controller.signal();
    init.set_signal(Some(&signal));
    init.set_credentials(RequestCredentials::Omit);
    let local;
    let url = if r.url.starts_with("rnkit-images/") {
        init.set_mode(web_sys::RequestMode::SameOrigin);
        local = BASE.with(|base| {
            let uri = base.get().ok_or(JsValue::NULL)?;
            web_sys::Url::new_with_base(&r.url, uri).map(|url| url.href())
        })?;
        &local
    } else {
        &r.url
    };
    let response = JsFuture::from(window.fetch_with_str_and_init(url, &init))
        .await?
        .dyn_into::<Response>()?;
    let headers = response.headers();
    if !response.ok()
        || headers
            .get("Content-Length")?
            .and_then(|v| v.parse::<u64>().ok())
            .unwrap_or(0)
            > LIMIT
    {
        controller.abort();
        return Err(JsValue::NULL);
    }
    let age = headers
        .get("Age")?
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);
    let fresh = if r.url.starts_with("blob:") {
        300_000
    } else {
        freshness(&headers.get("Cache-Control")?.unwrap_or_default(), age)
    };
    let blob = JsFuture::from(response.blob()?).await?.dyn_into::<Blob>()?;
    if signal.aborted() || blob.size() > LIMIT as f64 {
        return Err(JsValue::NULL);
    }
    let thumbnail = canvas(&doc, r.width, r.height)?;
    let ctx = context(&thumbnail)?;
    let bitmap = JsFuture::from(window.create_image_bitmap_with_blob(&blob)?)
        .await?
        .dyn_into::<ImageBitmap>()?;
    if signal.aborted() {
        bitmap.close();
        return Err(JsValue::NULL);
    }
    let (width, height) = (f64::from(r.width), f64::from(r.height));
    let (x, y) = (f64::from(bitmap.width()), f64::from(bitmap.height()));
    let scale = if r.fit == ImageFit::Cover {
        (width / x).max(height / y)
    } else {
        (width / x).min(height / y)
    };
    let (w, h) = (x * scale, y * scale);
    let drawn = ctx.draw_image_with_image_bitmap_and_dw_and_dh(
        &bitmap,
        (width - w) / 2.,
        (height - h) / 2.,
        w,
        h,
    );
    bitmap.close();
    drawn?;
    Ok((thumbnail, fresh))
}

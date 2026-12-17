//! Native 2D canvas. The CSS box and the device-pixel backing store are
//! independent. Resizing never re-enters the application drawing closure.
use rnkit_canvas::{Cache, Op, Scene, Surface};
use rnkit_core::ViewId;
use rnkit_platform::EventSink;
use std::{cell::RefCell, rc::Rc};
use wasm_bindgen::{JsCast, JsValue, closure::Closure};
use web_sys::{
    CanvasRenderingContext2d as Context, Document, Element, HtmlCanvasElement as Canvas, Path2d,
    ResizeObserver,
};

#[derive(Default)]
struct Picture {
    cache: Cache,
    paths: Vec<Paint>,
}

struct Paint {
    geometry: Path2d,
    color: String,
    stroke: Option<f64>,
}

impl Picture {
    // Return the first path that needs painting. A true append leaves the
    // backing bitmap intact, including translucent edges in previous strokes.
    fn update(&mut self, scene: &Scene) -> usize {
        let (keep, tail) = self.cache.replace(scene);
        let appended = keep == self.paths.len();
        self.paths.truncate(keep);
        for block in tail.split_inclusive(|e| matches!(e.op, Op::Fill | Op::Stroke)) {
            let Some((brush, commands)) = block.split_last() else {
                continue;
            };
            let geometry = Path2d::new().expect("Canvas 2D path");
            for item in commands {
                let [x, y, a, b, c, d] = item.data.map(f64::from);
                match item.op {
                    Op::Move => geometry.move_to(x, y),
                    Op::Line => geometry.line_to(x, y),
                    Op::Quad => geometry.quadratic_curve_to(x, y, a, b),
                    Op::Cubic => geometry.bezier_curve_to(x, y, a, b, c, d),
                    Op::Close => geometry.close_path(),
                    Op::Fill | Op::Stroke => unreachable!(),
                }
            }
            self.paths.push(Paint {
                geometry,
                color: format!("#{:08x}", brush.argb.rotate_left(8)),
                stroke: (brush.op == Op::Stroke).then_some(f64::from(brush.data[0])),
            });
        }
        if appended { keep } else { 0 }
    }
}

struct Buffer {
    canvas: Canvas,
    context: Context,
    logical: (f64, f64),
    current: RefCell<Picture>,
}
impl Buffer {
    fn resize(&self) {
        let ratio = self
            .canvas
            .owner_document()
            .and_then(|doc| doc.default_view())
            .map_or(1., |window| window.device_pixel_ratio())
            .max(0.01);
        let w = f64::from(self.canvas.client_width().max(1));
        let h = f64::from(self.canvas.client_height().max(1));
        // Bound the bitmap without changing layout or the logical coordinate space.
        let scale = ratio
            .min(8192. / w.max(h))
            .min((16_777_216. / (w * h)).sqrt());
        let (width, height) = (
            (w * scale).round().max(1.) as u32,
            (h * scale).round().max(1.) as u32,
        );
        if width != self.canvas.width() || height != self.canvas.height() {
            if width != self.canvas.width() {
                self.canvas.set_width(width);
            }
            if height != self.canvas.height() {
                self.canvas.set_height(height);
            }
            if !self.current.borrow().paths.is_empty() {
                self.paint(0);
            }
        }
    }
    fn paint(&self, start: usize) {
        let g = &self.context;
        let (w, h) = self.logical;
        let _ = g.set_transform(
            self.canvas.width() as f64 / w,
            0.,
            0.,
            self.canvas.height() as f64 / h,
            0.,
            0.,
        );
        if start == 0 {
            g.clear_rect(0., 0., w, h);
            g.set_line_cap("round");
            g.set_line_join("round");
        }
        let scene = self.current.borrow();
        for item in &scene.paths[start..] {
            if let Some(width) = item.stroke {
                g.set_line_width(width);
                g.set_stroke_style_str(&item.color);
                g.stroke_with_path(&item.geometry);
            } else {
                g.set_fill_style_str(&item.color);
                g.fill_with_path_2d(&item.geometry);
            }
        }
    }
}

pub(super) struct Binding {
    buffer: Rc<Buffer>,
    observer: ResizeObserver,
    resize: Closure<dyn Fn()>,
    _listener: Option<super::pointer::Binding>,
}

impl Binding {
    pub fn new(
        doc: &Document,
        frame: &Surface,
        id: ViewId,
        events: EventSink,
    ) -> Result<(Element, Self), JsValue> {
        let canvas = doc.create_element("canvas")?.dyn_into::<Canvas>()?;
        canvas.set_attribute(
            "style",
            &format!(
                "display:block;flex:none;width:{}px;height:{}px",
                frame.width, frame.height
            ),
        )?;
        if frame.alt.is_empty() {
            canvas.set_attribute("aria-hidden", "true")?;
        } else {
            canvas.set_attribute("role", "img")?;
            canvas.set_attribute("aria-label", &frame.alt)?;
        }
        let context = canvas
            .get_context("2d")?
            .ok_or("canvas 2d unavailable")?
            .dyn_into::<Context>()?;
        let logical = (frame.width as f64, frame.height as f64);
        let buffer = Rc::new(Buffer {
            canvas: canvas.clone(),
            context,
            logical,
            current: RefCell::default(),
        });
        let live = buffer.clone();
        let resize = Closure::<dyn Fn()>::new(move || live.resize());
        let observer = ResizeObserver::new(resize.as_ref().unchecked_ref())?;
        observer.observe(&canvas);
        if let Some(window) = doc.default_view() {
            window.add_event_listener_with_callback("resize", resize.as_ref().unchecked_ref())?;
        }
        let listener = if frame.interactive {
            Some(super::pointer::install(
                &canvas,
                id,
                events,
                Some(logical),
                true,
            )?)
        } else {
            None
        };
        Ok((
            canvas.into(),
            Self {
                buffer,
                observer,
                resize,
                _listener: listener,
            },
        ))
    }
    pub fn set(&self, scene: &Scene) {
        if self.buffer.current.borrow().paths.is_empty() {
            // Layout may not have run yet. The observer also covers hidden ancestors.
            self.buffer.resize();
        }
        let start = self.buffer.current.borrow_mut().update(scene);
        self.buffer.paint(start);
    }
}
impl Drop for Binding {
    fn drop(&mut self) {
        self.observer.disconnect();
        let canvas = &self.buffer.canvas;
        if let Some(window) = canvas.owner_document().and_then(|d| d.default_view()) {
            let _ = window.remove_event_listener_with_callback(
                "resize",
                self.resize.as_ref().unchecked_ref(),
            );
        }
    }
}
